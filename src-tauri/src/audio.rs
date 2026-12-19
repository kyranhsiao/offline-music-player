use crate::{
    config,
    decoder::{OpenError, SymphoniaSource},
    models::*,
    queue::Queue,
};
use rodio::{DeviceSinkBuilder, MixerDeviceSink, Player};
use std::{
    collections::HashMap,
    path::Path,
    sync::{
        Arc,
        atomic::{AtomicBool, AtomicU64, Ordering},
        mpsc::{self, RecvTimeoutError},
    },
    thread,
    time::{Duration, Instant},
};
use tauri::{AppHandle, Emitter, Manager, async_runtime::Sender, ipc::Channel};

pub enum Command {
    Initial(Sender<InitialState>),
    HasTrack(String, Sender<bool>),
    Scan(ScanEvent, Channel<ScanEvent>),
    Play(String),
    Toggle,
    Next,
    Prev,
    Seek(u64, Option<u64>, Sender<PlaybackSnapshot>),
    Ended(u64),
    Mode(PlayMode),
    Theme(config::Theme),
    Volume(f32),
    Muted(bool),
}

pub struct Controller {
    tx: mpsc::Sender<Command>,
    pub scan_id: Arc<AtomicU64>,
}

impl Controller {
    pub fn spawn(app: AppHandle, storage: config::Storage) -> Self {
        let (tx, rx) = mpsc::channel();
        let scan_id = Arc::new(AtomicU64::new(0));
        let latest = scan_id.clone();
        thread::spawn(move || {
            let mut engine = Engine {
                app,
                config: storage.load_config(),
                storage,
                latest,
                directory: None,
                tracks: Vec::new(),
                indices: HashMap::new(),
                queue: Queue::default(),
                sink: None,
                active: None,
                playback_id: 0,
                seq: 0,
                volume: 0.8,
                muted: false,
            };
            engine.run(rx);
        });
        Self { tx, scan_id }
    }

    pub fn send(&self, command: Command) -> Result<(), String> {
        self.tx
            .send(command)
            .map_err(|_| "播放服务已停止，请重新启动应用。".into())
    }
}

struct Active {
    player: Player,
    offset: u64,
    duration: Option<u64>,
    failed: Arc<AtomicBool>,
}

struct Engine {
    app: AppHandle,
    config: config::Config,
    storage: config::Storage,
    latest: Arc<AtomicU64>,
    directory: Option<String>,
    tracks: Vec<Track>,
    indices: HashMap<String, usize>,
    queue: Queue,
    sink: Option<MixerDeviceSink>,
    active: Option<Active>,
    playback_id: u64,
    seq: u64,
    volume: f32,
    muted: bool,
}

impl Engine {
    // This thread exclusively owns the library, queue and player transitions.
    fn run(&mut self, rx: mpsc::Receiver<Command>) {
        const TICK: Duration = Duration::from_millis(180);
        let mut last = Instant::now();
        loop {
            if !self.playing() {
                let Ok(cmd) = rx.recv() else {
                    break;
                };
                self.handle(cmd);
                last = Instant::now();
                continue;
            }
            match rx.recv_timeout(TICK.saturating_sub(last.elapsed())) {
                Ok(cmd) => self.handle(cmd),
                Err(RecvTimeoutError::Disconnected) => break,
                Err(RecvTimeoutError::Timeout) => {}
            }
            if last.elapsed() >= TICK && self.playing() {
                last = Instant::now();
                if self.active.as_ref().is_some_and(|a| a.player.empty()) {
                    self.handle(Command::Ended(self.playback_id));
                } else {
                    self.seq += 1;
                    let _ = self.app.emit("playback:position", self.position());
                }
            }
        }
    }

    fn playing(&self) -> bool {
        self.active.as_ref().is_some_and(|a| !a.player.is_paused())
    }

    fn position(&self) -> PlaybackPosition {
        let mut position_ms = 0;
        let mut duration_ms = None;
        if let Some(active) = &self.active {
            duration_ms = active.duration;
            position_ms = (active.offset + active.player.get_pos().as_millis() as u64)
                .min(duration_ms.unwrap_or(u64::MAX));
        }
        PlaybackPosition {
            playback_id: self.playback_id,
            seq: self.seq,
            position_ms,
            duration_ms,
        }
    }

    fn snapshot(&self) -> PlaybackSnapshot {
        PlaybackSnapshot {
            position: self.position(),
            track_id: self.queue.current().map(str::to_owned),
            playing: self.playing(),
            mode: self.queue.mode,
            volume: self.volume,
            muted: self.muted,
            can_prev: self.queue.can_prev(),
            can_next: self.queue.can_next(),
        }
    }

    fn publish(&mut self) {
        self.seq += 1;
        let _ = self.app.emit("playback:state", self.snapshot());
    }

    fn error(&self, track_id: Option<String>, message: String) {
        let _ = self
            .app
            .emit("playback:error", PlayerErrorEvent { track_id, message });
    }

    fn handle(&mut self, cmd: Command) {
        match cmd {
            Command::Initial(reply) => {
                let _ = reply.try_send(InitialState {
                    last_directory: self.storage.resolve_last_directory(&self.config),
                    theme: self.config.theme,
                    directory: self.directory.clone(),
                    tracks: self.tracks.clone(),
                    playback: self.snapshot(),
                });
                return;
            }
            Command::HasTrack(track_id, reply) => {
                let _ = reply.try_send(self.indices.contains_key(&track_id));
                return;
            }
            Command::Scan(event, channel) => {
                if self.apply_scan(&event) {
                    let _ = channel.send(event);
                }
                return;
            }
            Command::Play(id) => {
                if self.queue.select(&id) {
                    self.start(false);
                }
            }
            Command::Toggle => {
                if let Some(active) = &self.active {
                    if active.player.is_paused() {
                        active.player.play();
                    } else {
                        active.player.pause();
                    }
                } else if self.queue.current().is_some() || self.queue.next(false) {
                    self.queue.started();
                    self.start(false);
                }
            }
            Command::Next => {
                if self.queue.next(false) {
                    self.start(false);
                }
            }
            Command::Prev => {
                if self.queue.prev() {
                    self.start(false);
                }
            }
            Command::Ended(id) => {
                if id != self.playback_id || !self.playing() {
                    return;
                }
                if self
                    .active
                    .as_ref()
                    .is_some_and(|a| a.failed.load(Ordering::Acquire))
                {
                    if self.bad_track("音频解码中断") {
                        self.start(false);
                    }
                } else {
                    self.ended(false);
                }
            }
            Command::Seek(ms, expected, reply) => {
                if expected.is_none_or(|id| id == self.playback_id) {
                    self.seek(ms);
                }
                self.publish();
                let _ = reply.try_send(self.snapshot());
                return;
            }
            Command::Mode(mode) => self.queue.set_mode(mode),
            Command::Theme(theme) => {
                self.config.theme = theme;
                if let Err(e) = self.storage.save_config(&self.config) {
                    self.error(None, format!("无法保存外观设置：{e}"));
                }
                return;
            }
            Command::Volume(v) => {
                self.volume = v.clamp(0., 1.);
                self.adjust_volume();
            }
            Command::Muted(m) => {
                self.muted = m;
                self.adjust_volume();
            }
        }
        self.publish();
    }

    fn apply_scan(&mut self, event: &ScanEvent) -> bool {
        let id = match event {
            ScanEvent::Started { scan_id, .. }
            | ScanEvent::MetadataBatch { scan_id, .. }
            | ScanEvent::Finished { scan_id } => *scan_id,
        };
        if id != self.latest.load(Ordering::Acquire) {
            return false;
        }
        match event {
            ScanEvent::Started {
                directory, tracks, ..
            } => {
                let same = self.directory.as_ref() == Some(directory);
                let ids = tracks.iter().map(|t| t.id.clone()).collect();
                if !self.queue.replace(ids, same) {
                    self.stop();
                }
                self.indices = tracks
                    .iter()
                    .enumerate()
                    .map(|(i, t)| (t.id.clone(), i))
                    .collect();
                self.tracks = tracks.clone();
                self.directory = Some(directory.clone());
                self.storage.set_last_directory(&mut self.config, directory);
                if let Err(e) = self.storage.save_config(&self.config) {
                    self.error(None, format!("无法保存上次目录：{e}"));
                }
                self.publish();
            }
            ScanEvent::MetadataBatch { patches, .. } => {
                for patch in patches {
                    if let Some(&i) = self.indices.get(&patch.id) {
                        let track = &mut self.tracks[i];
                        track.title.clone_from(&patch.title);
                        track.artist.clone_from(&patch.artist);
                        track.album.clone_from(&patch.album);
                        track.duration_ms = patch.duration_ms;
                        track.meta_loaded = true;
                        if let Some(ms) = patch.duration_ms
                            && self.queue.current() == Some(patch.id.as_str())
                            && let Some(active) = &mut self.active
                            && active.duration.is_none()
                        {
                            active.duration = Some(ms);
                            self.publish();
                        }
                    }
                }
            }
            ScanEvent::Finished { .. } => {}
        }
        true
    }

    fn adjust_volume(&self) {
        if let Some(active) = &self.active {
            active
                .player
                .set_volume(if self.muted { 0. } else { self.volume });
        }
    }

    fn stop(&mut self) {
        self.active = None;
        self.playback_id += 1;
    }

    fn attach(&mut self, source: SymphoniaSource, paused: bool) {
        let player = Player::connect_new(self.sink.as_ref().unwrap().mixer());
        if paused {
            player.pause();
        }
        player.set_volume(if self.muted { 0. } else { self.volume });
        let offset = source.start_ms;
        let duration = source.duration_ms.or_else(|| {
            self.queue
                .current()
                .and_then(|id| self.indices.get(id))
                .and_then(|i| self.tracks[*i].duration_ms)
        });
        let failed = source.failed.clone();
        self.stop();
        // Wake the controller on completion instead of waiting for a progress tick.
        let id = self.playback_id;
        let tx = self.app.state::<Controller>().tx.clone();
        player.append(source);
        player.append(rodio::source::EmptyCallback::new(Box::new(move || {
            let _ = tx.send(Command::Ended(id));
        })));
        self.active = Some(Active {
            player,
            offset,
            duration,
            failed,
        });
    }

    fn start(&mut self, paused: bool) {
        if self.sink.is_none() {
            match DeviceSinkBuilder::open_default_sink() {
                Ok(sink) => self.sink = Some(sink),
                Err(e) => {
                    self.stop();
                    self.error(None, format!("无法打开音频输出设备：{e}"));
                    return;
                }
            }
        }
        while let Some(id) = self.queue.current() {
            match SymphoniaSource::open_at(Path::new(id), 0) {
                Ok(source) => {
                    self.tracks[self.indices[id]].unplayable = false;
                    self.attach(source, paused);
                    self.queue.started();
                    return;
                }
                Err(OpenError::Invalid(e)) => {
                    if !self.bad_track(&e.to_string()) {
                        break;
                    }
                }
                Err(OpenError::AtEnd) => {
                    if !self.bad_track("没有可播放的音频") {
                        break;
                    }
                }
            }
        }
    }

    fn bad_track(&mut self, reason: &str) -> bool {
        let id = self.queue.current().unwrap().to_owned();
        let track = &mut self.tracks[self.indices[&id]];
        track.unplayable = true;
        let name = track.file_name.clone();
        // A broken stream may yield its first packet and fail later, after startup.
        let mut more = self.queue.skip_failed();
        while more
            && self
                .queue
                .current()
                .is_some_and(|id| self.tracks[self.indices[id]].unplayable)
        {
            more = self.queue.skip_failed();
        }
        if !more {
            self.stop();
        }
        let status = if more { "已跳过" } else { "已停止播放" };
        self.error(Some(id), format!("{status} · {name} · {reason}"));
        more
    }

    fn ended(&mut self, paused: bool) {
        if self.queue.next(true) {
            self.start(paused);
        } else {
            self.stop();
        }
    }

    fn seek(&mut self, ms: u64) {
        let (Some(active), Some(id)) = (&self.active, self.queue.current()) else {
            return;
        };
        let paused = active.player.is_paused();
        match SymphoniaSource::open_at(Path::new(id), ms) {
            Ok(source) => self.attach(source, paused),
            Err(OpenError::AtEnd) => self.ended(paused),
            Err(OpenError::Invalid(e)) => {
                self.error(None, format!("无法跳转，保留原播放位置：{e}"))
            }
        }
    }
}
