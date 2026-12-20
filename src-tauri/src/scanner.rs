use crate::models::{ScanEvent, Track, TrackMetaPatch};
use lofty::{config::ParseOptions, picture::PictureType, prelude::*, probe::Probe};
use std::{
    cmp::Ordering,
    path::Path,
    sync::{
        atomic::{AtomicU64, AtomicUsize, Ordering::Relaxed},
        mpsc,
    },
    thread,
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

fn enumerate(root: &Path, canceled: impl Fn() -> bool) -> Result<Vec<Track>, String> {
    if !root.is_dir() {
        return Err("目录不存在或无法访问，请重新选择。".into());
    }
    let mut entries = Vec::new();
    for entry in WalkDir::new(root)
        .follow_links(false)
        .into_iter()
        .filter_entry(include)
    {
        if canceled() {
            return Ok(Vec::new());
        }
        let entry = match entry {
            Ok(e) => e,
            Err(e) if e.depth() == 0 => return Err(format!("无法读取目录：{e}")),
            Err(_) => continue,
        };
        if !entry.file_type().is_file() {
            continue;
        }
        let path = entry.path();
        let Some(id) = path.to_str() else {
            continue;
        };
        let relative_path = path
            .strip_prefix(root)
            .unwrap_or(path)
            .to_string_lossy()
            .into_owned();
        entries.push((
            relative_path.to_lowercase(),
            Track {
                id: id.into(),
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
    }
    entries.sort_unstable_by(|(a, x), (b, y)| {
        natural(a, b).then_with(|| x.relative_path.cmp(&y.relative_path))
    });
    Ok(entries.into_iter().map(|(_, track)| track).collect())
}

pub(crate) fn metadata(track: &Track) -> TrackMetaPatch {
    let mut patch = TrackMetaPatch {
        id: track.id.clone(),
        title: track.title.clone(),
        artist: None,
        album: None,
        duration_ms: None,
    };
    let Ok(file) = Probe::open(&track.id)
        .and_then(|p| p.options(ParseOptions::new().read_cover_art(false)).read())
    else {
        return patch;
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
    patch
}

pub fn artwork(path: &Path) -> Option<String> {
    let file = Probe::open(path)
        .and_then(|p| p.options(ParseOptions::new().read_cover_art(true)).read())
        .ok()?;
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

pub fn scan(
    directory: String,
    scan_id: u64,
    latest: &AtomicU64,
    mut emit: impl FnMut(ScanEvent) -> Result<(), String>,
) -> Result<(), String> {
    let canceled = || latest.load(Relaxed) != scan_id;
    let root = Path::new(&directory)
        .canonicalize()
        .map_err(|_| "目录不存在或无法访问，请重新选择。")?;
    let tracks = enumerate(&root, canceled)?;
    if canceled() {
        return Ok(());
    }
    emit(ScanEvent::Started {
        scan_id,
        directory: crate::config::clean_accessible_dir(&root.to_string_lossy()),
        tracks: tracks.clone(),
    })?;
    let next = AtomicUsize::new(0);
    thread::scope(|scope| {
        let (tx, rx) = mpsc::sync_channel(64);
        for _ in 0..tracks.len().min(4) {
            let (tx, tracks, next) = (tx.clone(), &tracks, &next);
            scope.spawn(move || {
                while !canceled() {
                    let Some(track) = tracks.get(next.fetch_add(1, Relaxed)) else {
                        break;
                    };
                    if tx.send(metadata(track)).is_err() {
                        break;
                    }
                }
            });
        }
        drop(tx);
        let mut batch = Vec::with_capacity(32);
        let mut last = Instant::now();
        while !canceled() {
            let done =
                match rx.recv_timeout(Duration::from_millis(60).saturating_sub(last.elapsed())) {
                    Ok(patch) => {
                        batch.push(patch);
                        false
                    }
                    Err(mpsc::RecvTimeoutError::Timeout) => false,
                    Err(mpsc::RecvTimeoutError::Disconnected) => true,
                };
            if done || batch.len() >= 32 || last.elapsed() >= Duration::from_millis(60) {
                if !batch.is_empty() && !canceled() {
                    emit(ScanEvent::MetadataBatch {
                        scan_id,
                        patches: std::mem::take(&mut batch),
                    })?;
                }
                last = Instant::now();
            }
            if done {
                break;
            }
        }
        if !canceled() {
            emit(ScanEvent::Finished { scan_id })?;
        }
        Ok(())
    })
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
        tag.save_to_path(&path, WriteOptions::default()).unwrap();
        assert_eq!(
            artwork(&path).as_deref(),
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
        let p = metadata(&tracks[0]);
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
