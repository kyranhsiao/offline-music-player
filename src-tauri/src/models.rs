use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Serialize, PartialEq, Eq)]
pub struct LyricLine {
    pub time_ms: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub end_ms: Option<u64>,
    pub text: String,
}

#[derive(Clone, Debug, Serialize, PartialEq, Eq)]
pub struct TrackLyrics {
    pub synced: bool,
    pub lines: Vec<LyricLine>,
}

#[derive(Clone, Debug, Serialize)]
pub struct Track {
    pub id: String,
    pub file_size: Option<u64>,
    pub file_name: String,
    pub relative_path: String,
    pub title: String,
    pub artist: Option<String>,
    pub album: Option<String>,
    pub duration_ms: Option<u64>,
    pub meta_loaded: bool,
    pub unplayable: bool,
}

#[derive(Clone, Debug, Serialize)]
pub struct TrackMetaPatch {
    pub id: String,
    pub title: String,
    pub artist: Option<String>,
    pub album: Option<String>,
    pub duration_ms: Option<u64>,
}

#[derive(Clone, Copy, Debug, Default, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum PlayMode {
    #[default]
    Sequential,
    ListLoop,
    SingleLoop,
    Shuffle,
}

#[derive(Clone, Serialize)]
pub struct PlaybackSnapshot {
    #[serde(flatten)]
    pub position: PlaybackPosition,
    pub track_id: Option<String>,
    pub playing: bool,
    pub phase: PlaybackPhase,
    pub play_requested: bool,
    pub can_retry: bool,
    pub mode: PlayMode,
    pub volume: f32,
    pub muted: bool,
    pub can_prev: bool,
    pub can_next: bool,
}

#[derive(Clone, Serialize)]
pub struct PlaybackPosition {
    pub playback_id: u64,
    pub seq: u64,
    pub position_ms: u64,
    pub duration_ms: Option<u64>,
}

#[derive(Serialize)]
pub struct InitialState {
    pub last_directory: Option<String>,
    pub theme: crate::config::Theme,
    pub directory: Option<String>,
    pub tracks: Vec<Track>,
    pub playback: PlaybackSnapshot,
}

#[derive(Clone, Serialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum ScanEvent {
    Started {
        scan_id: u64,
        directory: String,
        tracks: Vec<Track>,
    },
    MetadataBatch {
        scan_id: u64,
        patches: Vec<TrackMetaPatch>,
    },
    Cancelled {
        scan_id: u64,
    },
    Failed {
        scan_id: u64,
        message: String,
    },
    Finished {
        scan_id: u64,
    },
}

#[derive(Clone, Serialize)]
pub struct PlayerErrorEvent {
    pub kind: PlaybackErrorKind,
    pub playback_id: u64,
    pub retryable: bool,
    pub os_code: Option<i32>,
    pub track_id: Option<String>,
    pub message: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PlaybackErrorKind {
    Content,
    FileMissing,
    PermissionDenied,
    StorageUnavailable,
    OutputUnavailable,
    Internal,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PlaybackPhase {
    Idle,
    Opening,
    Playing,
    Paused,
    Seeking,
    Buffering,
    StorageUnavailable,
    OutputUnavailable,
}

#[derive(Clone, Default, Debug, Serialize)]
pub struct TrackExtras {
    pub artwork: Option<String>,
    pub lyrics: Option<TrackLyrics>,
}
