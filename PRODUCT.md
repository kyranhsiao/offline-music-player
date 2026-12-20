# Product

<!-- impeccable:product-schema 1 -->

## Platform

web

## Users

Desktop listeners who keep local audio libraries in folders across macOS, Windows, and Linux and want an immediate, lightweight player without cloud accounts, library imports, or database indexing friction.

## Product Purpose

MusicPlayer turns any local directory into a directly playable, fast-loading playlist. Success means picking a folder once, starting playback immediately while metadata fills in progressively, quickly locating any song, artist, or album in the current folder, and controlling playback smoothly across large folders without visual clutter or format failures.

## Positioning

Directory-first cross-platform desktop music player backed by a single-authority pure Rust audio engine (`rodio` + `symphonia` + `symphonia-opus` + `lofty`) wrapped in Tauri v2 + React, ensuring identical decoding, seeking, and queue behavior across operating systems with minimal footprint.

## Operating Context

- Desktop application window (`960x640` default, `720x460` minimum) running alongside other daily desktop tasks.
- Frequently operated in both light and dark desktop environments, with keyboard shortcuts (`Space` play/pause, `Cmd/Ctrl + Left/Right` previous/next, `Cmd/Ctrl + F` focus search, `Escape` clear/blur search or exit Immersive Mode, `ArrowDown` jump from search to first matching track) and pointer control over large virtualized track lists.
- Supports recursive directory scanning, progressive metadata patching, and graceful degradation when tags are missing or files are unplayable.

## Capabilities and Constraints

- **Audio formats**: MP3, M4A (AAC-LC / ALAC), FLAC, WAV, Ogg Vorbis, Ogg Opus via Rust backend.
- **Core features**: Native directory picker, last-directory persistence, manual rescan, unified header search bar (real-time multi-term case-insensitive filtering across song title, artist, and album with inline match highlighting while keeping the full-directory Rust playback queue intact), virtualized track list (`#`, title, artist, album, duration), click/Enter to play, current track indication, unplayable track marking, four playback modes (sequential, list loop, single loop, shuffle with cross-round history), scrubbing timeline, volume and mute control, error alerts.
- **Permitted extensions**: Extending the Rust backend with on-demand `lofty` embedded cover-art and embedded lyrics extraction to supply real album artwork, ambient backdrop tinting, and dynamic synchronized lyrics; System/Light/Dark appearance cycling; portable USB config storage; minimal album-cover-triggered Immersive Mode (solo centered artwork when no lyrics exist, or two-column scrolling dynamic lyrics on the left and artwork on the right when embedded lyrics exist, above bottom metadata, progress scrubber, and previous/play-pause/next controls).
- **Explicit non-goals**: No unrelated feature expansion (no playlists DB, equalizer, online lyrics fetching, or cloud sync).
- **Technical constraints**: Tauri v2 CSP (`default-src 'self'; connect-src ipc: http://ipc.localhost; style-src 'self' 'unsafe-inline'; img-src 'self' data:`) disallows external fonts or remote assets; virtualized scrolling must stay decoupled from playback position ticks.

## Brand Commitments

- **Name**: MusicPlayer
- **Language**: Simplified Chinese UI copy (`zh-CN`).
- **Binding visual direction**: Apple iOS 27 Liquid Glass design language (Clear translucent glass only — no Tinted toggle; fresh non-glaring botanical green accent; crisp luminous light canvas and deep obsidian dark canvas; Liquid Glass floating header, player dock, alert capsule, and active playing track pill; minimal smooth ease-in-out Immersive Mode).

## Evidence on Hand

- Existing Rust + Tauri v2 backend (`src-tauri/src/`) with `lofty` metadata reader and 7-format audio integration tests (`media_tests.rs`).
- Existing React 19 + TypeScript frontend (`src/`).
- No pre-bundled commercial artwork or external brand media; real cover art comes dynamically from user audio files when present, with honest procedural fallback when absent.

## Product Principles

1. **Content stays primary**: The track list remains clean, scannable, and unobstructed; chrome floats cleanly without turning data rows into noisy decoration.
2. **Instant responsiveness**: Large folders open and scroll smoothly without blocking on metadata or artwork extraction.
3. **Calm precision**: Controls behave predictably across pointer and keyboard, with explicit feedback for active, loading, disabled, and unplayable states.
4. **Honest material restraint**: Preserve the minimal core feature set; any appearance control serves legibility and comfort rather than visual gimmicks.

## Accessibility & Inclusion

- Full keyboard operability (`Tab`, `Enter`, `Space`, `Escape`, `Cmd/Ctrl + F`, `ArrowDown`, `Cmd/Ctrl + Arrow`), visible focus indicators, semantic ARIA roles (`search`, `table`, `row`, `columnheader`, `dialog`, `alert`, `status`), polite screen-reader announcements for filtered match counts, legible text and match-highlight contrast across both light and dark Clear Liquid Glass appearances, and `prefers-reduced-motion` / `prefers-reduced-transparency` respect.
