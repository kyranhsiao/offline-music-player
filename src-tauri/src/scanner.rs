use crate::{
    errors::{ClassifiedError, ErrorStep},
    models::{ScanEvent, Track, TrackExtras, TrackMetaPatch},
    scheduler::{IoScheduler, Work, volume_key},
};
use lofty::{
    config::ParseOptions, file::TaggedFile, picture::PictureType, prelude::*, probe::Probe,
};
#[cfg(test)]
use std::sync::atomic::Ordering::Relaxed;
use std::{
    cmp::Ordering,
    path::{Path, PathBuf},
    sync::{
        Arc,
        atomic::{AtomicU64, Ordering::Acquire},
    },
    time::{Duration, Instant},
};
use walkdir::{DirEntry, WalkDir};

fn include(entry: &DirEntry) -> bool {
    if entry.depth() == 0 {
        return true;
    }
    if entry.file_name().to_string_lossy().starts_with('.') {
        return false;
    }
    let ext = entry
        .path()
        .extension()
        .unwrap_or_default()
        .to_string_lossy()
        .to_ascii_lowercase();
    if entry.file_type().is_dir() {
        !matches!(ext.as_str(), "app" | "bundle" | "framework" | "pkg")
    } else {
        entry.file_type().is_file()
            && matches!(
                ext.as_str(),
                "mp3" | "m4a" | "flac" | "wav" | "ogg" | "opus"
            )
    }
}

// Compare digit runs by magnitude without overflowing on very long file names.
fn natural(a: &str, b: &str) -> Ordering {
    let (mut a, mut b) = (a.as_bytes(), b.as_bytes());
    while !a.is_empty() && !b.is_empty() {
        let cmp = if a[0].is_ascii_digit() && b[0].is_ascii_digit() {
            let (x, y) = (
                a.iter().take_while(|c| c.is_ascii_digit()).count(),
                b.iter().take_while(|c| c.is_ascii_digit()).count(),
            );
            let left = &a[..x][a[..x].iter().take_while(|&&c| c == b'0').count()..];
            let right = &b[..y][b[..y].iter().take_while(|&&c| c == b'0').count()..];
            a = &a[x..];
            b = &b[y..];
            left.len().cmp(&right.len()).then_with(|| left.cmp(right))
        } else {
            let cmp = a[0].cmp(&b[0]);
            a = &a[1..];
            b = &b[1..];
            cmp
        };
        if cmp != Ordering::Equal {
            return cmp;
        }
    }
    a.len().cmp(&b.len())
}

fn io_failure(
    error: &(dyn std::error::Error + 'static),
    step: ErrorStep,
) -> Option<ClassifiedError> {
    let mut cause = Some(error);
    while let Some(err) = cause {
        if let Some(io) = err.downcast_ref::<std::io::Error>() {
            let owned = io
                .raw_os_error()
                .map(std::io::Error::from_raw_os_error)
                .unwrap_or_else(|| io.kind().into());
            return Some(ClassifiedError::io(owned, step));
        }
        cause = err.source();
    }
    None
}

fn scan_io(err: std::io::Error) -> ClassifiedError {
    let mut e = ClassifiedError::io(err, ErrorStep::Scan);
    if !e.explicit_disconnect {
        e.message = "无法读取目录，请检查连接和访问权限。".into();
    }
    e
}

struct Enumeration {
    root: PathBuf,
    walk: walkdir::IntoIter,
    entries: Vec<(String, Track)>,
}
impl Enumeration {
    fn new(root: &Path) -> Result<Self, ClassifiedError> {
        let root = root.canonicalize().map_err(scan_io)?;
        if !root.metadata().map_err(scan_io)?.is_dir() {
            return Err(scan_io(std::io::ErrorKind::NotADirectory.into()));
        }
        let walk = WalkDir::new(&root).follow_links(false).into_iter();
        Ok(Self {
            root,
            walk,
            entries: Vec::new(),
        })
    }
    fn advance(&mut self) -> Result<bool, ClassifiedError> {
        let Some(item) = self.walk.next() else {
            return Ok(false);
        };
        let entry = match item {
            Ok(e) if !include(&e) => {
                if e.file_type().is_dir() {
                    self.walk.skip_current_dir();
                }
                return Ok(true);
            }
            Ok(e) if e.file_type().is_file() => e,
            Err(e) => {
                let root = e.depth() == 0;
                if let Some(err) = e.into_io_error() {
                    let error = scan_io(err);
                    if root || error.explicit_disconnect {
                        return Err(error);
                    }
                }
                return Ok(true);
            }
            _ => return Ok(true),
        };
        let size = match entry.metadata() {
            Ok(meta) => Some(meta.len()),
            Err(err) => {
                if let Some(io) = err.into_io_error() {
                    let error = scan_io(io);
                    if error.explicit_disconnect {
                        return Err(error);
                    }
                }
                None
            }
        };
        let root = &self.root;
        let path = entry.path();
        let Some(id) = path.to_str() else {
            return Ok(true);
        };
        let relative_path = path
            .strip_prefix(root)
            .unwrap_or(path)
            .to_string_lossy()
            .into_owned();
        self.entries.push((
            relative_path.to_lowercase(),
            Track {
                id: id.into(),
                file_size: size,
                file_name: entry.file_name().to_string_lossy().into_owned(),
                relative_path,
                title: path
                    .file_stem()
                    .unwrap_or_default()
                    .to_string_lossy()
                    .into_owned(),
                artist: None,
                album: None,
                duration_ms: None,
                meta_loaded: false,
                unplayable: false,
            },
        ));
        Ok(true)
    }
    fn finish(self) -> Vec<Track> {
        let mut entries = self.entries;
        entries.sort_unstable_by(|(a, x), (b, y)| {
            natural(a, b).then_with(|| x.relative_path.cmp(&y.relative_path))
        });
        entries.into_iter().map(|(_, track)| track).collect()
    }
}

#[cfg(test)]
fn enumerate(root: &Path, canceled: impl Fn() -> bool) -> Result<Vec<Track>, ClassifiedError> {
    let mut walk = Enumeration::new(root)?;
    while !canceled() && walk.advance()? {}
    Ok(walk.finish())
}

fn metadata(track: &Track) -> Result<TrackMetaPatch, ClassifiedError> {
    let mut patch = TrackMetaPatch {
        id: track.id.clone(),
        title: track.title.clone(),
        artist: None,
        album: None,
        duration_ms: None,
    };
    let file = match Probe::open(&track.id)
        .and_then(|p| p.options(ParseOptions::new().read_cover_art(false)).read())
    {
        Ok(file) => file,
        Err(err) => {
            if let Some(e) = io_failure(&err, ErrorStep::Scan)
                && e.explicit_disconnect
            {
                return Err(e);
            }
            return Ok(patch);
        }
    };
    let mut title = None;
    for tag in file.primary_tag().into_iter().chain(file.tags()) {
        title = title.or_else(|| tag.title().and_then(nonempty));
        patch.artist = patch.artist.or_else(|| tag.artist().and_then(nonempty));
        patch.album = patch.album.or_else(|| tag.album().and_then(nonempty));
    }
    if let Some(title) = title {
        patch.title = title;
    }
    let ms = file.properties().duration().as_millis() as u64;
    patch.duration_ms = (ms > 0).then_some(ms);
    Ok(patch)
}

pub fn track_extras(path: &Path) -> Result<TrackExtras, ClassifiedError> {
    let options = ParseOptions::new()
        .read_cover_art(true)
        .read_properties(false);
    match Probe::open(path).and_then(|p| p.options(options).read()) {
        Ok(file) => Ok(TrackExtras {
            artwork: cover(&file),
            lyrics: crate::lyrics::from_file(&file),
        }),
        Err(error) => match io_failure(&error, ErrorStep::Read) {
            Some(e) => Err(e),
            None => Ok(TrackExtras::default()),
        },
    }
}
#[cfg(test)]
fn artwork(path: &Path) -> Option<String> {
    track_extras(path).ok()?.artwork
}
fn cover(file: &TaggedFile) -> Option<String> {
    let mut pictures = file
        .primary_tag()
        .into_iter()
        .chain(file.tags())
        .flat_map(|tag| tag.pictures());
    let picture = pictures
        .clone()
        .find(|p| p.pic_type() == PictureType::CoverFront)
        .or_else(|| pictures.next())?;
    let data = picture.data();
    if data.is_empty() || data.len() > 4 * 1024 * 1024 {
        return None;
    }
    let mime = image_mime(picture.mime_type().map(|m| m.as_str()), data)?;
    Some(format!("data:{mime};base64,{}", base64(data)))
}

fn image_mime<'a>(declared: Option<&'a str>, bytes: &[u8]) -> Option<&'a str> {
    match declared {
        Some("image/jpeg" | "image/png" | "image/webp" | "image/gif" | "image/bmp") => declared,
        _ if bytes.starts_with(b"\xff\xd8\xff") => Some("image/jpeg"),
        _ if bytes.starts_with(b"\x89PNG\r\n\x1a\n") => Some("image/png"),
        _ if bytes.starts_with(b"RIFF") && bytes.get(8..12) == Some(b"WEBP") => Some("image/webp"),
        _ if bytes.starts_with(b"GIF87a") || bytes.starts_with(b"GIF89a") => Some("image/gif"),
        _ if bytes.starts_with(b"BM") => Some("image/bmp"),
        _ => None,
    }
}

fn base64(data: &[u8]) -> String {
    const ALPHABET: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut encoded = String::with_capacity(data.len().div_ceil(3) * 4);
    for chunk in data.chunks(3) {
        let a = chunk[0];
        let b = chunk.get(1).copied().unwrap_or(0);
        let c = chunk.get(2).copied().unwrap_or(0);
        let digit = |index: u8| ALPHABET[index as usize] as char;
        encoded.push(digit(a >> 2));
        encoded.push(digit((a & 3) << 4 | b >> 4));
        encoded.push(if chunk.len() > 1 {
            digit((b & 15) << 2 | c >> 6)
        } else {
            '='
        });
        encoded.push(if chunk.len() > 2 { digit(c & 63) } else { '=' });
    }
    encoded
}

fn nonempty(v: std::borrow::Cow<'_, str>) -> Option<String> {
    let v = v.trim();
    (!v.is_empty()).then(|| v.into())
}

struct Scan {
    directory: String,
    id: u64,
    walk: Option<Enumeration>,
    tracks: Option<std::vec::IntoIter<Track>>,
}
impl Scan {
    fn new(directory: String, id: u64) -> Self {
        Self {
            directory,
            id,
            walk: None,
            tracks: None,
        }
    }
    fn step(&mut self, stop: impl Fn() -> bool) -> Result<Option<ScanEvent>, ClassifiedError> {
        let scan_id = self.id;
        let start = Instant::now();
        let slice = Duration::from_millis(60);
        if let Some(tracks) = &mut self.tracks {
            let mut patches = Vec::with_capacity(32);
            while !stop() && patches.len() < 32 && start.elapsed() < slice {
                let Some(t) = tracks.next() else {
                    break;
                };
                patches.push(metadata(&t)?);
            }
            return Ok(if !patches.is_empty() {
                Some(ScanEvent::MetadataBatch { scan_id, patches })
            } else if tracks.len() == 0 {
                Some(ScanEvent::Finished { scan_id })
            } else {
                None
            });
        }
        if self.walk.is_none() {
            self.walk = Some(Enumeration::new(Path::new(&self.directory))?);
        }
        let walk = self.walk.as_mut().unwrap();
        while !stop() && start.elapsed() < slice {
            if !walk.advance()? {
                let directory = crate::config::clean_accessible_dir(&walk.root.to_string_lossy());
                let tracks = self.walk.take().unwrap().finish();
                self.tracks = Some(tracks.clone().into_iter());
                return Ok(Some(ScanEvent::Started {
                    scan_id,
                    directory,
                    tracks,
                }));
            }
        }
        Ok(None)
    }
}

pub fn schedule(
    directory: String,
    scan_id: u64,
    latest: Arc<AtomicU64>,
    scheduler: &Arc<IoScheduler>,
    emit: impl Fn(ScanEvent) + Send + 'static,
) {
    let volume = volume_key(Path::new(&directory));
    if latest.load(Acquire) != scan_id {
        return;
    }
    let weak = Arc::downgrade(scheduler);
    let mut scan = Scan::new(directory, scan_id);
    let mut terminal = Terminal {
        scan_id,
        emit,
        complete: false,
    };
    scheduler.supersede(Work::Scan);
    scheduler.submit(volume.clone(), Work::Scan, move || {
        let Some(pool) = weak.upgrade() else {
            return false;
        };
        let cancelled = || latest.load(Acquire) != scan_id || pool.faulted(&volume);
        if cancelled() {
            return false;
        }
        let result = scan.step(|| cancelled() || pool.low(&volume));
        if cancelled() {
            return false;
        }
        match result {
            Ok(Some(event)) => {
                terminal.complete = matches!(event, ScanEvent::Finished { .. });
                (terminal.emit)(event);
                !terminal.complete
            }
            Ok(None) => true,
            Err(e) => {
                terminal.complete = true;
                pool.report(&volume, &e);
                (terminal.emit)(ScanEvent::Failed {
                    scan_id,
                    message: e.message,
                });
                false
            }
        }
    });
}

// Eviction or unwinding must also release a waiting scan UI.
struct Terminal<F: Fn(ScanEvent)> {
    scan_id: u64,
    emit: F,
    complete: bool,
}
impl<F: Fn(ScanEvent)> Drop for Terminal<F> {
    fn drop(&mut self) {
        if !self.complete {
            (self.emit)(ScanEvent::Cancelled {
                scan_id: self.scan_id,
            });
        }
    }
}

#[cfg(test)]
pub fn scan(
    directory: String,
    scan_id: u64,
    latest: &AtomicU64,
    mut emit: impl FnMut(ScanEvent) -> Result<(), String>,
) -> Result<(), String> {
    let mut scan = Scan::new(directory, scan_id);
    let cancelled = || latest.load(Acquire) != scan_id;
    while !cancelled() {
        if let Some(event) = scan.step(cancelled).map_err(|e| e.message)?
            && !cancelled()
        {
            let done = matches!(event, ScanEvent::Finished { .. });
            emit(event)?;
            if done {
                break;
            }
        }
    }
    Ok(())
}
#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    #[test]
    fn base64_padding_and_alphabet() {
        assert_eq!(base64(b""), "");
        assert_eq!(base64(b"f"), "Zg==");
        assert_eq!(base64(b"fo"), "Zm8=");
        assert_eq!(base64(b"foobar"), "Zm9vYmFy");
        assert_eq!(base64(&[251, 255, 255]), "+///");
    }

    #[test]
    fn artwork_mime_signatures() {
        for (signature, mime) in [
            (&b"\xff\xd8\xff"[..], "image/jpeg"),
            (b"\x89PNG\r\n\x1a\n", "image/png"),
            (b"RIFF1234WEBP", "image/webp"),
            (b"GIF87a", "image/gif"),
            (b"GIF89a", "image/gif"),
            (b"BM", "image/bmp"),
        ] {
            assert_eq!(image_mime(None, signature), Some(mime));
            assert_eq!(image_mime(Some("unknown"), signature), Some(mime));
        }
        assert_eq!(image_mime(Some("image/tiff"), b"II*\0"), None);
        assert_eq!(image_mime(None, b"RIFF1234WAVE"), None);
        assert_eq!(image_mime(Some("image/svg+xml"), b"<svg/>"), None);
    }

    #[test]
    fn missing_or_invalid_audio_has_no_artwork() {
        let root = tempfile::tempdir().unwrap();
        let path = root.path().join("missing.mp3");
        assert_eq!(artwork(&path), None);
        assert_eq!(
            track_extras(&path).unwrap_err().io_kind,
            Some(std::io::ErrorKind::NotFound)
        );
        fs::write(&path, b"not an audio file").unwrap();
        assert_eq!(artwork(&path), None);
    }

    #[test]
    fn embedded_front_cover_takes_priority() {
        use lofty::{
            config::WriteOptions,
            picture::{MimeType, Picture},
            tag::{Tag, TagType},
        };

        let root = tempfile::tempdir().unwrap();
        let path = root.path().join("test.wav");
        fs::write(&path, b"RIFF&\0\0\0WAVEfmt \x10\0\0\0\x01\0\x01\0\x40\x1f\0\0\x80\x3e\0\0\x02\0\x10\0data\x02\0\0\0\0\0").unwrap();
        assert_eq!(artwork(&path), None);
        let mut tag = Tag::new(TagType::Id3v2);
        tag.push_picture(
            Picture::unchecked(b"GIF89a".to_vec())
                .mime_type(MimeType::Gif)
                .pic_type(PictureType::CoverBack)
                .build(),
        );
        tag.save_to_path(&path, WriteOptions::default()).unwrap();
        assert_eq!(
            artwork(&path).as_deref(),
            Some("data:image/gif;base64,R0lGODlh")
        );
        let png = vec![
            137, 80, 78, 71, 13, 10, 26, 10, 0, 0, 0, 13, 73, 72, 68, 82, 0, 0, 0, 1, 0, 0, 0, 1,
            8, 4, 0, 0, 0, 181, 28, 12, 2, 0, 0, 0, 11, 73, 68, 65, 84, 120, 218, 99, 100, 248, 15,
            0, 1, 5, 1, 1, 39, 24, 227, 102, 0, 0, 0, 0, 73, 69, 78, 68, 174, 66, 96, 130,
        ];
        tag.push_picture(
            Picture::unchecked(png)
                .mime_type(MimeType::Png)
                .pic_type(PictureType::CoverFront)
                .build(),
        );
        tag.insert_text(ItemKey::UnsyncLyrics, "[00:01.00]One read".into());
        tag.save_to_path(&path, WriteOptions::default()).unwrap();
        let extras = track_extras(&path).unwrap();
        assert_eq!(extras.lyrics.unwrap().lines[0].text, "One read");
        assert_eq!(
            extras.artwork.as_deref(),
            Some(
                "data:image/png;base64,iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAQAAAC1HAwCAAAAC0lEQVR42mNk+A8AAQUBAScY42YAAAAASUVORK5CYII="
            )
        );
    }

    #[test]
    fn recursive_natural_order_and_fallback() {
        let root = tempfile::tempdir().unwrap();
        for file in [
            "Disc10/demo.ogg",
            "disc2/T10.MP3",
            "disc2/t2.flac",
            "disc2/.gone.wav",
            ".hidden/a.opus",
            "Thing.app/x.wav",
            "cache.BUNDLE/a.m4a",
            "a.framework/x.mp3",
            "a.pkg/f.opus",
            "lyrics.lrc",
        ] {
            let path = root.path().join(file);
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(path, []).unwrap();
        }
        #[cfg(unix)]
        std::os::unix::fs::symlink(root.path().join("disc2"), root.path().join("link")).unwrap();
        let tracks = enumerate(root.path(), || false).unwrap();
        assert_eq!(
            tracks
                .iter()
                .map(|t| t.file_name.as_str())
                .collect::<Vec<_>>(),
            ["t2.flac", "T10.MP3", "demo.ogg"]
        );
        let p = metadata(&tracks[0]).unwrap();
        assert_eq!(p.title, "t2");
        assert!(p.duration_ms.is_none() && p.album.is_none() && p.artist.is_none());
    }

    #[test]
    fn batches_are_ordered_and_cancelable() {
        let root = tempfile::tempdir().unwrap();
        for i in 0..70 {
            fs::write(root.path().join(format!("{i}.mp3")), []).unwrap();
        }
        let latest = AtomicU64::new(1);
        let mut events = Vec::new();
        scan(root.path().to_str().unwrap().into(), 1, &latest, |e| {
            events.push(e);
            Ok(())
        })
        .unwrap();
        assert!(matches!(events.first(), Some(ScanEvent::Started { .. })));
        assert!(matches!(events.last(), Some(ScanEvent::Finished { .. })));
        assert_eq!(
            events
                .iter()
                .map(|e| if let ScanEvent::MetadataBatch { patches, .. } = e {
                    assert!(patches.len() <= 32);
                    patches.len()
                } else {
                    0
                })
                .sum::<usize>(),
            70
        );
        scan(root.path().to_str().unwrap().into(), 1, &latest, |e| {
            assert!(matches!(e, ScanEvent::Started { .. }));
            latest.store(2, Relaxed);
            Ok(())
        })
        .unwrap();
    }
}
