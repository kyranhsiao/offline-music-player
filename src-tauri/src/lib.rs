mod audio;
mod config;
mod decoder;
mod diagnostics;
mod errors;
mod lyrics;
#[cfg(test)]
mod media_tests;
mod models;
mod queue;
mod scanner;
mod scheduler;

use audio::{Command, Controller};
use models::{InitialState, PlayMode, PlaybackSnapshot, ScanEvent, TrackExtras, TrackLyrics};

use tauri::{AppHandle, Manager, State, async_runtime, ipc::Channel};
use tauri_plugin_dialog::DialogExt;

#[tauri::command]
async fn get_initial_state(controller: State<'_, Controller>) -> Result<InitialState, String> {
    let (tx, mut rx) = async_runtime::channel(1);
    controller.send(Command::Initial(tx))?;
    rx.recv().await.ok_or_else(|| "无法读取播放状态。".into())
}

#[tauri::command]
async fn pick_directory(
    app: AppHandle,
    controller: State<'_, Controller>,
) -> Result<Option<String>, String> {
    let (tx, mut rx) = async_runtime::channel(1);
    app.dialog().file().pick_folder(move |selected| {
        let _ = tx.try_send(selected);
    });
    rx.recv()
        .await
        .flatten()
        .map(|p| {
            p.into_path()
                .map(|path| {
                    controller
                        .scheduler
                        .clear_volume_fault(&scheduler::volume_key(&path));
                    path.to_string_lossy().into_owned()
                })
                .map_err(|e| format!("无法读取所选目录：{e}"))
        })
        .transpose()
}

#[tauri::command]
fn scan_directory(
    controller: State<Controller>,
    directory: String,
    on_event: Channel<ScanEvent>,
) -> Result<(), String> {
    controller.send(Command::StartScan(directory, on_event))
}

#[tauri::command]
async fn get_track_extras(
    controller: State<'_, Controller>,
    track_id: String,
) -> Result<TrackExtras, String> {
    let (tx, mut rx) = async_runtime::channel(1);
    controller.send(Command::Extras(track_id, tx))?;
    rx.recv().await.ok_or("曲目信息暂不可用。")?
}

#[tauri::command]
async fn get_track_artwork(
    controller: State<'_, Controller>,
    track_id: String,
) -> Result<Option<String>, String> {
    Ok(get_track_extras(controller, track_id).await?.artwork)
}

#[tauri::command]
async fn get_track_lyrics(
    controller: State<'_, Controller>,
    track_id: String,
) -> Result<Option<TrackLyrics>, String> {
    Ok(get_track_extras(controller, track_id).await?.lyrics)
}

#[tauri::command]
async fn export_diagnostics(
    app: AppHandle,
    controller: State<'_, Controller>,
) -> Result<Option<String>, String> {
    let (tx, mut rx) = async_runtime::channel(1);
    controller.send(Command::Diagnostics(tx))?;
    let report = rx.recv().await.ok_or("无法读取诊断信息。")?;
    let (tx, mut rx) = async_runtime::channel(1);
    app.dialog()
        .file()
        .set_file_name("musicplayer-diagnostics.json")
        .add_filter("JSON", &["json"])
        .save_file(move |file| {
            let _ = tx.try_send(file);
        });
    let Some(file) = rx.recv().await.flatten() else {
        return Ok(None);
    };
    let path = file.into_path().map_err(|_| "无法访问所选位置。")?;
    async_runtime::spawn_blocking(move || {
        let bytes = serde_json::to_vec_pretty(&report).map_err(|_| "无法生成诊断信息。")?;
        config::atomic_write(&path, &bytes).map_err(|_| "导出失败，请检查保存位置。")?;
        Ok(Some(config::clean_windows_path(&path.to_string_lossy())))
    })
    .await
    .map_err(|_| "无法导出诊断信息。")?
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
async fn retry_playback(
    controller: State<'_, Controller>,
    playback_id: Option<u64>,
) -> Result<PlaybackSnapshot, String> {
    let (tx, mut rx) = async_runtime::channel(1);
    controller.send(Command::Retry(playback_id, tx))?;
    rx.recv().await.ok_or_else(|| "无法读取播放状态。".into())
}

#[tauri::command]
async fn cancel_playback(
    controller: State<'_, Controller>,
    playback_id: Option<u64>,
) -> Result<PlaybackSnapshot, String> {
    let (tx, mut rx) = async_runtime::channel(1);
    controller.send(Command::Cancel(playback_id, tx))?;
    rx.recv().await.ok_or_else(|| "无法读取播放状态。".into())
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
            let storage = app.path().app_config_dir()?;
            app.manage(Controller::spawn(app.handle().clone(), storage));
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            get_initial_state,
            pick_directory,
            scan_directory,
            export_diagnostics,
            get_track_extras,
            get_track_artwork,
            get_track_lyrics,
            play_track,
            toggle_play,
            next_track,
            prev_track,
            seek_track,
            retry_playback,
            cancel_playback,
            set_play_mode,
            set_theme,
            set_volume,
            set_muted
        ])
        .run(tauri::generate_context!())
        .expect("could not start MusicPlayer");
}
