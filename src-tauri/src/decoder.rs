use crate::{
    errors::{ClassifiedError, ErrorStep},
    models::PlaybackErrorKind::Internal,
};
use rodio::{ChannelCount, SampleRate, Source};
use std::{
    fs::File,
    io::ErrorKind,
    mem,
    path::Path,
    sync::{
        Arc, Mutex, OnceLock,
        atomic::{AtomicBool, AtomicU64, AtomicUsize, Ordering},
        mpsc::{self, Receiver, SyncSender, TryRecvError},
    },
    thread,
    time::Duration,
};
use symphonia::core::{
    codecs::{
        audio::{AudioDecoder, well_known::CODEC_ID_OPUS},
        registry::CodecRegistry,
    },
    errors::{Error, SeekErrorKind},
    formats::{FormatReader, SeekMode, SeekTo, TrackType},
    io::{MediaSource, MediaSourceStream, MediaSourceStreamOptions},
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
    Cancelled,
    Failed(ClassifiedError),
}

impl From<Error> for OpenError {
    fn from(error: Error) -> Self {
        Self::Failed(ClassifiedError::media(error, ErrorStep::Probe))
    }
}

#[derive(Debug, Default)]
pub enum TerminationReason {
    #[default]
    Running,
    Eof,
    Error(ClassifiedError),
    Cancelled,
}

#[derive(Default)]
pub struct Metrics {
    pub consumed_valid_frames: AtomicU64,
    pub buffered_frames: AtomicU64,
    pub callback_ticks: AtomicU64,
    pub last_data_gen: AtomicU64,
    pub underrunning: AtomicBool,
    pub producer_eof: AtomicBool,
    terminated_reason: OnceLock<TerminationReason>,
    queued: AtomicUsize,
    producer: OnceLock<thread::Thread>,
    pub cancel: Arc<AtomicBool>,
}

impl Metrics {
    pub fn reason(&self) -> &TerminationReason {
        self.terminated_reason
            .get()
            .unwrap_or(&TerminationReason::Running)
    }
    pub fn stop(&self) {
        self.cancel.store(true, Ordering::Release);
        self.wake();
    }
    fn wake(&self) {
        if let Some(thread) = self.producer.get() {
            thread.unpark();
        }
    }
}

// Opening and packet reads for one directory share this lock exclusively on I/O threads.
pub type IoGate = Arc<Mutex<()>>;

struct Decoder {
    reader: Box<dyn FormatReader>,
    decoder: Box<dyn AudioDecoder>,
    track: u32,
    time_base: TimeBase,
    rate: SampleRate,
    channels: ChannelCount,
    opus_delay: Option<u32>,
    pcm: Vec<f32>,
    cursor: usize,
    start_ms: u64,
}

pub(super) struct Producer {
    tx: SyncSender<Vec<f32>>,
    recycle_rx: Arc<Mutex<Receiver<Vec<f32>>>>,
    metrics: Arc<Metrics>,
    capacity: usize,
    width: usize,
    step: ErrorStep,
    cancel: Arc<AtomicBool>,
    chunk_samples: usize,
    batch: Vec<f32>,
    first: bool,
}

fn buffer_layout(rate: SampleRate, channels: ChannelCount) -> (usize, usize) {
    const MAX_SAMPLES: usize = 4 * 1024 * 1024;
    let width = usize::from(channels.get());
    let target = (u64::from(rate.get()) * u64::from(channels.get()) / 10).max(2048);
    let frames = target
        .div_ceil(width as u64)
        .min((MAX_SAMPLES / 4 / width) as u64);
    let samples = frames as usize * width;
    (samples, (MAX_SAMPLES / samples).clamp(4, 35))
}

impl Drop for Producer {
    fn drop(&mut self) {
        // The sender is still connected here, even when unwinding unexpectedly.
        self.metrics
            .terminated_reason
            .get_or_init(|| TerminationReason::Error(ClassifiedError::new(Internal, self.step)));
    }
}

impl Producer {
    fn flush(&mut self) -> bool {
        if self.batch.is_empty() {
            return !self.cancel.load(Ordering::Acquire);
        }
        while self.metrics.queued.load(Ordering::Acquire) >= self.capacity {
            if self.cancel.load(Ordering::Acquire) {
                return false;
            }
            // stop() unparks immediately. Also observe bare cancellation tokens from offline callers.
            thread::park_timeout(Duration::from_millis(20));
        }
        if self.cancel.load(Ordering::Acquire) {
            return false;
        }
        self.metrics.queued.fetch_add(1, Ordering::Relaxed);
        self.metrics
            .buffered_frames
            .fetch_add((self.batch.len() / self.width) as u64, Ordering::Release);
        let sent = self.tx.send(mem::take(&mut self.batch)).is_ok();
        self.metrics.last_data_gen.fetch_add(1, Ordering::Release);
        sent
    }

    pub(super) fn push(&mut self, mut packet: &[f32]) -> bool {
        // Hand off the next packet immediately, then batch on frame boundaries.
        while !packet.is_empty() {
            if self.batch.is_empty() {
                self.batch = self
                    .recycle_rx
                    .lock()
                    .unwrap()
                    .try_recv()
                    .unwrap_or_default();
                self.batch.reserve_exact(self.chunk_samples);
            }
            let count = packet.len().min(self.chunk_samples - self.batch.len());
            self.batch.extend_from_slice(&packet[..count]);
            packet = &packet[count..];
            if (self.first || self.batch.len() == self.chunk_samples) && !self.flush() {
                return false;
            }
        }
        self.first = false;
        true
    }
}

pub struct SymphoniaSource {
    rx: Receiver<Vec<f32>>,
    recycle_tx: SyncSender<Vec<f32>>,
    // Retain the receiver until the last PCM block has been recycled, even after EOF.
    _recycle: Arc<Mutex<Receiver<Vec<f32>>>>,
    pub metrics: Arc<Metrics>,
    rate: SampleRate,
    channels: ChannelCount,
    pcm: Vec<f32>,
    cursor: usize,
    pub start_ms: u64,
    pub duration_ms: Option<u64>,
    #[cfg(test)]
    pub failed: Arc<AtomicBool>,
}

impl SymphoniaSource {
    // Position a fresh reader before handing it to the mixer. No seeks on its callback.
    #[cfg_attr(not(test), allow(dead_code))]
    pub fn open_at(path: &Path, target_ms: u64) -> Result<Self, OpenError> {
        Self::open_at_cancellable(path, target_ms, Arc::default())
    }

    #[cfg_attr(not(test), allow(dead_code))]
    pub fn open_at_cancellable(
        path: &Path,
        target_ms: u64,
        cancel: Arc<AtomicBool>,
    ) -> Result<Self, OpenError> {
        Self::open_in_slot(path, target_ms, cancel, IoGate::default(), None)
    }

    pub fn open_in_slot(
        path: &Path,
        target_ms: u64,
        cancel: Arc<AtomicBool>,
        gate: IoGate,
        directory: Option<std::path::PathBuf>,
    ) -> Result<Self, OpenError> {
        if cancel.load(Ordering::Acquire) {
            return Err(OpenError::Cancelled);
        }
        let file = File::open(path)
            .map_err(|e| OpenError::Failed(ClassifiedError::io(e, ErrorStep::Open)))?;
        Self::read_in_slot(Box::new(file), target_ms, cancel, gate, directory)
    }

    #[cfg_attr(not(test), allow(dead_code))]
    pub fn open_reader(
        source: Box<dyn MediaSource>,
        target_ms: u64,
        cancel: Arc<AtomicBool>,
    ) -> Result<Self, OpenError> {
        Self::read_in_slot(source, target_ms, cancel, IoGate::default(), None)
    }

    fn read_in_slot(
        source: Box<dyn MediaSource>,
        target_ms: u64,
        cancel: Arc<AtomicBool>,
        gate: IoGate,
        directory: Option<std::path::PathBuf>,
    ) -> Result<Self, OpenError> {
        if cancel.load(Ordering::Acquire) {
            return Err(OpenError::Cancelled);
        }
        let stream = MediaSourceStream::new(
            source,
            MediaSourceStreamOptions {
                buffer_len: 256 * 1024,
            },
        );
        let mut reader = symphonia::default::get_probe().probe(
            &Default::default(),
            stream,
            Default::default(),
            Default::default(),
        )?;
        if cancel.load(Ordering::Acquire) {
            return Err(OpenError::Cancelled);
        }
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
                    Err(e) => {
                        return Err(OpenError::Failed(ClassifiedError::media(
                            e,
                            ErrorStep::Seek,
                        )));
                    }
                }
            }
        }

        let mut decoder = Decoder {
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
        };
        let mut step = ErrorStep::Read;
        if !decoder
            .fill(Some(target_ms), &cancel, &mut step)
            .map_err(|e| OpenError::Failed(ClassifiedError::media(e, step)))?
        {
            return Err(if cancel.load(Ordering::Acquire) {
                OpenError::Cancelled
            } else if target_ms > 0 {
                OpenError::AtEnd
            } else {
                OpenError::Failed(ClassifiedError::media(
                    Error::DecodeError("no audio frames"),
                    ErrorStep::Decode,
                ))
            });
        }
        Self::buffered(
            (decoder.rate, decoder.channels),
            cancel,
            mem::take(&mut decoder.pcm),
            decoder.cursor,
            decoder.start_ms,
            duration_ms,
            move |producer| {
                loop {
                    {
                        let _guard = gate.lock().unwrap_or_else(|e| e.into_inner());
                        match decoder.fill(None, &producer.cancel, &mut producer.step) {
                            Ok(true) => {}
                            Ok(false) => break,
                            Err(err) => {
                                if let Error::IoError(io) = &err
                                    && matches!(
                                        io.kind(),
                                        ErrorKind::PermissionDenied | ErrorKind::NotFound
                                    )
                                    && !producer.cancel.load(Ordering::Acquire)
                                    && let Some(dir) = &directory
                                    && let Err(e) = std::fs::read_dir(dir)
                                {
                                    producer.step = ErrorStep::DirectoryCheck;
                                    return Err(Error::IoError(e));
                                }
                                return Err(err);
                            }
                        }
                    }
                    if !producer.push(&decoder.pcm) {
                        break;
                    }
                }
                Ok(())
            },
        )
    }

    pub(super) fn buffered(
        (rate, channels): (SampleRate, ChannelCount),
        cancel: Arc<AtomicBool>,
        pcm: Vec<f32>,
        cursor: usize,
        start_ms: u64,
        duration_ms: Option<u64>,
        decode: impl FnOnce(&mut Producer) -> Result<(), Error> + Send + 'static,
    ) -> Result<Self, OpenError> {
        let (chunk_samples, capacity) = buffer_layout(rate, channels);
        let (tx, rx) = mpsc::sync_channel(capacity);
        let (recycle_tx, recycle_rx) = mpsc::sync_channel(capacity + 2);
        let recycle_rx = Arc::new(Mutex::new(recycle_rx));
        let width = usize::from(channels.get());
        let metrics = Arc::new(Metrics {
            buffered_frames: AtomicU64::new(((pcm.len() - cursor) / width) as u64),
            cancel: cancel.clone(),
            ..Default::default()
        });
        #[cfg(test)]
        let failed = Arc::new(AtomicBool::new(false));
        let mut producer = Producer {
            tx,
            recycle_rx: recycle_rx.clone(),
            metrics: metrics.clone(),
            capacity,
            width,
            step: ErrorStep::Decode,
            cancel: cancel.clone(),
            chunk_samples,
            batch: Vec::new(),
            first: true,
        };
        #[cfg(test)]
        let failure = failed.clone();
        thread::Builder::new()
            .name("musicplayer-decoder".into())
            .spawn(move || {
                let metrics = producer.metrics.clone();
                let _ = metrics.producer.set(thread::current());
                let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                    decode(&mut producer)
                }));
                // Publish errors immediately. Only offline readers drain partial batches on failure.
                let reason = match result {
                    _ if producer.cancel.load(Ordering::Acquire) => TerminationReason::Cancelled,
                    Ok(Ok(())) if producer.flush() => TerminationReason::Eof,
                    Ok(Ok(())) => TerminationReason::Cancelled,
                    Ok(Err(err)) => {
                        TerminationReason::Error(ClassifiedError::media(err, producer.step))
                    }
                    Err(_) => {
                        TerminationReason::Error(ClassifiedError::new(Internal, producer.step))
                    }
                };
                #[cfg(test)]
                failure.store(
                    matches!(reason, TerminationReason::Error(_)),
                    Ordering::Release,
                );
                let eof = matches!(reason, TerminationReason::Eof);
                let _ = metrics.terminated_reason.set(reason);
                metrics.producer_eof.store(eof, Ordering::Release);
                if matches!(metrics.reason(), TerminationReason::Error(_)) {
                    producer.flush();
                }
            })
            .map_err(|_| OpenError::Failed(ClassifiedError::new(Internal, ErrorStep::Decode)))?;
        Ok(Self {
            rx,
            recycle_tx,
            _recycle: recycle_rx,
            metrics,
            rate,
            channels,
            pcm,
            cursor,
            start_ms,
            duration_ms,
            #[cfg(test)]
            failed,
        })
    }

    pub fn into_playback_source(self, rebuffer_frames: u64) -> PlaybackSource {
        PlaybackSource {
            source: self,
            channel_index: 0,
            silence: false,
            rebuffer_frames,
        }
    }

    fn replace_chunk(&mut self, next: Vec<f32>) {
        let mut old = mem::replace(&mut self.pcm, next);
        self.cursor = 0;
        old.clear();
        // At most capacity + 2 chunks exist. The retained receiver cannot disconnect.
        let _ = self.recycle_tx.try_send(old);
        self.metrics.queued.fetch_sub(1, Ordering::Release);
        self.metrics.wake();
    }
}

impl Decoder {
    fn fill(
        &mut self,
        target: Option<u64>,
        cancel: &AtomicBool,
        step: &mut ErrorStep,
    ) -> Result<bool, Error> {
        while !cancel.load(Ordering::Acquire) {
            *step = ErrorStep::Read;
            let Some(packet) = self.reader.next_packet()? else {
                break;
            };
            if cancel.load(Ordering::Acquire) {
                break;
            }
            if packet.track_id != self.track {
                continue;
            }
            *step = ErrorStep::Decode;
            let audio = self.decoder.decode(&packet)?;
            if cancel.load(Ordering::Acquire) {
                break;
            }
            if audio.frames() == 0 {
                continue;
            }
            let rate = audio.spec().rate();
            let channels = audio.spec().channels().count();
            if target.is_none()
                && (rate != self.rate.get() || channels != usize::from(self.channels.get()))
            {
                return Err(Error::DecodeError("audio format changed during playback"));
            }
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
                self.rate =
                    SampleRate::new(rate).ok_or(Error::DecodeError("invalid sample rate"))?;
                self.channels = ChannelCount::new(channels as u16)
                    .ok_or(Error::DecodeError("invalid channels"))?;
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
            let next = match self.rx.try_recv() {
                Ok(pcm) => pcm,
                Err(TryRecvError::Empty) => self.rx.recv().ok()?,
                Err(TryRecvError::Disconnected) => return None,
            };
            self.replace_chunk(next);
        }
        let sample = self.pcm[self.cursor];
        self.cursor += 1;
        Some(sample)
    }
}

impl Drop for SymphoniaSource {
    fn drop(&mut self) {
        // Dropping rx wakes a blocked sender without joining on the mixer thread.
        self.metrics.stop();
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

pub struct PlaybackSource {
    source: SymphoniaSource,
    channel_index: u16,
    silence: bool,
    rebuffer_frames: u64,
}

impl Iterator for PlaybackSource {
    type Item = f32;
    fn next(&mut self) -> Option<f32> {
        let source = &mut self.source;
        let metrics = &source.metrics;
        if self.channel_index == 0 {
            metrics.callback_ticks.fetch_add(1, Ordering::Relaxed);
            if metrics.cancel.load(Ordering::Acquire)
                || matches!(
                    metrics.reason(),
                    TerminationReason::Error(_) | TerminationReason::Cancelled
                )
            {
                return None;
            }
            if metrics.producer_eof.load(Ordering::Acquire)
                && metrics.buffered_frames.load(Ordering::Acquire) == 0
            {
                return None;
            }
            // Reconsider silence only between interleaved frames.
            self.silence = metrics.underrunning.load(Ordering::Relaxed)
                && metrics.buffered_frames.load(Ordering::Acquire) < self.rebuffer_frames
                && !metrics.producer_eof.load(Ordering::Acquire);
            if !self.silence && source.cursor == source.pcm.len() {
                match source.rx.try_recv() {
                    Ok(next) => source.replace_chunk(next),
                    Err(TryRecvError::Empty)
                        if metrics.producer_eof.load(Ordering::Acquire)
                            && metrics.buffered_frames.load(Ordering::Acquire) == 0 =>
                    {
                        return None;
                    }
                    Err(TryRecvError::Empty) => self.silence = true,
                    Err(TryRecvError::Disconnected) => return None,
                }
            }
            source
                .metrics
                .underrunning
                .store(self.silence, Ordering::Release);
        }
        let sample = if self.silence {
            0.0
        } else {
            let sample = source.pcm[source.cursor];
            source.cursor += 1;
            sample
        };
        self.channel_index += 1;
        if self.channel_index == source.channels.get() {
            self.channel_index = 0;
            if !self.silence {
                source
                    .metrics
                    .consumed_valid_frames
                    .fetch_add(1, Ordering::Relaxed);
                source
                    .metrics
                    .buffered_frames
                    .fetch_sub(1, Ordering::Release);
            }
        }
        Some(sample)
    }
}

impl Source for PlaybackSource {
    fn current_span_len(&self) -> Option<usize> {
        None
    }
    fn channels(&self) -> ChannelCount {
        self.source.channels
    }
    fn sample_rate(&self) -> SampleRate {
        self.source.rate
    }
    fn total_duration(&self) -> Option<Duration> {
        self.source.total_duration()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const TIMEOUT: Duration = Duration::from_secs(2);

    fn source(
        decode: impl FnOnce(&mut Producer) -> Result<(), Error> + Send + 'static,
    ) -> SymphoniaSource {
        SymphoniaSource::buffered(
            (
                SampleRate::new(48_000).unwrap(),
                ChannelCount::new(2).unwrap(),
            ),
            Arc::default(),
            vec![0.0, -0.0],
            0,
            0,
            None,
            decode,
        )
        .unwrap()
    }

    #[test]
    fn chunks_are_frame_aligned_and_bounded() {
        for (rate, channels, expected) in [
            (48_000, 2, (9_600, 35)),
            (1_000, 3, (2_049, 35)),
            (192_000, 8, (153_600, 27)),
            (3_840_000, 8, (1_048_576, 4)),
        ] {
            let layout = buffer_layout(
                SampleRate::new(rate).unwrap(),
                ChannelCount::new(channels).unwrap(),
            );
            assert_eq!(layout, expected);
        }
    }

    #[test]
    fn irregular_packets_and_partial_tail_are_bit_exact() {
        let samples: Vec<_> = (0..32_146).map(|i| (i as f32 - 100.0) / 32_146.0).collect();
        let packets = samples.clone();
        let mut stream = source(move |producer| {
            for packet in packets.chunks(3106) {
                assert!(producer.push(packet));
            }
            Ok(())
        });
        let expected = [0.0, -0.0].into_iter().chain(samples);
        assert!(
            stream
                .by_ref()
                .map(f32::to_bits)
                .eq(expected.map(f32::to_bits))
        );
        assert_eq!(stream.next(), None);
        assert!(!stream.failed.load(Ordering::Acquire));
    }

    #[test]
    fn drop_wakes_producer_blocked_on_full_queue() {
        let (full_tx, full_rx) = mpsc::channel();
        let (done_tx, done_rx) = mpsc::channel();
        let stream = source(move |producer| {
            let packet = vec![1.0; producer.chunk_samples];
            for _ in 0..35 {
                assert!(producer.push(&packet));
            }
            full_tx.send(()).unwrap();
            let sent = producer.push(&packet);
            done_tx
                .send((sent, producer.cancel.load(Ordering::Acquire)))
                .unwrap();
            Ok(())
        });
        full_rx.recv_timeout(TIMEOUT).unwrap();
        assert_eq!(
            done_rx.recv_timeout(Duration::from_millis(25)),
            Err(mpsc::RecvTimeoutError::Timeout)
        );
        let stopped = thread::spawn(move || drop(stream));
        assert_eq!(done_rx.recv_timeout(TIMEOUT).unwrap(), (false, true));
        stopped.join().unwrap();
    }

    #[test]
    fn error_flushes_valid_partial_batch_before_disconnect() {
        let mut stream = source(|producer| {
            assert!(producer.push(&[1.0, 2.0]));
            assert!(producer.push(&[3.0, 4.0]));
            Err(Error::DecodeError("bad packet"))
        });
        assert_eq!(
            stream.by_ref().collect::<Vec<_>>(),
            [0.0, -0.0, 1.0, 2.0, 3.0, 4.0]
        );
        assert!(stream.failed.load(Ordering::Acquire));
    }

    #[test]
    fn buffered_audio_plays_during_producer_stall() {
        let (ready_tx, ready_rx) = mpsc::channel();
        let (resume_tx, resume_rx) = mpsc::channel();
        let mut stream = source(move |producer| {
            let packet = vec![1.0; producer.chunk_samples];
            for _ in 0..35 {
                assert!(producer.push(&packet));
            }
            ready_tx.send(()).unwrap();
            resume_rx.recv_timeout(TIMEOUT).unwrap();
            Ok(())
        });
        ready_rx.recv_timeout(TIMEOUT).unwrap();
        // Hold the producer until the consumer has crossed two chunk boundaries.
        for _ in 0..10 {
            thread::sleep(Duration::from_millis(20));
            assert_eq!(stream.by_ref().take(1920).count(), 1920);
        }
        resume_tx.send(()).unwrap();
    }

    #[test]
    fn first_packet_is_immediate_and_drained_buffer_is_recycled() {
        for length in [2, 9_602] {
            let (resume_tx, resume_rx) = mpsc::channel();
            let mut stream = source(move |producer| {
                assert!(producer.push(&vec![1.0; length]));
                resume_rx.recv_timeout(TIMEOUT).unwrap();
                assert!(producer.push(&[3.0, 4.0]));
                Ok(())
            });
            stream.pcm.reserve(9_600);
            let original = stream.pcm.as_ptr();
            assert_eq!(stream.by_ref().take(length + 2).count(), length + 2);
            resume_tx.send(()).unwrap();
            assert_eq!(stream.next(), Some(3.0));
            assert_eq!(stream.pcm.as_ptr(), original);
            assert_eq!(stream.next(), Some(4.0));
            assert_eq!(stream.next(), None);
        }
    }
}

#[cfg(test)]
mod playback_tests {
    use super::*;
    use std::time::Instant;
    const TIMEOUT: Duration = Duration::from_secs(2);

    fn stalled() -> (
        PlaybackSource,
        Arc<Metrics>,
        mpsc::Sender<Vec<f32>>,
        mpsc::Receiver<()>,
    ) {
        let (tx, rx) = mpsc::channel::<Vec<f32>>();
        let (ready, ack) = mpsc::channel();
        let stream = SymphoniaSource::buffered(
            (
                SampleRate::new(48000).unwrap(),
                ChannelCount::new(2).unwrap(),
            ),
            Arc::default(),
            vec![0.25, -0.25],
            0,
            0,
            None,
            move |producer| {
                while let Ok(samples) = rx.recv_timeout(TIMEOUT) {
                    if !producer.push(&samples) || !producer.flush() {
                        break;
                    }
                    ready.send(()).unwrap();
                }
                Ok(())
            },
        )
        .unwrap();
        let metrics = stream.metrics.clone();
        (stream.into_playback_source(3), metrics, tx, ack)
    }

    #[test]
    fn buffered_stall_is_bit_exact_and_recovery_is_frame_aligned() {
        let (mut stream, metrics, tx, ready) = stalled();
        tx.send(vec![1., -1., 2., -2.]).unwrap();
        ready.recv_timeout(TIMEOUT).unwrap();
        assert_eq!(
            stream.by_ref().take(6).collect::<Vec<_>>(),
            [0.25, -0.25, 1., -1., 2., -2.]
        );
        assert!(!metrics.underrunning.load(Ordering::Acquire));
        let start = Instant::now();
        assert!(stream.by_ref().take(96001).all(|v| v == 0.));
        assert!(start.elapsed() < Duration::from_secs(1));
        assert!(metrics.underrunning.load(Ordering::Acquire));
        assert_eq!(metrics.buffered_frames.load(Ordering::Acquire), 0);
        assert_eq!(metrics.consumed_valid_frames.load(Ordering::Acquire), 3);
        tx.send(vec![3., -3.]).unwrap();
        ready.recv_timeout(TIMEOUT).unwrap();
        assert_eq!(stream.by_ref().take(2).collect::<Vec<_>>(), [0., 0.]);
        tx.send(vec![4., -4., 5., -5.]).unwrap();
        ready.recv_timeout(TIMEOUT).unwrap();
        assert_eq!(stream.next(), Some(0.));
        assert_eq!(
            stream.by_ref().take(6).collect::<Vec<_>>(),
            [3., -3., 4., -4., 5., -5.]
        );
        assert_eq!(metrics.consumed_valid_frames.load(Ordering::Acquire), 6);
        assert!(!metrics.underrunning.load(Ordering::Acquire));
    }

    #[test]
    fn eof_releases_short_tail_even_mid_silence() {
        let (mut stream, metrics, tx, ready) = stalled();
        assert_eq!(
            stream.by_ref().take(3).collect::<Vec<_>>(),
            [0.25, -0.25, 0.]
        );
        tx.send(vec![6., -6.]).unwrap();
        ready.recv_timeout(TIMEOUT).unwrap();
        drop(tx);
        let start = Instant::now();
        while !metrics.producer_eof.load(Ordering::Acquire) {
            assert!(start.elapsed() < TIMEOUT);
            thread::yield_now();
        }
        assert_eq!(stream.by_ref().take(6).collect::<Vec<_>>(), [0., 6., -6.]);
        assert_eq!(metrics.consumed_valid_frames.load(Ordering::Acquire), 2);
    }

    #[test]
    fn producer_panic_is_internal_and_never_silence() {
        let source = SymphoniaSource::buffered(
            (
                SampleRate::new(48000).unwrap(),
                ChannelCount::new(2).unwrap(),
            ),
            Arc::default(),
            vec![1., -1.],
            0,
            0,
            None,
            |_| panic!("test exit"),
        )
        .unwrap();
        let metrics = source.metrics.clone();
        let start = Instant::now();
        while matches!(metrics.reason(), TerminationReason::Running) {
            assert!(start.elapsed() < TIMEOUT);
            thread::yield_now();
        }
        assert!(matches!(metrics.reason(),TerminationReason::Error(e) if e.kind==Internal));
        assert_eq!(source.into_playback_source(3).next(), None);
    }
}
