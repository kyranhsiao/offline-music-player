mod audio;
mod config;
mod decoder;
mod lyrics;
#[cfg(test)]
mod media_tests;
mod models;
mod queue;
mod scanner;

use audio::{Command, Controller};
use models::{InitialState, PlayMode, PlaybackSnapshot, ScanEvent, TrackLyrics};
use std::{path::Path, sync::atomic::Ordering};
use tauri::{AppHandle, Manager, State, async_runtime, ipc::Channel};
use tauri_plugin_dialog::DialogExt;

#[tauri::command]
async fn get_initial_state(controller: State<'_, Controller>) -> Result<InitialState, String> {
    let (tx, mut rx) = async_runtime::channel(1);
    controller.send(Command::Initial(tx))?;
    rx.recv().await.ok_or_else(|| "无法读取播放状态。".into())
}

#[tauri::command]
async fn pick_directory(app: AppHandle) -> Result<Option<String>, String> {
    let (tx, mut rx) = async_runtime::channel(1);
    app.dialog().file().pick_folder(move |selected| {
        let _ = tx.try_send(selected);
    });
    rx.recv()
        .await
        .flatten()
        .map(|p| {
            p.into_path()
                .map(|path| config::clean_accessible_dir(&path.to_string_lossy()))
                .map_err(|e| format!("无法读取所选目录：{e}"))
        })
        .transpose()
}

#[tauri::command]
async fn scan_directory(
    app: AppHandle,
    directory: String,
    on_event: Channel<ScanEvent>,
) -> Result<(), String> {
    let scan_id = app
        .state::<Controller>()
        .scan_id
        .fetch_add(1, Ordering::AcqRel)
        + 1;
    async_runtime::spawn_blocking(move || {
        let controller = app.state::<Controller>();
        scanner::scan(directory, scan_id, &controller.scan_id, |event| {
            controller.send(Command::Scan(event, on_event.clone()))
        })
    })
    .await
    .map_err(|e| format!("扫描目录失败：{e}"))?
}

#[tauri::command]
async fn get_track_artwork(
    controller: State<'_, Controller>,
    track_id: String,
) -> Result<Option<String>, String> {
    let (tx, mut rx) = async_runtime::channel(1);
    controller.send(Command::HasTrack(track_id.clone(), tx))?;
    if rx.recv().await != Some(true) {
        return Ok(None);
    }
    async_runtime::spawn_blocking(move || scanner::artwork(Path::new(&track_id)))
        .await
        .map_err(|e| format!("读取封面失败：{e}"))
}

#[tauri::command]
async fn get_track_lyrics(
    controller: State<'_, Controller>,
    track_id: String,
) -> Result<Option<TrackLyrics>, String> {
    let (tx, mut rx) = async_runtime::channel(1);
    controller.send(Command::HasTrack(track_id.clone(), tx))?;
    if rx.recv().await != Some(true) {
        return Ok(None);
    }
    async_runtime::spawn_blocking(move || lyrics::lyrics(Path::new(&track_id)))
        .await
        .map_err(|e| format!("读取歌词失败：{e}"))
}

#[tauri::command]
fn play_track(controller: State<Controller>, track_id: String) -> Result<(), String> {
    controller.send(Command::Play(track_id))
}

#[tauri::command]
fn toggle_play(controller: State<Controller>) -> Result<(), String> {
    controller.send(Command::Toggle)
}

#[tauri::command]
fn next_track(controller: State<Controller>) -> Result<(), String> {
    controller.send(Command::Next)
}

#[tauri::command]
fn prev_track(controller: State<Controller>) -> Result<(), String> {
    controller.send(Command::Prev)
}

#[tauri::command]
async fn seek_track(
    controller: State<'_, Controller>,
    position_ms: u64,
    playback_id: Option<u64>,
) -> Result<PlaybackSnapshot, String> {
    let (tx, mut rx) = async_runtime::channel(1);
    controller.send(Command::Seek(position_ms, playback_id, tx))?;
    rx.recv().await.ok_or_else(|| "无法读取跳转结果。".into())
}

#[tauri::command]
fn set_play_mode(controller: State<Controller>, mode: PlayMode) -> Result<(), String> {
    controller.send(Command::Mode(mode))
}

#[tauri::command]
fn set_theme(controller: State<Controller>, theme: config::Theme) -> Result<(), String> {
    controller.send(Command::Theme(theme))
}

#[tauri::command]
fn set_volume(controller: State<Controller>, volume: f32) -> Result<(), String> {
    controller.send(Command::Volume(volume))
}

#[tauri::command]
fn set_muted(controller: State<Controller>, muted: bool) -> Result<(), String> {
    controller.send(Command::Muted(muted))
}

pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .setup(|app| {
            let storage = config::Storage::for_app(app.path().app_config_dir()?);
            app.manage(Controller::spawn(app.handle().clone(), storage));
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            get_initial_state,
            pick_directory,
            scan_directory,
            get_track_artwork,
            get_track_lyrics,
            play_track,
            toggle_play,
            next_track,
            prev_track,
            seek_track,
            set_play_mode,
            set_theme,
            set_volume,
            set_muted
        ])
        .run(tauri::generate_context!())
        .expect("could not start MusicPlayer");
}
