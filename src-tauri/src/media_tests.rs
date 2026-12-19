use crate::{
    decoder::{OpenError, SymphoniaSource},
    models::ScanEvent,
    scanner,
};
use rodio::Source;
use std::{
    path::Path,
    process::Command,
    sync::atomic::{AtomicU64, Ordering},
};

fn samples(path: &Path, ms: u64) -> Vec<f32> {
    let mut source = SymphoniaSource::open_at(path, ms).unwrap();
    assert_eq!(source.channels().get(), 2);
    assert_eq!(source.sample_rate().get(), 48000);
    assert!(source.duration_ms.unwrap().abs_diff(3000) < 50);
    assert!(source.start_ms.abs_diff(ms) < 2);
    let data: Vec<_> = source.by_ref().collect();
    assert!(!source.failed.load(Ordering::Acquire));
    assert!(data.iter().any(|s| s.abs() > 0.01));
    assert!(data.iter().all(|s| s.is_finite()));
    assert!((data.len() / 2).abs_diff((3000 - ms) as usize * 48) < 1700);
    data
}

#[test]
fn tags_decode_seek_and_replay() {
    let temp = tempfile::tempdir().unwrap();
    let cases = [
        ("曲目.mp3", "libmp3lame"),
        ("AAC.m4a", "aac"),
        ("ALAC.m4a", "alac"),
        ("无损.flac", "flac"),
        ("原声.wav", "pcm_s16le"),
        ("Vorbis.ogg", "libvorbis"),
        ("Opus.opus", "libopus"),
    ];
    for (name, codec) in cases {
        let path = temp.path().join(name);
        let status = Command::new("ffmpeg")
            .args([
                "-nostdin",
                "-loglevel",
                "error",
                "-f",
                "lavfi",
                "-i",
                "sine=frequency=440:sample_rate=48000:duration=3",
                "-ac",
                "2",
                "-c:a",
                codec,
                "-metadata",
                "title=测试曲",
                "-metadata",
                "artist=演奏者",
                "-metadata",
                "album=样本集",
            ])
            .arg(&path)
            .status()
            .expect("install ffmpeg to run media tests");
        assert!(status.success(), "{name}");
        let all = samples(&path, 0);
        let middle = samples(&path, 1523);
        samples(&path, 2910);
        assert!(matches!(
            SymphoniaSource::open_at(&path, 2990),
            Err(OpenError::AtEnd)
        ));
        assert!(matches!(
            SymphoniaSource::open_at(&path, 4000),
            Err(OpenError::AtEnd)
        ));
        if name.ends_with(".m4a") {
            assert_eq!(samples(&path, 0).len(), all.len());
        }
        if codec == "libopus" {
            assert_eq!(all.len(), 3000 * 96);
            assert_eq!(middle.len(), 1477 * 96);
            let reference = &all[1523 * 96..1543 * 96];
            let squared_error: f32 = reference
                .iter()
                .zip(&middle)
                .map(|(x, y)| (x - y).powi(2))
                .sum();
            let energy: f32 = reference.iter().map(|x| x * x).sum();
            assert!((squared_error / energy).sqrt() < 0.15);
        }
    }
    let mut loaded = 0;
    scanner::scan(
        temp.path().to_str().unwrap().into(),
        1,
        &AtomicU64::new(1),
        |event| {
            if let ScanEvent::MetadataBatch { patches, .. } = event {
                for p in patches {
                    assert_eq!(p.title, "测试曲", "{}", p.id);
                    assert_eq!(p.artist.as_deref(), Some("演奏者"));
                    assert_eq!(p.album.as_deref(), Some("样本集"));
                    assert!(p.duration_ms.unwrap().abs_diff(3000) < 50);
                    loaded += 1;
                }
            }
            Ok(())
        },
    )
    .unwrap();
    assert_eq!(loaded, 7);
}
