use rodio::{ChannelCount, SampleRate, Source};
use std::{
    fs::File,
    io::ErrorKind,
    path::Path,
    sync::{
        Arc, OnceLock,
        atomic::{AtomicBool, Ordering},
    },
    time::Duration,
};
use symphonia::core::{
    codecs::{
        audio::{AudioDecoder, well_known::CODEC_ID_OPUS},
        registry::CodecRegistry,
    },
    errors::{Error, SeekErrorKind},
    formats::{FormatReader, SeekMode, SeekTo, TrackType},
    io::MediaSourceStream,
    units::{Time, TimeBase},
};

fn codecs() -> &'static CodecRegistry {
    static REGISTRY: OnceLock<CodecRegistry> = OnceLock::new();
    REGISTRY.get_or_init(|| {
        let mut registry = CodecRegistry::new();
        symphonia::default::register_enabled_codecs(&mut registry);
        registry.register_audio_decoder::<symphonia_opus::OpusDecoder>();
        registry
    })
}

#[derive(Debug)]
pub enum OpenError {
    AtEnd,
    Invalid(Error),
}

impl From<Error> for OpenError {
    fn from(error: Error) -> Self {
        Self::Invalid(error)
    }
}

pub struct SymphoniaSource {
    reader: Box<dyn FormatReader>,
    decoder: Box<dyn AudioDecoder>,
    track: u32,
    time_base: TimeBase,
    rate: SampleRate,
    channels: ChannelCount,
    opus_delay: Option<u32>,
    pcm: Vec<f32>,
    cursor: usize,
    pub start_ms: u64,
    pub duration_ms: Option<u64>,
    pub failed: Arc<AtomicBool>,
}

impl SymphoniaSource {
    // Position a fresh reader before handing it to the mixer. No seeks on its callback.
    pub fn open_at(path: &Path, target_ms: u64) -> Result<Self, OpenError> {
        let file = File::open(path).map_err(Error::IoError)?;
        let stream = MediaSourceStream::new(Box::new(file), Default::default());
        let mut reader = symphonia::default::get_probe().probe(
            &Default::default(),
            stream,
            Default::default(),
            Default::default(),
        )?;
        let track = reader
            .default_track(TrackType::Audio)
            .ok_or(Error::Unsupported("no audio track"))?;
        let id = track.id;
        let params = track
            .codec_params
            .as_ref()
            .and_then(|c| c.audio())
            .ok_or(Error::Unsupported("no audio parameters"))?;
        let mut decoder = codecs().make_audio_decoder(params, &Default::default())?;
        let opus_delay = (params.codec == CODEC_ID_OPUS).then_some(track.delay.unwrap_or(0));
        let delay = opus_delay.unwrap_or(0) as u64;
        let time_base = track
            .time_base
            .or_else(|| TimeBase::try_from_recip(params.sample_rate?))
            .ok_or(Error::Unsupported("missing audio time base"))?;
        let duration_ms = track
            .duration
            .and_then(|d| time_base.calc_duration(d))
            .map(|d| {
                ((d.as_nanos() - i128::from(delay) * 1_000_000_000 / 48000).max(0) / 1_000_000)
                    as u64
            })
            .filter(|&ms| ms > 0);
        if target_ms > 0 {
            if duration_ms.is_some_and(|d| target_ms.saturating_add(50) >= d) {
                return Err(OpenError::AtEnd);
            }
            // RFC 7845 §4.6: decode at least 80 ms before the requested Opus sample.
            let seek_ms = if opus_delay.is_some() {
                target_ms.saturating_sub(80)
            } else {
                target_ms
            };
            if seek_ms > 0 {
                let to = SeekTo::Time {
                    time: Time::from_millis_u64(seek_ms),
                    track_id: Some(id),
                };
                match reader.seek(SeekMode::Accurate, to) {
                    Ok(_) => decoder.reset(),
                    Err(Error::SeekError(SeekErrorKind::OutOfRange)) => {
                        return Err(OpenError::AtEnd);
                    }
                    Err(Error::IoError(e)) if e.kind() == ErrorKind::UnexpectedEof => {
                        return Err(OpenError::AtEnd);
                    }
                    Err(e) => return Err(e.into()),
                }
            }
        }

        let mut source = Self {
            reader,
            decoder,
            track: id,
            time_base,
            opus_delay,
            rate: SampleRate::MIN,
            channels: ChannelCount::MIN,
            pcm: Vec::new(),
            cursor: 0,
            start_ms: 0,
            duration_ms,
            failed: Arc::default(),
        };
        if !source.fill(Some(target_ms))? {
            return Err(if target_ms > 0 {
                OpenError::AtEnd
            } else {
                Error::DecodeError("no audio frames").into()
            });
        }
        Ok(source)
    }

    fn fill(&mut self, target: Option<u64>) -> Result<bool, Error> {
        while let Some(packet) = self.reader.next_packet()? {
            if packet.track_id != self.track {
                continue;
            }
            let audio = self.decoder.decode(&packet)?;
            if audio.frames() == 0 {
                continue;
            }
            let rate = audio.spec().rate();
            let channels = audio.spec().channels().count();
            self.rate = SampleRate::new(rate).ok_or(Error::DecodeError("invalid sample rate"))?;
            self.channels =
                ChannelCount::new(channels as u16).ok_or(Error::DecodeError("invalid channels"))?;
            // Symphonia trims MP3 and Vorbis internally. The external Opus decoder does not.
            let end_trim = if self.opus_delay.is_some() {
                packet.trim_end.get() as usize
            } else {
                0
            };
            let frames = audio.frames().saturating_sub(end_trim);
            if frames == 0 {
                continue;
            }
            let mut skip = 0;
            if let Some(ms) = target {
                let pts = (packet.pts.get() as f64 * f64::from(self.time_base) * f64::from(rate))
                    .round() as i64;
                let first = if let Some(delay) = self.opus_delay {
                    pts - i64::from(delay)
                } else {
                    pts.max(0)
                };
                let wanted = (ms.saturating_mul(rate.into()) / 1000) as i64;
                skip = wanted.saturating_sub(first).max(0) as usize;
                if skip >= frames {
                    continue;
                }
                self.start_ms = ms.max((first.max(0) as u64) * 1000 / u64::from(rate));
            }
            audio.copy_to_vec_interleaved(&mut self.pcm);
            self.pcm.truncate(frames * channels);
            self.cursor = skip * channels;
            return Ok(true);
        }
        Ok(false)
    }
}

impl Iterator for SymphoniaSource {
    type Item = f32;
    fn next(&mut self) -> Option<f32> {
        if self.cursor >= self.pcm.len() {
            match self.fill(None) {
                Ok(true) => {}
                Ok(false) => return None,
                Err(_) => {
                    self.failed.store(true, Ordering::Release);
                    return None;
                }
            }
        }
        let sample = self.pcm[self.cursor];
        self.cursor += 1;
        Some(sample)
    }
}

impl Source for SymphoniaSource {
    fn current_span_len(&self) -> Option<usize> {
        None
    }
    fn channels(&self) -> ChannelCount {
        self.channels
    }
    fn sample_rate(&self) -> SampleRate {
        self.rate
    }
    fn total_duration(&self) -> Option<Duration> {
        self.duration_ms
            .map(|ms| Duration::from_millis(ms.saturating_sub(self.start_ms)))
    }
}
