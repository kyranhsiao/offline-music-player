use crate::models::{PlaybackErrorKind, PlaybackPhase};
use serde::Serialize;
use std::collections::VecDeque;

const CAPACITY: usize = 200;

// The export accepts only closed event names, enums and counters, never free-form text.
#[derive(Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Event {
    PhaseChange,
    Error,
    OpenStart,
    OpenTimeout,
    Seek,
    Retry,
    Cancel,
    OutputStall,
    BufferExhausted,
    ScanStart,
    ScanCancel,
    ScanFail,
    VolumeFault,
    ConfigSaveFailed,
}
#[derive(Clone, Serialize)]
pub struct Summary {
    pub phase: PlaybackPhase,
    pub playback_id: u64,
    pub buffered_ms: Option<u64>,
    pub inflight_tasks: usize,
}
#[derive(Clone, Serialize)]
#[serde(rename_all = "snake_case")]
pub struct DiagnosticEntry {
    elapsed_ms: u64,
    last_elapsed_ms: u64,
    repeat_count: u32,
    playback_id: u64,
    event: Event,
    phase: Option<PlaybackPhase>,
    buffered_ms: Option<u64>,
    since_last_valid_frame_ms: Option<u64>,
    inflight_tasks: usize,
    error_kind: Option<PlaybackErrorKind>,
    os_code: Option<i32>,
}
#[derive(Default)]
pub struct DiagnosticsBuffer(VecDeque<DiagnosticEntry>);
#[derive(Serialize)]
pub struct DiagnosticsExport {
    schema_version: u8,
    app: &'static str,
    os: &'static str,
    arch: &'static str,
    uptime_ms: u64,
    summary: Summary,
    events: VecDeque<DiagnosticEntry>,
}
impl DiagnosticsBuffer {
    pub fn record(
        &mut self,
        now: u64,
        summary: Summary,
        event: Event,
        since: Option<u64>,
        kind: Option<PlaybackErrorKind>,
        os_code: Option<i32>,
    ) {
        if let Some(last) = self.0.back_mut()
            && last.playback_id == summary.playback_id
            && last.event == event
            && last.phase == Some(summary.phase)
            && last.error_kind == kind
            && last.os_code == os_code
        {
            last.last_elapsed_ms = now;
            last.repeat_count = last.repeat_count.saturating_add(1);
            last.buffered_ms = summary.buffered_ms;
            last.since_last_valid_frame_ms = since;
            last.inflight_tasks = summary.inflight_tasks;
            return;
        }
        if self.0.len() == CAPACITY {
            self.0.pop_front();
        }
        self.0.push_back(DiagnosticEntry {
            elapsed_ms: now,
            last_elapsed_ms: now,
            repeat_count: 1,
            playback_id: summary.playback_id,
            event,
            phase: Some(summary.phase),
            buffered_ms: summary.buffered_ms,
            since_last_valid_frame_ms: since,
            inflight_tasks: summary.inflight_tasks,
            error_kind: kind,
            os_code,
        });
    }
    pub fn export(&self, uptime_ms: u64, summary: Summary) -> DiagnosticsExport {
        DiagnosticsExport {
            schema_version: 1,
            app: "MusicPlayer",
            os: std::env::consts::OS,
            arch: std::env::consts::ARCH,
            uptime_ms,
            summary,
            events: self.0.clone(),
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn bounded_and_deduplicated_by_session() {
        let mut ring = DiagnosticsBuffer::default();
        let mut summary = Summary {
            phase: PlaybackPhase::Paused,
            playback_id: 0,
            buffered_ms: Some(50),
            inflight_tasks: 1,
        };
        for i in 0..250 {
            summary.playback_id = i;
            for j in 0..2 {
                ring.record(
                    2 * i + j,
                    summary.clone(),
                    Event::Error,
                    None,
                    Some(PlaybackErrorKind::Internal),
                    None,
                );
            }
        }
        let out = serde_json::to_value(ring.export(500, summary)).unwrap();
        let entries = out["events"].as_array().unwrap();
        assert_eq!(entries.len(), 200);
        assert_eq!(entries[0]["playback_id"], 50);
        assert_eq!(entries[199]["last_elapsed_ms"], 499);
        assert_eq!(entries[199]["repeat_count"], 2);
        assert_eq!(out["schema_version"], 1);
    }
}
