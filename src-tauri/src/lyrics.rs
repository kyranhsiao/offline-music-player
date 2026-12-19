use crate::models::{LyricLine, TrackLyrics};
use lofty::{
    ape::ApeTag,
    config::ParseOptions,
    id3::v2::{Frame, Id3v2Tag},
    mp4::{AtomData, AtomIdent, Ilst},
    ogg::tag::VorbisComments,
    prelude::*,
    probe::Probe,
    tag::{Tag, TagType},
};
use std::{collections::HashSet, path::Path};

const MAX_BYTES: usize = 512 * 1024;

pub(crate) fn lyrics(path: &Path) -> Option<TrackLyrics> {
    let options = ParseOptions::new()
        .read_cover_art(false)
        .read_properties(false);
    let file = Probe::open(path).ok()?.options(options).read().ok()?;
    let primary = file.primary_tag();
    let mut fallback = None;
    for tag in primary.into_iter().chain(
        file.tags()
            .iter()
            .filter(|t| !primary.is_some_and(|p| std::ptr::eq(p, *t))),
    ) {
        if let Some(synced) = from_tag(tag, &mut fallback) {
            return Some(synced);
        }
    }
    fallback
}

fn lyric_key(key: &str) -> bool {
    ["LYRICS", "SYNCEDLYRICS", "UNSYNCEDLYRICS"]
        .iter()
        .any(|k| key.eq_ignore_ascii_case(k))
}

fn from_tag(tag: &Tag, fallback: &mut Option<TrackLyrics>) -> Option<TrackLyrics> {
    let mut consider = |raw: &str| {
        let parsed = parse_lyrics(raw)?;
        if parsed.synced {
            return Some(parsed);
        }
        fallback.get_or_insert(parsed);
        None
    };
    let synced = tag
        .get_strings(ItemKey::Lyrics)
        .chain(tag.get_strings(ItemKey::UnsyncLyrics))
        .find_map(&mut consider);
    if synced.is_some() || !tag.has_format_specific_items() {
        return synced;
    }

    // Lofty retains unmapped keys in the native companion tag.
    match tag.tag_type() {
        TagType::VorbisComments => VorbisComments::from(tag.clone())
            .items()
            .filter(|(k, _)| lyric_key(k))
            .find_map(|(_, text)| consider(text)),
        TagType::Id3v2 => Id3v2Tag::from(tag.clone())
            .into_iter()
            .find_map(|frame| match frame {
                Frame::UserText(t) if lyric_key(&t.description) => consider(&t.content),
                _ => None,
            }),
        TagType::Ape => ApeTag::from(tag.clone())
            .into_iter()
            .filter(|item| lyric_key(item.key()))
            .find_map(|item| consider(item.value().text()?)),
        TagType::Mp4Ilst => Ilst::from(tag.clone()).into_iter().find_map(|atom| {
            if !matches!(atom.ident(), AtomIdent::Freeform { name, .. } if lyric_key(name)) {
                return None;
            }
            atom.data().find_map(|value| match value {
                AtomData::UTF8(text) | AtomData::UTF16(text) => consider(text),
                _ => None,
            })
        }),
        _ => None,
    }
}

fn timestamp(tag: &str) -> Option<u64> {
    let (first, rest) = tag.split_once(':')?;
    let (minutes, rest) = match rest.split_once(':') {
        Some((minutes, seconds)) if seconds.contains('.') => {
            let minutes = minutes.parse::<u64>().ok()?;
            if minutes >= 60 {
                return None;
            }
            (
                first
                    .parse::<u64>()
                    .ok()?
                    .checked_mul(60)?
                    .checked_add(minutes)?,
                seconds,
            )
        }
        _ => (first.parse::<u64>().ok()?, rest),
    };
    let (seconds, fraction) = rest.split_once(['.', ':']).unwrap_or((rest, ""));
    let seconds = seconds.parse::<u64>().ok()?;
    if seconds >= 60 || !fraction.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    let ms = fraction
        .bytes()
        .take(3)
        .zip([100, 10, 1])
        .map(|(b, scale)| u64::from(b - b'0') * scale)
        .sum::<u64>();
    minutes
        .checked_mul(60_000)?
        .checked_add(seconds * 1000 + ms)
}

fn parse_lyrics(raw: &str) -> Option<TrackLyrics> {
    if raw.len() > MAX_BYTES {
        return None;
    }
    let mut offset = 0_i64;
    let mut plain = Vec::new();
    let mut timed = Vec::new();
    let mut stamps = Vec::new();
    let mut budget = MAX_BYTES;
    for line in raw.trim_start_matches('\u{feff}').split(['\r', '\n']) {
        let mut text = line.trim();
        stamps.clear();
        while let Some((tag, tail)) = text.strip_prefix('[').and_then(|s| s.split_once(']')) {
            if let Some(ms) = timestamp(tag) {
                stamps.push(ms);
            } else if let Some((key, value)) = tag.split_once(':') {
                match key.trim().to_ascii_lowercase().as_str() {
                    "offset" => offset = value.trim().parse().unwrap_or(offset),
                    "ti" | "ar" | "al" | "au" | "by" | "re" | "ve" | "length" | "id" => {}
                    _ => break,
                }
            } else {
                break;
            }
            text = tail.trim_start();
        }
        if stamps.is_empty() {
            if !text.is_empty() {
                plain.push(text);
            }
        } else {
            // Bound expansion of a long line with thousands of timestamps.
            budget = budget.checked_sub(text.len().checked_mul(stamps.len())?)?;
            timed.extend(stamps.iter().map(|&time| (time, text)));
        }
    }
    if timed.iter().all(|(_, text)| text.is_empty()) {
        return (!plain.is_empty()).then(|| TrackLyrics {
            synced: false,
            lines: plain
                .into_iter()
                .map(|text| LyricLine {
                    time_ms: None,
                    end_ms: None,
                    text: text.into(),
                })
                .collect(),
        });
    }
    for (time, _) in &mut timed {
        *time = if offset > 0 {
            time.saturating_sub(offset as u64)
        } else {
            time.saturating_add(offset.unsigned_abs())
        };
    }
    timed.sort_by_key(|&(time, _)| time);
    let mut lines: Vec<LyricLine> = Vec::new();
    let mut seen = HashSet::new();
    for group in timed.chunk_by(|a, b| a.0 == b.0) {
        seen.clear();
        let mut text = String::new();
        for &(_, part) in group {
            if part.is_empty() {
                // Process boundaries before adding text at the same timestamp.
                if let Some(previous) = lines.last_mut() {
                    previous.end_ms.get_or_insert(group[0].0);
                }
            } else if seen.insert(part) {
                if !text.is_empty() {
                    text.push('\n');
                }
                text.push_str(part);
            }
        }
        if !text.is_empty() {
            lines.push(LyricLine {
                time_ms: Some(group[0].0),
                end_ms: None,
                text,
            });
        }
    }
    Some(TrackLyrics {
        synced: true,
        lines,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn timed(raw: &str) -> Vec<(u64, String)> {
        let parsed = parse_lyrics(raw).unwrap();
        assert!(parsed.synced);
        parsed
            .lines
            .into_iter()
            .map(|l| (l.time_ms.unwrap(), l.text))
            .collect()
    }

    #[test]
    fn sorts_expands_and_groups_translations() {
        let lines = timed(
            "\u{feff}[ti:Title]\r\n[00:10.00][01:00.50] Chorus \r[00:02] A\n[00:10]副歌\n[00:10]Chorus\n[00:37.29]\n[04:17.26]  ",
        );
        assert_eq!(
            lines,
            [
                (2000, "A".into()),
                (10000, "Chorus\n副歌".into()),
                (60500, "Chorus".into())
            ]
        );
    }

    #[test]
    fn first_empty_timestamp_ends_only_the_preceding_phrase() {
        let parsed = parse_lyrics(
            "[00:00]\n[00:01]A\n[00:03][00:02]\n[00:04]B\n[00:05]C\n[00:05]\n[00:07]D\n[00:09]\n[offset:500]",
        ).unwrap();
        let ends: Vec<_> = parsed.lines.iter().map(|line| line.end_ms).collect();
        assert_eq!(ends, [Some(1500), Some(4500), None, Some(8500)]);
        let plain = parse_lyrics("[00:09]\nplain").unwrap();
        assert!(!plain.synced);
        assert_eq!(plain.lines[0].end_ms, None);
    }

    #[test]
    fn parses_precisions_and_signed_offsets() {
        let lines = timed(
            "[00:00.1]a\n[00:01.12]b\n[00:02.123]c\n[00:03:45]d\n[01:02:03.4567]e\n[offset:+500]",
        );
        assert_eq!(
            lines.iter().map(|l| l.0).collect::<Vec<_>>(),
            [0, 620, 1623, 2950, 3722956]
        );
        assert_eq!(timed("[offset:-500]\n[00:02]line")[0].0, 2500);
        assert_eq!(timed("[offset:500]\n[00:02]line")[0].0, 1500);
    }

    #[test]
    fn falls_back_to_plain_text_and_rejects_empty_or_oversized_tags() {
        let parsed = parse_lyrics("[ar:artist]\r\n  Hello  \r\r 世界 ").unwrap();
        assert!(!parsed.synced);
        assert_eq!(
            parsed
                .lines
                .iter()
                .map(|l| (l.time_ms, l.text.as_str()))
                .collect::<Vec<_>>(),
            [(None, "Hello"), (None, "世界")]
        );
        assert!(parse_lyrics("   \r\n").is_none());
        assert!(parse_lyrics("[by:me]\n[al:x]\n[ve:1][re:r]\n[00:01]").is_none());
        assert!(parse_lyrics(&"x".repeat(MAX_BYTES + 1)).is_none());
    }

    #[test]
    fn custom_synced_field_takes_priority_over_plain_text() {
        let mut tag = VorbisComments::new();
        tag.push("LYRICS".into(), "plain".into());
        tag.push("SyncedLyrics".into(), "[00:01]timed".into());
        let mut fallback = None;
        let parsed = from_tag(&tag.into(), &mut fallback).unwrap();
        assert!(parsed.synced);
        assert_eq!(parsed.lines[0].text, "timed");
        assert_eq!(fallback.unwrap().lines[0].text, "plain");
    }

    #[test]
    fn local_flac_lyrics() {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../test-music");
        if !dir.is_dir() {
            return;
        }
        for (name, start, fragment) in [
            ("爱久见人心 - 爱久见人心.flac", 0, "爱久见人心"),
            ("爱你不是两三天 - 勇气.flac", 22990, "退给你的信"),
            (
                "爱情之所以为爱情 - 靜茹 & 情歌 別再为他流泪.flac",
                0,
                "爱情之所以为爱情",
            ),
        ] {
            let parsed = lyrics(&dir.join(name)).unwrap();
            assert!(parsed.synced);
            assert_eq!(parsed.lines[0].time_ms, Some(start));
            assert!(parsed.lines.iter().any(|l| l.text.contains(fragment)));
            assert!(parsed.lines.iter().all(|l| !l.text.trim().is_empty()));
            if name.starts_with("爱情") {
                for (start, end) in [(33610, 37290), (46130, 54830), (247780, 257260)] {
                    let line = parsed
                        .lines
                        .iter()
                        .find(|l| l.time_ms == Some(start))
                        .unwrap();
                    assert_eq!(line.end_ms, Some(end));
                }
                assert!(
                    !parsed
                        .lines
                        .iter()
                        .any(|l| matches!(l.time_ms, Some(37290 | 257260)))
                );
            } else if name.starts_with("爱你") {
                assert_eq!(parsed.lines.last().unwrap().end_ms, Some(239080));
            }
        }
    }
}
