use crate::{
    config::{self, AsyncConfigStore, ConfigEvent},
    decoder::{IoGate, Metrics, OpenError, PlaybackSource, SymphoniaSource, TerminationReason},
    diagnostics::{DiagnosticsBuffer, DiagnosticsExport, Event, Summary},
    errors::{ClassifiedError, ErrorStep},
    models::{PlaybackErrorKind as Kind, PlaybackPhase as Phase, *},
    queue::Queue,
    scanner,
    scheduler::{IoScheduler, Work, volume_key},
};
use rodio::{
    DeviceSinkBuilder, Player, Source,
    cpal::{
        self,
        traits::{DeviceTrait, HostTrait},
    },
};
use std::{
    collections::HashMap,
    path::Path,
    sync::{
        Arc, Mutex, Weak,
        atomic::{AtomicBool, AtomicU64, Ordering::Acquire},
        mpsc::{self, RecvTimeoutError},
    },
    thread,
    time::{Duration, Instant},
};
use tauri::{AppHandle, Emitter, async_runtime::Sender, ipc::Channel};

type Reply = Sender<PlaybackSnapshot>;
pub enum Command {
    Initial(Sender<InitialState>),
    Extras(String, ExtrasReply),
    StartScan(String, Channel<ScanEvent>),
    Scan(ScanEvent),
    Config(ConfigEvent),
    VolumeFault(String, ClassifiedError),
    Diagnostics(Sender<DiagnosticsExport>),
    Play(String),
    Toggle,
    Next,
    Prev,
    Seek(u64, Option<u64>, Reply),
    Retry(Option<u64>, Reply),
    Cancel(Option<u64>, Reply),
    Completed(Box<Completion>),
    Ended(u64),
    Mode(PlayMode),
    Theme(config::Theme),
    Volume(f32),
    Muted(bool),
}

pub struct Controller {
    tx: Arc<mpsc::Sender<Command>>,
    pub scheduler: Arc<IoScheduler>,
}

impl Controller {
    pub fn spawn(app: AppHandle, fallback: std::path::PathBuf) -> Self {
        let (tx, rx) = mpsc::channel();

        let tx = Arc::new(tx);
        let sender = Arc::downgrade(&tx);
        let scheduler = make_scheduler(sender.clone());
        let pool = scheduler.clone();
        thread::spawn(move || {
            let mut engine = Engine::new(
                sender.clone(),
                pool,
                Arc::new(SystemClock(Instant::now())),
                Arc::new(FileOpener),
                Arc::new(RodioBackend::new()),
            );
            engine.host = Some(app);
            engine.store = Some(AsyncConfigStore::spawn(
                std::env::current_exe().ok(),
                fallback,
                move |event| {
                    if let Some(tx) = sender.upgrade() {
                        let _ = tx.send(Command::Config(event));
                    }
                },
            ));
            engine.run(rx);
        });
        Self { tx, scheduler }
    }

    pub fn send(&self, command: Command) -> Result<(), String> {
        self.tx
            .send(command)
            .map_err(|_| "播放服务已停止，请重新启动应用。".into())
    }
}

fn make_scheduler(tx: Weak<mpsc::Sender<Command>>) -> Arc<IoScheduler> {
    IoScheduler::new(Default::default(), move |volume, error| {
        if let Some(tx) = tx.upgrade() {
            let _ = tx.send(Command::VolumeFault(volume, error));
        }
    })
}
type ExtrasReply = Sender<Result<TrackExtras, String>>;
type Waiters = Mutex<Option<Vec<ExtrasReply>>>;
struct ActiveScan {
    volume: String,
    id: u64,
    channel: Channel<ScanEvent>,
}

const POLL: u64 = 50;
const TICK: u64 = 180;
struct ResilienceConfig {
    low_buffer_ms: u64,
    rebuffer_resume_ms: u64,
    buffer_exhausted_timeout_ms: u64,
    open_or_seek_timeout_ms: u64,
    output_stall_timeout_ms: u64,
}
impl Default for ResilienceConfig {
    fn default() -> Self {
        Self {
            low_buffer_ms: 500,
            rebuffer_resume_ms: 500,
            buffer_exhausted_timeout_ms: 5000,
            open_or_seek_timeout_ms: 8000,
            output_stall_timeout_ms: 3000,
        }
    }
}
trait Clock: Send + Sync {
    fn now(&self) -> u64;
}
struct SystemClock(Instant);
impl Clock for SystemClock {
    fn now(&self) -> u64 {
        self.0.elapsed().as_millis() as u64
    }
}

trait AudioBackend: Send + Sync {
    fn open(
        &self,
        failed: Arc<AtomicBool>,
        cancel: &AtomicBool,
    ) -> Result<Box<dyn AudioSinkHandle>, OpenError>;
}
trait AudioSinkHandle: Send {
    fn attach(
        &self,
        source: PlaybackSource,
        volume: f32,
        paused: bool,
        ended: Box<dyn Fn() + Send + Sync>,
    ) -> Box<dyn AudioPlayerHandle>;
}
trait AudioPlayerHandle {
    fn pause(&self, paused: bool);
    fn set_volume(&self, v: f32);
    fn empty(&self) -> bool;
}

struct OutputRequest {
    failed: Arc<AtomicBool>,
    reply: mpsc::Sender<RodioSink>,
}
struct RodioBackend(mpsc::SyncSender<OutputRequest>);
struct RodioSink {
    mixer: rodio::mixer::Mixer,
    _lifetime: mpsc::Sender<()>,
}

fn output_error() -> ClassifiedError {
    ClassifiedError::new(Kind::OutputUnavailable, ErrorStep::Output)
}
impl RodioBackend {
    fn new() -> Self {
        // Device creation and OS stream teardown may block. Serialize both off the controller.
        let (tx, rx) = mpsc::sync_channel::<OutputRequest>(1);
        thread::spawn(move || {
            while let Ok(request) = rx.recv() {
                let open = |builder: DeviceSinkBuilder| {
                    let failed = request.failed.clone();
                    builder
                        .with_error_callback(move |_| {
                            failed.store(true, std::sync::atomic::Ordering::Release)
                        })
                        .open_sink_or_fallback()
                        .ok()
                };
                let sink = DeviceSinkBuilder::from_default_device()
                    .ok()
                    .and_then(open)
                    .or_else(|| {
                        cpal::default_host()
                            .output_devices()
                            .ok()?
                            .filter(|device| {
                                device
                                    .description()
                                    .is_ok_and(|d| d.driver() != Some("null"))
                            })
                            .find_map(|device| {
                                DeviceSinkBuilder::from_device(device).ok().and_then(open)
                            })
                    });
                if let Some(mut sink) = sink {
                    sink.log_on_drop(false);
                    let (lifetime, closed) = mpsc::channel();
                    if request
                        .reply
                        .send(RodioSink {
                            mixer: sink.mixer().clone(),
                            _lifetime: lifetime,
                        })
                        .is_ok()
                    {
                        let _ = closed.recv();
                    }
                }
            }
        });
        Self(tx)
    }
}
impl AudioBackend for RodioBackend {
    fn open(
        &self,
        failed: Arc<AtomicBool>,
        cancel: &AtomicBool,
    ) -> Result<Box<dyn AudioSinkHandle>, OpenError> {
        let (reply, rx) = mpsc::channel();
        self.0
            .try_send(OutputRequest { failed, reply })
            .map_err(|_| OpenError::Failed(output_error()))?;
        loop {
            if cancel.load(Acquire) {
                return Err(OpenError::Cancelled);
            }
            match rx.recv_timeout(Duration::from_millis(POLL)) {
                Ok(sink) => return Ok(Box::new(sink)),
                Err(RecvTimeoutError::Disconnected) => {
                    return Err(OpenError::Failed(output_error()));
                }
                Err(RecvTimeoutError::Timeout) => {}
            }
        }
    }
}
impl AudioSinkHandle for RodioSink {
    fn attach(
        &self,
        source: PlaybackSource,
        volume: f32,
        paused: bool,
        ended: Box<dyn Fn() + Send + Sync>,
    ) -> Box<dyn AudioPlayerHandle> {
        let player = Player::connect_new(&self.mixer);
        if paused {
            player.pause();
        }
        player.set_volume(volume);
        player.append(source);
        player.append(rodio::source::EmptyCallback::new(ended));
        Box::new(player)
    }
}
impl AudioPlayerHandle for Player {
    fn pause(&self, paused: bool) {
        if paused {
            Player::pause(self)
        } else {
            self.play()
        }
    }
    fn set_volume(&self, v: f32) {
        Player::set_volume(self, v)
    }
    fn empty(&self) -> bool {
        Player::empty(self)
    }
}

#[derive(Clone)]
struct Target {
    directory: String,
    track: Track,
    position_ms: u64,
    verify: bool,
}

trait TrackOpener: Send + Sync {
    fn open(
        &self,
        target: &Target,
        cancel: Arc<AtomicBool>,
        gate: IoGate,
    ) -> Result<SymphoniaSource, OpenError>;
}
struct FileOpener;
fn mismatch() -> ClassifiedError {
    let mut e = ClassifiedError::new(Kind::FileMissing, ErrorStep::DirectoryCheck);
    e.message = "无法确认原曲目，请重新选择目录或歌曲。".into();
    e
}
fn identity_matches(old: &Track, new: &Track) -> bool {
    let size = old.file_size.zip(new.file_size);
    let duration = old.duration_ms.zip(new.duration_ms);
    old.relative_path == new.relative_path
        && (size.is_some() || duration.is_some())
        && size.is_none_or(|(a, b)| a == b)
        && duration.is_none_or(|(a, b)| a.abs_diff(b) <= 50)
}
impl TrackOpener for FileOpener {
    fn open(
        &self,
        target: &Target,
        cancel: Arc<AtomicBool>,
        gate: IoGate,
    ) -> Result<SymphoniaSource, OpenError> {
        let track = &target.track;
        let path = Path::new(&track.id);
        let result = (|| {
            if target.verify {
                std::fs::read_dir(&target.directory).map_err(|e| {
                    OpenError::Failed(ClassifiedError::io(e, ErrorStep::DirectoryCheck))
                })?;
                let size = path
                    .metadata()
                    .map_err(|e| OpenError::Failed(ClassifiedError::io(e, ErrorStep::Open)))?
                    .len();
                if path.strip_prefix(&target.directory).ok()
                    != Some(Path::new(&track.relative_path))
                    || track.file_size.is_some_and(|old| old != size)
                {
                    return Err(OpenError::Failed(mismatch()));
                }
            }
            if cancel.load(Acquire) {
                return Err(OpenError::Cancelled);
            }
            let source = SymphoniaSource::open_in_slot(
                path,
                target.position_ms,
                cancel.clone(),
                gate,
                Some(target.directory.clone().into()),
            )?;
            if target.verify {
                let duration = track.duration_ms.zip(source.duration_ms);
                if duration.is_some_and(|(old, new)| old.abs_diff(new) > 50)
                    || (track.file_size.is_none() && duration.is_none())
                {
                    return Err(OpenError::Failed(mismatch()));
                }
            }
            Ok(source)
        })();
        if let Err(OpenError::Failed(e)) = &result
            && matches!(e.kind, Kind::FileMissing | Kind::PermissionDenied)
            && e.step != ErrorStep::DirectoryCheck
            && !cancel.load(Acquire)
            && let Err(e) = std::fs::read_dir(&target.directory)
        {
            return Err(OpenError::Failed(ClassifiedError::io(
                e,
                ErrorStep::DirectoryCheck,
            )));
        }
        result
    }
}

struct Output {
    sink: Box<dyn AudioSinkHandle>,
    failed: Arc<AtomicBool>,
}
struct Opened {
    source: SymphoniaSource,
    output: Option<Output>,
}
type SlotKey = (String, usize);
pub struct Completion {
    request_id: u64,
    playback_id: u64,
    slot_key: SlotKey,
    result: Result<Opened, OpenError>,
}
#[derive(Clone, Copy, PartialEq, Eq)]
enum Operation {
    Open,
    Seek,
    Retry,
}
struct Pending {
    operation: Operation,
    target: Target,
    cancel: Arc<AtomicBool>,
    opening_output: Arc<AtomicBool>,
    started: bool,
    deadline: Option<u64>,
    reply: Option<Reply>,
}
struct Slot {
    gate: Weak<Mutex<()>>,
    worker: Option<u64>,
}
struct Active {
    slot: usize,
    player: Box<dyn AudioPlayerHandle>,
    offset: u64,
    duration: Option<u64>,
    rate: u64,
    metrics: Arc<Metrics>,
}
impl Drop for Active {
    fn drop(&mut self) {
        self.metrics.stop();
    }
}

struct AwaitingMetadata {
    anchor: Target,
    queue: Queue,
    play_requested: bool,
}

struct Engine {
    tx: Weak<mpsc::Sender<Command>>,
    clock: Arc<dyn Clock>,
    opener: Arc<dyn TrackOpener>,
    backend: Arc<dyn AudioBackend>,
    limits: ResilienceConfig,
    host: Option<AppHandle>,
    scheduler: Arc<IoScheduler>,
    priority: Option<String>,
    scan: Option<ActiveScan>,
    extras: HashMap<String, Weak<Waiters>>,
    last_extras: Option<String>,
    store: Option<AsyncConfigStore>,
    config_volume: Option<String>,
    theme_changed: bool,
    pending_initial: Vec<Sender<InitialState>>,
    initial_deadline: Option<u64>,
    initial_timed_out: bool,
    diagnostics: DiagnosticsBuffer,
    last_valid: Option<(u64, u64)>,
    config: config::Config,
    last_directory: Option<String>,
    latest: Arc<AtomicU64>,
    directory: Option<String>,
    tracks: Vec<Track>,
    indices: HashMap<String, usize>,
    queue: Queue,
    output: Option<Output>,
    active: Option<Active>,
    slots: HashMap<SlotKey, Slot>,
    pending: Option<Pending>,
    // Queue history and playback intent stay live while this anchor is retained.
    anchor: Option<Target>,
    awaiting: Option<AwaitingMetadata>,
    retryable: bool,
    phase: Phase,
    play_requested: bool,
    playback_id: u64,
    request_id: u64,
    seq: u64,
    volume: f32,
    muted: bool,
    low_buffer: bool,
    last_position: u64,
    next_tick: u64,
    last_data: u64,
    last_callback: u64,
    exhausted: Option<u64>,
    stalled: Option<u64>,
    #[cfg(test)]
    errors: Vec<PlayerErrorEvent>,
}

impl Engine {
    fn new(
        tx: Weak<mpsc::Sender<Command>>,
        scheduler: Arc<IoScheduler>,
        clock: Arc<dyn Clock>,
        opener: Arc<dyn TrackOpener>,
        backend: Arc<dyn AudioBackend>,
    ) -> Self {
        Self {
            tx,
            clock,
            opener,
            backend,
            limits: ResilienceConfig::default(),
            host: None,
            scheduler,
            priority: None,
            scan: None,
            extras: HashMap::new(),
            last_extras: None,
            store: None,
            config_volume: None,
            theme_changed: false,
            pending_initial: vec![],
            initial_deadline: None,
            initial_timed_out: false,
            diagnostics: Default::default(),
            last_valid: None,
            config: Default::default(),
            last_directory: None,
            latest: Arc::default(),
            directory: None,
            tracks: vec![],
            indices: HashMap::new(),
            queue: Queue::default(),
            output: None,
            active: None,
            slots: HashMap::new(),
            pending: None,
            anchor: None,
            awaiting: None,
            retryable: false,
            phase: Phase::Idle,
            play_requested: false,
            playback_id: 0,
            request_id: 0,
            seq: 0,
            volume: 0.8,
            muted: false,
            low_buffer: false,
            last_position: 0,
            next_tick: 0,
            last_data: 0,
            last_callback: 0,
            exhausted: None,
            stalled: None,
            #[cfg(test)]
            errors: vec![],
        }
    }

    // This thread exclusively owns the library, queue and player transitions.
    fn run(&mut self, rx: mpsc::Receiver<Command>) {
        loop {
            let now = self.clock.now();
            let result = if self.active.is_some()
                || self.pending.is_some()
                || self.initial_deadline.is_some()
            {
                let mut deadline = now + POLL;
                if self.phase == Phase::Playing {
                    deadline = deadline.min(self.next_tick);
                }
                for d in [
                    self.initial_deadline,
                    self.pending.as_ref().and_then(|p| p.deadline),
                    self.exhausted,
                    self.stalled,
                ]
                .into_iter()
                .flatten()
                {
                    deadline = deadline.min(d);
                }
                rx.recv_timeout(Duration::from_millis(deadline.saturating_sub(now)))
            } else {
                rx.recv().map_err(|_| RecvTimeoutError::Disconnected)
            };
            match result {
                Ok(cmd) => self.handle(cmd),
                Err(RecvTimeoutError::Disconnected) => break,
                Err(RecvTimeoutError::Timeout) => {}
            }
            self.poll();
        }
    }

    fn position(&self) -> PlaybackPosition {
        let (ms, duration_ms) = if let Some(a) = &self.active {
            let frames = a.metrics.consumed_valid_frames.load(Acquire);
            (
                a.offset
                    .saturating_add(frames.saturating_mul(1000) / a.rate),
                a.duration,
            )
        } else if let Some(anchor) = &self.anchor {
            (anchor.position_ms, anchor.track.duration_ms)
        } else {
            (0, self.current().and_then(|t| t.duration_ms))
        };
        PlaybackPosition {
            playback_id: self.playback_id,
            seq: self.seq,
            position_ms: ms.min(duration_ms.unwrap_or(u64::MAX)),
            duration_ms,
        }
    }
    fn current(&self) -> Option<&Track> {
        self.queue
            .current()
            .and_then(|id| self.indices.get(id))
            .map(|i| &self.tracks[*i])
    }
    fn snapshot(&self) -> PlaybackSnapshot {
        PlaybackSnapshot {
            position: self.position(),
            track_id: self.queue.current().map(str::to_owned),
            phase: self.phase,
            playing: self.phase == Phase::Playing,
            play_requested: self.play_requested,
            can_retry: self.retryable && self.anchor.is_some() && self.pending.is_none(),
            mode: self.queue.mode,
            volume: self.volume,
            muted: self.muted,
            can_prev: self.queue.can_prev(),
            can_next: self.queue.can_next(),
        }
    }
    fn publish(&mut self) {
        self.seq += 1;
        let state = self.snapshot();
        self.last_position = state.position.position_ms;
        if let Some(app) = &self.host {
            let _ = app.emit("playback:state", state);
        }
    }
    fn error(&mut self, track_id: Option<String>, error: ClassifiedError) {
        self.record(Event::Error, Some(&error));
        let event = PlayerErrorEvent {
            track_id,
            message: error.message,
            kind: error.kind,
            playback_id: self.playback_id,
            retryable: error.retryable,
            os_code: error.os_code,
        };
        if let Some(app) = &self.host {
            let _ = app.emit("playback:error", &event);
        }
        #[cfg(test)]
        self.errors.push(event);
    }
    fn reply(&self, reply: Option<Reply>) {
        if let Some(tx) = reply {
            let _ = tx.try_send(self.snapshot());
        }
    }
    fn handle(&mut self, cmd: Command) {
        match cmd {
            Command::Initial(reply) => {
                if self.store.is_some() && self.config_volume.is_none() {
                    self.initial_deadline.get_or_insert(self.clock.now() + 200);
                    self.pending_initial.push(reply);
                } else {
                    self.initial(reply);
                }
                return;
            }
            Command::Config(event) => {
                self.config_event(event);
                return;
            }
            Command::Diagnostics(reply) => {
                let _ = reply.try_send(self.diagnostics.export(self.clock.now(), self.summary()));
                return;
            }
            Command::Extras(id, reply) => {
                self.load_extras(id, reply);
                return;
            }
            Command::StartScan(directory, channel) => {
                self.start_scan(directory, channel);
                return;
            }
            Command::Scan(event) => {
                self.scan_event(event);
                return;
            }
            Command::VolumeFault(volume, error) => {
                if self.scheduler.faulted(&volume) {
                    self.volume_fault(&volume, &error);
                    if self
                        .directory
                        .as_deref()
                        .is_some_and(|dir| volume_key(Path::new(dir)) == volume)
                        && (self.active.is_some() || self.pending.is_some())
                    {
                        self.fault(error);
                    }
                }
                return;
            }
            Command::Play(id) => {
                if self.queue.select(&id) {
                    self.start(true);
                }
            }
            Command::Next => {
                if self.queue.next(false) {
                    self.start(true);
                }
            }
            Command::Prev => {
                if self.queue.prev() {
                    self.start(true);
                }
            }
            Command::Toggle => self.toggle(),
            Command::Ended(id) => {
                self.handle_stream_ended(id);
                return;
            }
            Command::Completed(done) => {
                self.complete(*done);
                return;
            }
            Command::Seek(ms, expected, reply) => {
                if expected.is_none_or(|id| id == self.playback_id) && self.active.is_some() {
                    self.begin(Operation::Seek, ms, Some(reply));
                } else {
                    self.reply(Some(reply));
                    return;
                }
            }
            Command::Retry(expected, reply) => {
                if expected.is_none_or(|id| id == self.playback_id)
                    && self.pending.is_none()
                    && self.retryable
                    && let Some(anchor) = &self.anchor
                {
                    self.begin(Operation::Retry, anchor.position_ms, None);
                    self.publish();
                }
                self.reply(Some(reply));
                return;
            }
            Command::Cancel(expected, reply) => {
                if expected.is_none_or(|id| id == self.playback_id) {
                    self.awaiting = None;
                }
                if expected.is_none_or(|id| id == self.playback_id)
                    && (self.pending.is_some()
                        || self.phase == Phase::Buffering
                        || self.anchor.is_some()
                        || self
                            .active
                            .as_ref()
                            .is_some_and(|a| a.metrics.underrunning.load(Acquire)))
                {
                    self.record(Event::Cancel, None);
                    let seek = self
                        .pending
                        .as_ref()
                        .is_some_and(|p| p.operation == Operation::Seek);
                    let old = self.invalidate();
                    if seek {
                        self.restore_active();
                    } else {
                        self.save_anchor();
                        self.retryable = true;
                        self.active = None;
                        self.play_requested = false;
                        self.set_phase(Phase::Idle);
                    }
                    self.publish();
                    self.reply(old);
                }
                self.reply(Some(reply));
                return;
            }
            Command::Mode(mode) => self.queue.set_mode(mode),
            Command::Theme(theme) => {
                self.theme_changed = true;
                self.config.theme = theme;
                self.persist();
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

    fn count_slots(&self) {
        self.scheduler.set_playback_count(
            self.slots
                .values()
                .filter(|slot| slot.worker.is_some() || slot.gate.strong_count() > 0)
                .count(),
        );
    }
    fn summary(&self) -> Summary {
        self.count_slots();
        Summary {
            phase: self.phase,
            playback_id: self.playback_id,
            buffered_ms: self
                .active
                .as_ref()
                .map(|a| a.metrics.buffered_frames.load(Acquire) * 1000 / a.rate),
            inflight_tasks: self.scheduler.inflight_count(),
        }
    }
    fn record(&mut self, event: Event, error: Option<&ClassifiedError>) {
        let now = self.clock.now();
        let since = self.last_valid.map(|(_, t)| now.saturating_sub(t));
        self.diagnostics.record(
            now,
            self.summary(),
            event,
            since,
            error.map(|e| e.kind),
            error.and_then(|e| e.os_code),
        );
    }
    fn update_priority(&mut self) {
        let low = matches!(
            self.phase,
            Phase::Opening | Phase::Seeking | Phase::Buffering
        ) || (self.phase == Phase::Playing
            && self.active.as_ref().is_some_and(|a| {
                a.metrics.buffered_frames.load(Acquire) * 1000 < a.rate * self.limits.low_buffer_ms
            }));
        self.low_buffer = low;
        let next = self
            .directory
            .as_deref()
            .filter(|_| low)
            .map(|p| volume_key(Path::new(p)));
        if self.priority == next {
            return;
        }
        if let Some(prev) = self.priority.take() {
            self.scheduler.set_playback_low_buffer(&prev, false);
        }
        if let Some(v) = &next {
            self.scheduler.set_playback_low_buffer(v, true);
        }
        self.priority = next;
    }
    fn config_blocked(&self, volume: &str) -> bool {
        self.scheduler.faulted(volume)
            || (self.anchor.is_some()
                && matches!(
                    self.phase,
                    Phase::StorageUnavailable | Phase::OutputUnavailable | Phase::Idle
                )
                && self
                    .directory
                    .as_deref()
                    .is_some_and(|d| volume_key(Path::new(d)) == volume))
    }
    fn recover_volume(&self, volume: &str) {
        self.scheduler.clear_volume_fault(volume);
        if let Some(store) = &self.store {
            store.resume(
                self.config_volume.as_deref() == Some(volume) && !self.config_blocked(volume),
            );
        }
    }
    fn volume_fault(&mut self, volume: &str, error: &ClassifiedError) {
        self.record(Event::VolumeFault, Some(error));
        if self.config_volume.as_deref() == Some(volume)
            && let Some(store) = &self.store
        {
            store.pause();
        }
        if let Some(scan) = &self.scan
            && scan.volume == volume
        {
            self.scan_event(ScanEvent::Failed {
                scan_id: scan.id,
                message: error.message.clone(),
            });
        }
    }
    fn start_scan(&mut self, directory: String, channel: Channel<ScanEvent>) {
        if let Some(old) = &self.scan {
            self.scan_event(ScanEvent::Cancelled { scan_id: old.id });
        }
        let id = self
            .latest
            .fetch_add(1, std::sync::atomic::Ordering::AcqRel)
            + 1;
        let volume = volume_key(Path::new(&directory));
        self.recover_volume(&volume);
        self.scan = Some(ActiveScan {
            id,
            volume,
            channel,
        });
        self.record(Event::ScanStart, None);
        let tx = self.tx.clone();
        scanner::schedule(
            directory,
            id,
            self.latest.clone(),
            &self.scheduler,
            move |event| {
                if let Some(tx) = tx.upgrade() {
                    let _ = tx.send(Command::Scan(event));
                }
            },
        );
    }
    fn scan_event(&mut self, event: ScanEvent) {
        let Some(scan) = &self.scan else {
            return;
        };
        if self.scheduler.faulted(&scan.volume)
            && !matches!(
                event,
                ScanEvent::Failed { .. } | ScanEvent::Cancelled { .. }
            )
        {
            return;
        }
        let event = match event {
            ScanEvent::Cancelled { scan_id } if self.scheduler.faulted(&scan.volume) => {
                ScanEvent::Failed {
                    scan_id,
                    message: "存储设备读取超时或已断开，请检查连接后重试。".into(),
                }
            }
            other => other,
        };
        if !self.apply_scan(&event) {
            return;
        }
        let terminal = match &event {
            ScanEvent::Cancelled { .. } => {
                self.record(Event::ScanCancel, None);
                true
            }
            ScanEvent::Failed { .. } => {
                self.record(Event::ScanFail, None);
                true
            }
            ScanEvent::Finished { .. } => true,
            _ => false,
        };
        if let Some(scan) = &self.scan {
            let _ = scan.channel.send(event);
        }
        if terminal {
            self.scan = None;
            self.latest
                .fetch_add(1, std::sync::atomic::Ordering::AcqRel);
        }
    }
    fn load_extras(&mut self, id: String, reply: ExtrasReply) {
        if !self.indices.contains_key(&id) {
            return;
        }
        let Some(dir) = &self.directory else {
            return;
        };
        let volume = volume_key(Path::new(dir));
        if self.scheduler.faulted(&volume) {
            return;
        }
        if self.last_extras.as_ref() != Some(&id) {
            self.scheduler.supersede(Work::Extras);
            self.last_extras = Some(id.clone());
        }
        self.extras.retain(|_, v| v.strong_count() > 0);
        if let Some(pending) = self.extras.get(&id).and_then(Weak::upgrade)
            && let Some(waiters) = pending.lock().unwrap().as_mut()
        {
            if waiters.len() < 32 {
                waiters.push(reply);
            }
            return;
        }
        let waiters = Arc::new(Mutex::new(Some(vec![reply])));
        self.extras.insert(id.clone(), Arc::downgrade(&waiters));
        let weak = Arc::downgrade(&self.scheduler);
        self.scheduler
            .submit(volume.clone(), Work::Extras, move || {
                let Some(pool) = weak.upgrade() else {
                    return false;
                };
                if pool.faulted(&volume) {
                    return false;
                }
                if pool.low(&volume) {
                    return true;
                }
                let result = scanner::track_extras(Path::new(&id)).map_err(|e| {
                    pool.report(&volume, &e);
                    e.message
                });
                let replies = waiters.lock().unwrap().take().unwrap();
                if !pool.faulted(&volume) {
                    for reply in replies {
                        let _ = reply.try_send(result.clone());
                    }
                }
                false
            });
    }
    fn initial(&self, reply: Sender<InitialState>) {
        let _ = reply.try_send(InitialState {
            last_directory: self.last_directory.clone(),
            theme: self.config.theme,
            directory: self.directory.clone(),
            tracks: self.tracks.clone(),
            playback: self.snapshot(),
        });
    }
    fn finish_initial(&mut self) {
        self.initial_deadline = None;
        for reply in std::mem::take(&mut self.pending_initial) {
            self.initial(reply);
        }
    }
    fn config_event(&mut self, event: ConfigEvent) {
        match event {
            ConfigEvent::Loaded {
                mut config,
                last_directory,
                config_volume,
            } => {
                if self.theme_changed {
                    config.theme = self.config.theme;
                }
                if let Some(dir) = &self.directory {
                    config.last_directory = Some(dir.clone());
                    config.last_directory_relative = None;
                } else {
                    self.last_directory = last_directory;
                }
                self.config = config;
                if self.config_blocked(&config_volume)
                    && let Some(store) = &self.store
                {
                    store.pause();
                }
                self.config_volume = Some(config_volume);
                if self.theme_changed || self.directory.is_some() {
                    self.persist();
                }
                self.finish_initial();
                if self.initial_timed_out
                    && let Some(app) = &self.host
                {
                    let payload = serde_json::json!({
                        "theme":self.config.theme,
                        "last_directory":self.last_directory,
                    });
                    let _ = app.emit("app:config", payload);
                }
            }
            ConfigEvent::SaveFailed(code) => {
                let mut error = ClassifiedError::new(Kind::Internal, ErrorStep::Config);
                error.retryable = false;
                error.os_code = code;
                error.message = "无法保存设置，已保留本次更改。".into();
                self.record(Event::ConfigSaveFailed, Some(&error));
                self.error(None, error);
            }
        }
    }
    fn persist(&self) {
        if self.config_volume.is_some()
            && let Some(store) = &self.store
        {
            store.save(&self.config);
        }
    }
    fn level(&self) -> f32 {
        if self.muted { 0. } else { self.volume }
    }
    fn adjust_volume(&self) {
        if let Some(a) = &self.active {
            a.player.set_volume(self.level());
        }
    }
    fn set_phase(&mut self, phase: Phase) {
        let changed = self.phase != phase;
        self.phase = phase;
        if let (Some(store), Some(volume)) = (&self.store, &self.config_volume) {
            store.set_faulted(self.config_blocked(volume));
        }
        self.update_priority();
        if changed {
            self.record(Event::PhaseChange, None);
        }
        self.stalled = None;
        self.exhausted = None;
        self.next_tick = self.clock.now() + TICK;
        if let Some(a) = &self.active {
            self.last_data = a.metrics.last_data_gen.load(Acquire);
            self.last_callback = a.metrics.callback_ticks.load(Acquire);
            if phase == Phase::Playing && a.metrics.buffered_frames.load(Acquire) > 0 {
                self.stalled = Some(self.clock.now() + self.limits.output_stall_timeout_ms);
            }
        }
    }
    fn restore_active(&mut self) {
        if let Some(a) = &self.active {
            a.player.pause(!self.play_requested);
            let buffering = a.metrics.underrunning.load(Acquire);
            self.set_phase(if !self.play_requested {
                Phase::Paused
            } else if buffering {
                Phase::Buffering
            } else {
                Phase::Playing
            });
        }
    }
    fn toggle(&mut self) {
        if let Some(p) = &mut self.pending {
            self.play_requested = !self.play_requested;
            p.deadline = self
                .play_requested
                .then(|| self.clock.now() + self.limits.open_or_seek_timeout_ms);
            let phase = if !self.play_requested {
                Phase::Paused
            } else if p.operation == Operation::Seek {
                Phase::Seeking
            } else {
                Phase::Opening
            };
            self.set_phase(phase);
        } else if self.active.is_some() {
            self.play_requested = !self.play_requested;
            self.restore_active();
        } else if let Some(anchor) = &self.anchor {
            self.play_requested = true;
            self.begin(Operation::Retry, anchor.position_ms, None);
        } else if self.queue.current().is_some() || self.queue.next(false) {
            self.queue.started();
            self.start(true);
        }
    }
    fn invalidate(&mut self) -> Option<Reply> {
        self.request_id += 1;
        let pending = self.pending.take()?;
        pending
            .cancel
            .store(true, std::sync::atomic::Ordering::Release);
        pending.reply
    }
    fn stop(&mut self) {
        let old = self.invalidate();
        self.active = None;
        self.anchor = None;
        self.awaiting = None;
        self.play_requested = false;
        self.playback_id += 1;
        self.set_phase(Phase::Idle);
        self.reply(old);
    }
    fn start(&mut self, requested: bool) {
        self.stop();
        self.play_requested = requested;
        self.begin(Operation::Open, 0, None);
    }
    fn begin(&mut self, operation: Operation, position_ms: u64, reply: Option<Reply>) {
        let old = self.invalidate();
        self.reply(old);
        if let Some(a) = &self.active {
            a.player.pause(true);
        }
        let target = if let Some(anchor) = &self.anchor {
            anchor.clone()
        } else {
            Target {
                directory: self.directory.clone().unwrap(),
                track: self.current().unwrap().clone(),
                position_ms,
                verify: false,
            }
        };
        self.pending = Some(Pending {
            operation,
            target,
            cancel: Arc::default(),
            opening_output: Arc::default(),
            started: false,
            deadline: Some(self.clock.now() + self.limits.open_or_seek_timeout_ms),
            reply,
        });
        if operation == Operation::Retry
            && let Some(dir) = &self.directory
        {
            self.recover_volume(&volume_key(Path::new(dir)));
        }
        self.record(
            match operation {
                Operation::Open => Event::OpenStart,
                Operation::Retry => Event::Retry,
                Operation::Seek => Event::Seek,
            },
            None,
        );
        self.set_phase(if operation == Operation::Seek {
            Phase::Seeking
        } else {
            Phase::Opening
        });
        self.dispatch();
    }
    fn dispatch(&mut self) {
        let Some(p) = self.pending.as_mut().filter(|p| !p.started) else {
            return;
        };
        self.slots
            .retain(|_, slot| slot.worker.is_some() || slot.gate.strong_count() > 0);
        let volume = volume_key(Path::new(&p.target.directory));
        let limits = self.scheduler.limits();
        // A seek reuses its player's gate. Superseding an open cannot release a blocked OS read.
        let index = if let Some(active) = &self.active {
            Some(active.slot)
        } else {
            (0..limits.max_playback_per_volume)
                .find(|index| !self.slots.contains_key(&(volume.clone(), *index)))
        };
        let slot_key = (volume, index.unwrap_or_default());
        let existing = self.slots.get(&slot_key);
        let full = existing.is_none() && self.slots.len() >= limits.max_global_playback;
        if index.is_none() || existing.is_some_and(|slot| slot.worker.is_some()) || full {
            if p.operation == Operation::Retry || full {
                let mut e = ClassifiedError::new(Kind::StorageUnavailable, ErrorStep::Open);
                e.message = "仍在等待存储设备响应，请稍候或重新选择目录。".into();
                self.fail_pending(e);
            }
            return;
        }
        let gate = existing.and_then(|slot| slot.gate.upgrade());
        let gate = gate.unwrap_or_default();
        let request_id = self.request_id;
        let playback_id = self.playback_id;
        self.slots.insert(
            slot_key.clone(),
            Slot {
                gate: Arc::downgrade(&gate),
                worker: Some(request_id),
            },
        );
        self.scheduler.set_playback_count(self.slots.len());
        p.started = true;
        let target = p.target.clone();
        let opener = self.opener.clone();
        let backend = self.output.is_none().then(|| self.backend.clone());
        let opening_output = p.opening_output.clone();
        let cancel = p.cancel.clone();
        let tx = self.tx.clone();
        let spawned = thread::Builder::new()
            .name("musicplayer-open".into())
            .spawn(move || {
                let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                    let _guard = gate.lock().unwrap_or_else(|e| e.into_inner());
                    if cancel.load(Acquire) {
                        return Err(OpenError::Cancelled);
                    }
                    let source = opener.open(&target, cancel.clone(), gate.clone())?;
                    if cancel.load(Acquire) {
                        return Err(OpenError::Cancelled);
                    }
                    let output = if let Some(backend) = backend {
                        opening_output.store(true, std::sync::atomic::Ordering::Release);
                        let failed = Arc::<AtomicBool>::default();
                        let sink = backend.open(failed.clone(), &cancel)?;
                        Some(Output { sink, failed })
                    } else {
                        None
                    };
                    Ok(Opened { source, output })
                }))
                .unwrap_or_else(|_| {
                    Err(OpenError::Failed(ClassifiedError::new(
                        Kind::Internal,
                        ErrorStep::Open,
                    )))
                });
                drop(gate);
                if let Some(tx) = tx.upgrade() {
                    let _ = tx.send(Command::Completed(Box::new(Completion {
                        request_id,
                        playback_id,
                        slot_key,
                        result,
                    })));
                }
            });
        if spawned.is_err() {
            self.slots.retain(|_, slot| slot.worker != Some(request_id));
            self.fail_pending(ClassifiedError::new(Kind::Internal, ErrorStep::Open));
        }
    }

    fn complete(&mut self, done: Completion) {
        if let Some(slot) = self.slots.get_mut(&done.slot_key)
            && slot.worker == Some(done.request_id)
        {
            slot.worker = None;
        }
        if self.playback_id != done.playback_id
            || self.request_id != done.request_id
            || self.pending.is_none()
        {
            drop(done);
            self.dispatch();
            return;
        }
        if self.expire() {
            return;
        }
        let pending = self.pending.take().unwrap();
        match done.result {
            Ok(opened) => self.attach(opened, done.slot_key.1),
            Err(OpenError::Failed(error)) => self.open_failed(error),
            Err(OpenError::AtEnd) if pending.operation == Operation::Open => {
                self.fault(ClassifiedError::new(Kind::Content, ErrorStep::Decode))
            }
            Err(OpenError::AtEnd) if pending.operation == Operation::Retry => {
                self.fault(mismatch());
            }
            Err(OpenError::AtEnd | OpenError::Cancelled) => {
                if self.active.is_some() {
                    self.restore_active();
                } else {
                    self.play_requested = false;
                    self.set_phase(Phase::Idle);
                }
            }
        }
        self.publish();
        self.reply(pending.reply);
    }
    fn attach(&mut self, Opened { source, output }: Opened, slot: usize) {
        if let Some(output) = output {
            self.output = Some(output);
        }
        self.active = None;
        self.playback_id += 1;
        let id = self.playback_id;
        let tx = self.tx.clone();
        let offset = source.start_ms;
        let duration = source
            .duration_ms
            .or_else(|| self.current().and_then(|t| t.duration_ms));
        let rate = u64::from(source.sample_rate().get());
        let metrics = source.metrics.clone();
        let source =
            source.into_playback_source((rate * self.limits.rebuffer_resume_ms).div_ceil(1000));
        let player = self.output.as_ref().unwrap().sink.attach(
            source,
            self.level(),
            !self.play_requested,
            Box::new(move || {
                if let Some(tx) = tx.upgrade() {
                    let _ = tx.send(Command::Ended(id));
                }
            }),
        );
        self.last_valid = None;
        self.active = Some(Active {
            slot,
            player,
            offset,
            duration,
            rate,
            metrics,
        });
        self.anchor = None;
        self.tracks[self.indices[self.queue.current().unwrap()]].unplayable = false;
        self.queue.started();
        self.set_phase(if self.play_requested {
            Phase::Playing
        } else {
            Phase::Paused
        });
    }
    fn save_anchor(&mut self) {
        if self.anchor.is_some() {
            return;
        }
        if let Some(a) = &self.active {
            a.metrics.stop();
        }
        if let Some(track) = self.current() {
            let pos = self.position();
            let mut track = track.clone();
            track.duration_ms = pos.duration_ms.or(track.duration_ms);
            self.anchor = Some(Target {
                directory: self.directory.clone().unwrap(),
                track,
                position_ms: pos.position_ms,
                verify: true,
            });
        }
    }
    fn open_failed(&mut self, mut error: ClassifiedError) {
        if self.active.is_some() {
            self.restore_active();
            if error.kind == Kind::Content {
                error.message = "无法跳转，已保留原播放位置。".into();
            }
            self.error(None, error);
        } else {
            self.fault(error);
        }
    }
    fn fault(&mut self, mut error: ClassifiedError) {
        if error.kind == Kind::StorageUnavailable
            && let Some(dir) = &self.directory
        {
            let volume = volume_key(Path::new(dir));
            if self.scheduler.mark_volume_faulted(&volume) {
                self.volume_fault(&volume, &error);
            }
        }
        let old = self.invalidate();
        let id = self.queue.current().map(str::to_owned);
        if error.kind == Kind::Content {
            self.active = None;
            self.anchor = None;
            self.tracks[self.indices[id.as_ref().unwrap()]].unplayable = true;
            // A broken stream may yield its first packet and fail later, after startup.
            let mut more = self.queue.skip_failed();
            while more && self.current().is_some_and(|t| t.unplayable) {
                more = self.queue.skip_failed();
            }
            if !more {
                error.message = "无法解码此曲，没有可播曲目，已停止播放。".into();
            }
            self.error(id, error);
            if more {
                self.start(self.play_requested);
            } else {
                self.stop();
            }
        } else {
            self.save_anchor();
            self.retryable = error.retryable;
            self.active = None;
            if error.kind == Kind::OutputUnavailable {
                self.output = None;
                if let Some(a) = &mut self.anchor {
                    a.verify = false;
                }
            }
            if let Some(anchor) = &mut self.anchor
                && error.kind == Kind::StorageUnavailable
            {
                anchor.verify = true;
            }
            if !error.retryable {
                self.play_requested = false;
            }
            self.set_phase(match error.kind {
                Kind::StorageUnavailable => Phase::StorageUnavailable,
                Kind::OutputUnavailable => Phase::OutputUnavailable,
                _ => Phase::Idle,
            });
            self.error(id, error);
        }
        self.publish();
        self.reply(old);
    }
    fn expire(&mut self) -> bool {
        if !self
            .pending
            .as_ref()
            .and_then(|p| p.deadline)
            .is_some_and(|d| self.clock.now() >= d)
        {
            return false;
        }
        let pending = self.pending.as_ref().unwrap();
        let error = if pending.opening_output.load(Acquire) {
            output_error()
        } else {
            ClassifiedError::new(
                Kind::StorageUnavailable,
                if pending.operation == Operation::Seek {
                    ErrorStep::Seek
                } else {
                    ErrorStep::Open
                },
            )
        };
        self.record(Event::OpenTimeout, Some(&error));
        self.fail_pending(error);
        true
    }

    fn fail_pending(&mut self, error: ClassifiedError) {
        let reply = self.invalidate();
        self.open_failed(error);
        self.publish();
        self.reply(reply);
    }
    fn handle_stream_ended(&mut self, id: u64) {
        if self.playback_id != id || self.pending.is_some() || !self.play_requested {
            return;
        }
        let Some(a) = &self.active else {
            return;
        };
        match a.metrics.reason() {
            TerminationReason::Eof => {
                if self.queue.next(true) {
                    self.start(self.play_requested);
                } else {
                    self.stop();
                }
                self.publish();
            }
            TerminationReason::Error(e) => self.fault(e.clone()),
            TerminationReason::Running => {
                self.fault(ClassifiedError::new(Kind::Internal, ErrorStep::Decode))
            }
            TerminationReason::Cancelled => {
                self.stop();
                self.publish();
            }
        }
    }
    fn poll(&mut self) {
        if self.initial_deadline.is_some_and(|d| self.clock.now() >= d) {
            self.initial_timed_out = true;
            self.finish_initial();
        }
        self.count_slots();
        if let Some(a) = &self.active {
            let frames = a.metrics.consumed_valid_frames.load(Acquire);
            if frames > 0 && self.last_valid.is_none_or(|(last, _)| frames != last) {
                self.last_valid = Some((frames, self.clock.now()));
            }
        }
        if self.output.as_ref().is_some_and(|s| s.failed.load(Acquire)) {
            if self.active.is_some() || self.pending.is_some() {
                self.fault(output_error());
                return;
            }
            self.output = None;
        }
        if self.expire() {
            return;
        }
        if self.pending.is_some() {
            self.dispatch();
            return;
        }
        let Some(a) = &self.active else {
            return;
        };
        if let TerminationReason::Error(error) = a.metrics.reason() {
            self.fault(error.clone());
            return;
        }
        if !self.play_requested {
            return;
        }
        if a.player.empty() {
            self.handle_stream_ended(self.playback_id);
            return;
        }
        let now = self.clock.now();
        let buffered = a.metrics.buffered_frames.load(Acquire);
        let low = buffered * 1000 < a.rate * self.limits.low_buffer_ms;
        let generation = a.metrics.last_data_gen.load(Acquire);
        let ticks = a.metrics.callback_ticks.load(Acquire);
        let underrun = a.metrics.underrunning.load(Acquire);
        let available = buffered * 1000 >= a.rate * self.limits.rebuffer_resume_ms
            || a.metrics.producer_eof.load(Acquire);
        if low != self.low_buffer {
            self.low_buffer = low;
            self.update_priority();
        }
        if underrun && !available {
            if self.phase != Phase::Buffering {
                self.set_phase(Phase::Buffering);
                self.publish();
            }
            if self.exhausted.is_none() || self.last_data != generation {
                self.last_data = generation;
                self.exhausted = Some(now + self.limits.buffer_exhausted_timeout_ms);
            }
            if self.exhausted.is_some_and(|d| now >= d) {
                self.record(Event::BufferExhausted, None);
                self.fault(ClassifiedError::new(
                    Kind::StorageUnavailable,
                    ErrorStep::Read,
                ));
            }
            return;
        }
        if self.phase != Phase::Playing {
            self.set_phase(Phase::Playing);
            self.publish();
        }
        if buffered == 0 {
            self.stalled = None;
        } else if self.last_callback != ticks || self.stalled.is_none() {
            self.last_callback = ticks;
            self.stalled = Some(now + self.limits.output_stall_timeout_ms);
        } else if self.stalled.is_some_and(|d| now >= d) {
            self.record(Event::OutputStall, None);
            self.fault(output_error());
            return;
        }
        if now >= self.next_tick {
            self.next_tick = now + TICK;
            if self.position().position_ms != self.last_position {
                self.seq += 1;
                let position = self.position();
                self.last_position = position.position_ms;
                if let Some(app) = &self.host {
                    let _ = app.emit("playback:position", position);
                }
            }
        }
    }

    fn reanchor(&mut self) {
        let mut track = self.current().unwrap().clone();
        let anchor = self.anchor.as_mut().unwrap();
        track.duration_ms = anchor.track.duration_ms.or(track.duration_ms);
        anchor.track = track;
        anchor.directory = self.directory.clone().unwrap();
        anchor.verify = true;
        let ms = anchor.position_ms;
        self.playback_id += 1;
        self.begin(Operation::Retry, ms, None);
    }

    fn apply_scan(&mut self, event: &ScanEvent) -> bool {
        let id = match event {
            ScanEvent::Started { scan_id, .. }
            | ScanEvent::MetadataBatch { scan_id, .. }
            | ScanEvent::Cancelled { scan_id }
            | ScanEvent::Failed { scan_id, .. }
            | ScanEvent::Finished { scan_id } => *scan_id,
        };
        if id != self.latest.load(Acquire) {
            return false;
        }
        match event {
            ScanEvent::Started {
                directory, tracks, ..
            } => {
                let same = self.directory.as_ref() == Some(directory);
                let mut deferred = None;
                let candidate = self.anchor.as_ref().and_then(|a| {
                    tracks
                        .iter()
                        .find(|track| track.relative_path == a.track.relative_path)
                        .map(|track| (&a.track, track))
                });
                let verified = candidate.is_some_and(|(old, new)| identity_matches(old, new));
                // Enumeration can miss file size. Wait for metadata before restoring the queue.
                let needs_duration = candidate.is_some_and(|(old, new)| {
                    old.file_size.zip(new.file_size).is_none()
                        && old.duration_ms.is_some()
                        && new.duration_ms.is_none()
                });
                if verified || needs_duration {
                    let paths: HashMap<_, _> = tracks
                        .iter()
                        .map(|t| (&t.relative_path, t.id.as_str()))
                        .collect();
                    let translated = self
                        .tracks
                        .iter()
                        .filter_map(|t| paths.get(&t.relative_path).map(|&id| (t.id.as_str(), id)))
                        .collect();
                    self.queue.remap(&translated);
                    if needs_duration {
                        let mut queue = std::mem::take(&mut self.queue);
                        self.queue.set_mode(queue.mode);
                        queue.replace(tracks.iter().map(|t| t.id.clone()).collect(), true);
                        deferred = Some(AwaitingMetadata {
                            queue,
                            anchor: self.anchor.take().unwrap(),
                            play_requested: self.play_requested,
                        });
                    }
                }
                let ids = tracks.iter().map(|t| t.id.clone()).collect();
                let preserve = verified || (same && self.anchor.is_none());
                if !self.queue.replace(ids, preserve) {
                    self.stop();
                }
                self.indices = tracks
                    .iter()
                    .enumerate()
                    .map(|(i, t)| (t.id.clone(), i))
                    .collect();
                self.tracks = tracks.clone();
                self.directory = Some(directory.clone());
                self.last_directory = Some(directory.clone());
                self.awaiting = deferred;
                if verified {
                    self.reanchor();
                }
                self.config.last_directory = Some(directory.clone());
                self.config.last_directory_relative = None;
                self.persist();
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
                        if self
                            .awaiting
                            .as_ref()
                            .is_some_and(|a| a.queue.current() == Some(&patch.id))
                        {
                            let recovery = self.awaiting.take().unwrap();
                            if identity_matches(&recovery.anchor.track, track) {
                                let mode = self.queue.mode;
                                self.queue = recovery.queue;
                                self.queue.set_mode(mode);
                                self.play_requested = recovery.play_requested;
                                self.anchor = Some(recovery.anchor);
                                self.reanchor();
                                self.publish();
                            }
                            continue;
                        }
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
            ScanEvent::Finished { .. } | ScanEvent::Cancelled { .. } | ScanEvent::Failed { .. } => {
                self.awaiting = None
            }
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rodio::{ChannelCount, SampleRate};
    use std::{
        io::{self, Read, Seek, SeekFrom},
        sync::atomic::Ordering::Release,
    };
    use symphonia::core::io::MediaSource;
    const WAIT: Duration = Duration::from_secs(3);

    #[derive(Default)]
    struct MockClock(AtomicU64);
    impl Clock for MockClock {
        fn now(&self) -> u64 {
            self.0.load(Acquire)
        }
    }
    struct BlockedReader {
        entered: mpsc::Sender<()>,
        release: Mutex<mpsc::Receiver<()>>,
    }
    impl Read for BlockedReader {
        fn read(&mut self, _: &mut [u8]) -> io::Result<usize> {
            self.entered.send(()).unwrap();
            self.release.lock().unwrap().recv_timeout(WAIT).unwrap();
            Err(io::ErrorKind::TimedOut.into())
        }
    }
    impl Seek for BlockedReader {
        fn seek(&mut self, _: SeekFrom) -> io::Result<u64> {
            Ok(0)
        }
    }
    impl MediaSource for BlockedReader {
        fn is_seekable(&self) -> bool {
            false
        }
        fn byte_len(&self) -> Option<u64> {
            None
        }
    }

    #[derive(Default)]
    struct MockOpener {
        reader: Mutex<Option<BlockedReader>>,
        error: Mutex<Option<Kind>>,
        resume: Mutex<Option<mpsc::Receiver<()>>>,
        calls: AtomicU64,
    }
    impl TrackOpener for MockOpener {
        fn open(
            &self,
            target: &Target,
            cancel: Arc<AtomicBool>,
            _: IoGate,
        ) -> Result<SymphoniaSource, OpenError> {
            self.calls.fetch_add(1, Release);
            let reader = self.reader.lock().unwrap().take();
            if let Some(reader) = reader {
                return SymphoniaSource::open_reader(Box::new(reader), target.position_ms, cancel);
            }
            if let Some(kind) = self.error.lock().unwrap().take() {
                return Err(OpenError::Failed(ClassifiedError::new(
                    kind,
                    ErrorStep::Probe,
                )));
            }
            let resume = self.resume.lock().unwrap().take();
            SymphoniaSource::buffered(
                (
                    SampleRate::new(1000).unwrap(),
                    ChannelCount::new(2).unwrap(),
                ),
                cancel,
                vec![1., -1., 2., -2.],
                0,
                target.position_ms,
                Some(10000),
                move |p| {
                    if let Some(resume) = resume
                        && resume.recv_timeout(WAIT).is_ok()
                    {
                        p.push(&[3., -3.]);
                    }
                    Ok(())
                },
            )
        }
    }

    #[derive(Default, Clone)]
    struct MockAudioBackend {
        fail: Arc<AtomicBool>,
        opens: Arc<AtomicU64>,
        source: Arc<Mutex<Option<PlaybackSource>>>,
        paused: Arc<AtomicBool>,
        empty: Arc<AtomicBool>,
        level: Arc<Mutex<f32>>,
    }
    impl AudioBackend for MockAudioBackend {
        fn open(
            &self,
            _: Arc<AtomicBool>,
            _: &AtomicBool,
        ) -> Result<Box<dyn AudioSinkHandle>, OpenError> {
            self.opens.fetch_add(1, Release);
            if self.fail.load(Acquire) {
                return Err(OpenError::Failed(output_error()));
            }
            Ok(Box::new(self.clone()))
        }
    }
    impl AudioSinkHandle for MockAudioBackend {
        fn attach(
            &self,
            source: PlaybackSource,
            volume: f32,
            paused: bool,
            _: Box<dyn Fn() + Send + Sync>,
        ) -> Box<dyn AudioPlayerHandle> {
            *self.source.lock().unwrap() = Some(source);
            self.pause(paused);
            self.set_volume(volume);
            self.empty.store(false, Release);
            Box::new(self.clone())
        }
    }
    impl AudioPlayerHandle for MockAudioBackend {
        fn pause(&self, paused: bool) {
            self.paused.store(paused, Release);
        }
        fn set_volume(&self, v: f32) {
            *self.level.lock().unwrap() = v;
        }
        fn empty(&self) -> bool {
            self.empty.load(Acquire)
        }
    }
    struct Harness {
        engine: Engine,
        clock: Arc<MockClock>,
        backend: Arc<MockAudioBackend>,
        opener: Arc<MockOpener>,
        _tx: Arc<mpsc::Sender<Command>>,
        rx: mpsc::Receiver<Command>,
    }
    fn scan(directory: &str, size: Option<u64>) -> ScanEvent {
        ScanEvent::Started {
            scan_id: 0,
            directory: directory.into(),
            tracks: ["a", "b", "c"]
                .into_iter()
                .map(|name| Track {
                    id: format!("{directory}/{name}"),
                    file_size: size,
                    file_name: name.into(),
                    relative_path: name.into(),
                    title: name.into(),
                    artist: None,
                    album: None,
                    duration_ms: None,
                    meta_loaded: false,
                    unplayable: false,
                })
                .collect(),
        }
    }
    impl Harness {
        fn new() -> Self {
            let (tx, rx) = mpsc::channel();
            let tx = Arc::new(tx);
            let clock = Arc::new(MockClock::default());
            let backend = Arc::new(MockAudioBackend::default());
            let opener = Arc::new(MockOpener::default());
            let mut engine = Engine::new(
                Arc::downgrade(&tx),
                make_scheduler(Arc::downgrade(&tx)),
                clock.clone(),
                opener.clone(),
                backend.clone(),
            );
            engine.apply_scan(&scan("old", Some(10)));
            Self {
                engine,
                clock,
                backend,
                opener,
                _tx: tx,
                rx,
            }
        }
        fn complete(&mut self) {
            let cmd = self.rx.recv_timeout(WAIT).unwrap();
            self.engine.handle(cmd);
        }
        fn play(&mut self) {
            self.engine.handle(Command::Play("old/a".into()));
            self.complete();
        }
        fn advance(&mut self, ms: u64) {
            self.clock.0.fetch_add(ms, Release);
            self.engine.poll();
        }
        fn block(&self) -> (mpsc::Receiver<()>, mpsc::Sender<()>) {
            let (entered, rx) = mpsc::channel();
            let (tx, release) = mpsc::channel();
            *self.opener.reader.lock().unwrap() = Some(BlockedReader {
                entered,
                release: Mutex::new(release),
            });
            (rx, tx)
        }
        fn consume(&self, n: usize) -> Vec<f32> {
            self.backend
                .source
                .lock()
                .unwrap()
                .as_mut()
                .unwrap()
                .by_ref()
                .take(n)
                .collect()
        }
        fn exhaust(&mut self) -> mpsc::Sender<()> {
            let (tx, rx) = mpsc::channel();
            *self.opener.resume.lock().unwrap() = Some(rx);
            self.play();
            assert_eq!(self.consume(6), [1., -1., 2., -2., 0., 0.]);
            self.engine.poll();
            assert_eq!(self.engine.phase, Phase::Buffering);
            tx
        }
        fn eof(&self) {
            let now = Instant::now();
            while !self
                .engine
                .active
                .as_ref()
                .unwrap()
                .metrics
                .producer_eof
                .load(Acquire)
            {
                assert!(now.elapsed() < WAIT);
                thread::yield_now();
            }
        }
        fn retry(&mut self, id: Option<u64>) -> PlaybackSnapshot {
            let (tx, mut rx) = tauri::async_runtime::channel(1);
            self.engine.handle(Command::Retry(id, tx));
            rx.try_recv().unwrap()
        }
        fn cancel(&mut self) -> PlaybackSnapshot {
            let (tx, mut rx) = tauri::async_runtime::channel(1);
            self.engine.handle(Command::Cancel(None, tx));
            rx.try_recv().unwrap()
        }
    }

    #[test]
    fn exhausted_once_no_skip_frozen_position_and_responsive_cancel() {
        let mut h = Harness::new();
        h.engine.handle(Command::Mode(PlayMode::SingleLoop));
        let _resume = h.exhaust();
        let seq = h.engine.seq;
        assert_eq!(h.consume(2000), vec![0.; 2000]);
        h.advance(4999);
        assert_eq!(h.engine.seq, seq);
        h.advance(1);
        assert_eq!(h.engine.phase, Phase::StorageUnavailable);
        assert_eq!(h.engine.position().position_ms, 2);
        h.advance(15000);
        assert_eq!(h.engine.errors.len(), 1);
        assert_eq!(
            h.engine.errors[0].message,
            "读取无响应，请检查存储设备连接后重试。"
        );
        assert_eq!(h.engine.queue.current(), Some("old/a"));
        assert!(!h.engine.tracks[0].unplayable);
        assert!(!h.cancel().play_requested);
        assert_eq!(h.engine.position().position_ms, 2);
    }

    #[test]
    fn pause_during_buffering_freezes_deadlines_and_short_tail() {
        let mut h = Harness::new();
        let resume = h.exhaust();
        h.engine.handle(Command::Toggle);
        h.advance(20000);
        resume.send(()).unwrap();
        h.eof();
        h.advance(20000);
        assert_eq!(h.engine.phase, Phase::Paused);
        assert!(h.backend.paused.load(Acquire));
        assert_eq!(h.engine.position().position_ms, 2);
        h.engine.handle(Command::Toggle);
        assert_eq!(h.consume(8), [3., -3.]);
        assert_eq!(h.engine.position().position_ms, 3);
        assert!(h.engine.errors.is_empty());
    }

    #[test]
    fn blocked_open_timeout_retries_bounded_and_directory_switch() {
        let mut h = Harness::new();
        let (entered, release) = h.block();
        h.engine.handle(Command::Play("old/a".into()));
        entered.recv_timeout(WAIT).unwrap();
        h.engine.handle(Command::Toggle);
        h.advance(10000);
        assert_eq!(h.engine.phase, Phase::Paused);
        h.engine.handle(Command::Toggle);
        h.advance(8000);
        assert_eq!(h.engine.phase, Phase::StorageUnavailable);
        for _ in 0..100 {
            assert!(h.retry(None).can_retry);
        }
        assert_eq!(h.opener.calls.load(Acquire), 1);
        assert_eq!(
            h.engine.errors.last().unwrap().message,
            "仍在等待存储设备响应，请稍候或重新选择目录。"
        );
        h.engine.apply_scan(&scan("new", Some(11)));
        assert!(h.engine.pending.is_none());
        h.engine.handle(Command::Play("new/b".into()));
        assert_eq!(h.engine.slots.len(), 2);
        h.complete();
        let id = h.engine.playback_id;
        release.send(()).unwrap();
        h.complete();
        assert_eq!(h.engine.playback_id, id);
        assert_eq!(h.engine.queue.current(), Some("new/b"));
        assert!(h.engine.slots[&("old".into(), 0)].worker.is_none());
        assert_eq!(h.engine.phase, Phase::Playing);
    }

    #[test]
    fn rapid_seeks_timeout_cancel_and_late_result_keep_healthy_player() {
        let mut h = Harness::new();
        h.play();
        let id = h.engine.playback_id;
        h.consume(2);
        let (entered, release) = h.block();
        let mut replies = vec![];
        for i in 1..=100 {
            let (tx, rx) = tauri::async_runtime::channel(1);
            h.engine.handle(Command::Seek(i, Some(id), tx));
            replies.push(rx);
            if i == 1 {
                entered.recv_timeout(WAIT).unwrap();
            }
        }
        assert_eq!(h.opener.calls.load(Acquire), 2);
        let mut last = replies.pop().unwrap();
        for mut rx in replies {
            assert_eq!(rx.try_recv().unwrap().position.playback_id, id);
        }
        h.advance(8000);
        assert_eq!(last.try_recv().unwrap().phase, Phase::Playing);
        assert_eq!(h.engine.position().position_ms, 1);
        let (tx, mut rx) = tauri::async_runtime::channel(1);
        h.engine.handle(Command::Seek(120, Some(id), tx));
        assert_eq!(h.cancel().phase, Phase::Playing);
        assert!(rx.try_recv().is_ok());
        h.engine.apply_scan(&scan("new", Some(10)));
        h.engine.handle(Command::Play("new/c".into()));
        h.complete();
        release.send(()).unwrap();
        h.complete();
        assert_eq!(h.engine.queue.current(), Some("new/c"));
        assert!(h.engine.slots[&("old".into(), 0)].worker.is_none());
    }

    #[test]
    fn only_last_pending_seek_commits() {
        let mut h = Harness::new();
        h.play();
        let (entered, release) = h.block();
        let (first, mut old) = tauri::async_runtime::channel(1);
        h.engine.handle(Command::Seek(500, None, first));
        entered.recv_timeout(WAIT).unwrap();
        let (second, mut last) = tauri::async_runtime::channel(1);
        h.engine.handle(Command::Seek(750, None, second));
        assert!(old.try_recv().is_ok());
        release.send(()).unwrap();
        h.complete();
        h.complete();
        assert_eq!(last.try_recv().unwrap().position.position_ms, 750);
        assert!(h.engine.errors.is_empty());
    }

    #[test]
    fn reselect_preserves_paused_shuffle_history_and_rejects_unverified_paths() {
        let mut h = Harness::new();
        h.engine.handle(Command::Mode(PlayMode::Shuffle));
        h.play();
        h.engine.handle(Command::Next);
        h.complete();
        let current = h.engine.current().unwrap().relative_path.clone();
        h.consume(2);
        h.engine.handle(Command::Toggle);
        h.engine.fault(ClassifiedError::new(
            Kind::StorageUnavailable,
            ErrorStep::Read,
        ));
        h.engine.apply_scan(&scan("new", Some(10)));
        h.complete();
        assert_eq!(h.engine.current().unwrap().relative_path, current);
        assert_eq!(h.engine.phase, Phase::Paused);
        assert_eq!(h.engine.position().position_ms, 1);
        h.engine.handle(Command::Prev);
        h.complete();
        assert_eq!(h.engine.queue.current(), Some("new/a"));
        h.engine.fault(ClassifiedError::new(
            Kind::StorageUnavailable,
            ErrorStep::Read,
        ));
        h.engine.apply_scan(&scan("unverified", None));
        assert!(h.engine.queue.current().is_none() && h.engine.pending.is_none());
        let mut old = h.engine.tracks[0].clone();
        old.duration_ms = Some(10000);
        let mut new = old.clone();
        assert!(identity_matches(&old, &new));
        new.duration_ms = Some(11000);
        assert!(!identity_matches(&old, &new));
        new = old.clone();
        new.relative_path = "other".into();
        assert!(!identity_matches(&old, &new));
    }

    #[test]
    fn output_stall_callback_and_reopen_preserve_intent_and_level() {
        let mut h = Harness::new();
        h.play();
        h.engine.handle(Command::Volume(0.4));
        h.engine.handle(Command::Muted(true));
        h.consume(2);
        h.advance(100);
        h.advance(2999);
        assert_eq!(h.engine.phase, Phase::Playing);
        h.advance(1);
        assert_eq!(h.engine.phase, Phase::OutputUnavailable);
        assert_eq!(h.engine.position().position_ms, 1);
        let id = h.engine.playback_id;
        assert!(h.retry(Some(id - 1)).can_retry);
        h.retry(Some(id));
        h.retry(Some(id));
        h.complete();
        assert_eq!(h.backend.opens.load(Acquire), 2);
        assert_eq!(h.engine.position().position_ms, 1);
        assert_eq!(*h.backend.level.lock().unwrap(), 0.);
        h.engine.handle(Command::Muted(false));
        assert_eq!(*h.backend.level.lock().unwrap(), 0.4);
        h.engine.handle(Command::Toggle);
        h.advance(20000);
        assert_eq!(h.engine.phase, Phase::Paused);
        h.engine
            .output
            .as_ref()
            .unwrap()
            .failed
            .store(true, Release);
        h.engine.poll();
        assert_eq!(h.engine.phase, Phase::OutputUnavailable);
        h.retry(None);
        h.complete();
        assert_eq!(h.engine.phase, Phase::Paused);
        assert!(!h.engine.tracks[0].unplayable);
    }

    #[test]
    fn only_content_marks_and_skips() {
        for kind in [
            Kind::Content,
            Kind::FileMissing,
            Kind::PermissionDenied,
            Kind::StorageUnavailable,
            Kind::OutputUnavailable,
            Kind::Internal,
        ] {
            let mut h = Harness::new();
            h.engine.handle(Command::Mode(PlayMode::SingleLoop));
            if kind == Kind::OutputUnavailable {
                h.backend.fail.store(true, Release);
            } else {
                *h.opener.error.lock().unwrap() = Some(kind);
            }
            h.play();
            assert_eq!(h.engine.errors[0].kind, kind);
            assert_eq!(h.engine.tracks[0].unplayable, kind == Kind::Content);
            assert_eq!(h.engine.pending.is_some(), kind == Kind::Content);
            assert_eq!(
                h.engine.queue.current(),
                Some(if kind == Kind::Content {
                    "old/b"
                } else {
                    "old/a"
                })
            );
        }
    }

    #[test]
    fn natural_end_deduplicates_both_paths_in_all_modes() {
        for mode in [
            PlayMode::Sequential,
            PlayMode::ListLoop,
            PlayMode::SingleLoop,
            PlayMode::Shuffle,
        ] {
            let mut h = Harness::new();
            h.engine.handle(Command::Mode(mode));
            let resume = h.exhaust();
            resume.send(()).unwrap();
            h.eof();
            assert_eq!(h.consume(6), [3., -3.]);
            let id = h.engine.playback_id;
            h.backend.empty.store(true, Release);
            h.engine.poll();
            let next = h.engine.queue.current().unwrap().to_owned();
            assert_eq!(next == "old/a", mode == PlayMode::SingleLoop);
            h.engine.handle(Command::Ended(id));
            h.complete();
            h.engine.handle(Command::Ended(id));
            assert_eq!(h.engine.queue.current(), Some(next.as_str()));
            assert_eq!(h.opener.calls.load(Acquire), 2);
            assert!(h.engine.errors.is_empty());
        }
    }

    #[test]
    fn duration_only_recovery_waits_for_matching_metadata() {
        for duration in [None, Some(4000), Some(10000)] {
            let mut h = Harness::new();
            h.play();
            h.consume(2);
            h.engine.fault(ClassifiedError::new(
                Kind::StorageUnavailable,
                ErrorStep::Read,
            ));
            h.engine.apply_scan(&scan("new", None));
            assert!(h.engine.pending.is_none() && h.engine.queue.current().is_none());
            h.engine.apply_scan(&ScanEvent::MetadataBatch {
                scan_id: 0,
                patches: vec![TrackMetaPatch {
                    id: "new/a".into(),
                    title: "title".into(),
                    artist: None,
                    album: None,
                    duration_ms: duration,
                }],
            });
            if duration == Some(10000) {
                h.complete();
                assert_eq!(h.engine.queue.current(), Some("new/a"));
                assert_eq!(h.engine.position().position_ms, 1);
            } else {
                assert!(h.engine.pending.is_none() && h.engine.queue.current().is_none());
                assert_eq!(h.opener.calls.load(Acquire), 1);
            }
        }
    }

    #[test]
    fn missing_file_escalates_only_when_directory_is_unavailable() {
        let temp = tempfile::tempdir().unwrap();
        for accessible in [true, false] {
            let dir = if accessible {
                temp.path().to_owned()
            } else {
                temp.path().join("gone")
            };
            let mut h = Harness::new();
            h.engine.opener = Arc::new(FileOpener);
            h.engine.apply_scan(&scan(dir.to_str().unwrap(), Some(1)));
            h.engine
                .handle(Command::Play(h.engine.tracks[0].id.clone()));
            h.complete();
            assert_eq!(
                h.engine.errors[0].kind,
                if accessible {
                    Kind::FileMissing
                } else {
                    Kind::StorageUnavailable
                }
            );
            assert_eq!(h.engine.snapshot().can_retry, !accessible);
            assert!(!h.engine.tracks[0].unplayable);
        }
    }

    #[test]
    fn failed_seek_retains_position_and_replies_to_caller() {
        let mut h = Harness::new();
        h.play();
        h.consume(2);
        let id = h.engine.playback_id;
        *h.opener.error.lock().unwrap() = Some(Kind::StorageUnavailable);
        let (tx, mut rx) = tauri::async_runtime::channel(1);
        h.engine.handle(Command::Seek(900, Some(id), tx));
        h.complete();
        let state = rx.try_recv().unwrap();
        assert_eq!(
            (
                state.position.playback_id,
                state.position.position_ms,
                state.phase
            ),
            (id, 1, Phase::Playing)
        );
        assert_eq!(h.consume(2), [2., -2.]);
        assert!(!h.engine.tracks[0].unplayable);
    }

    #[test]
    fn probe_failure_and_cancelled_reader_are_distinct() {
        let bad = || Box::new(io::Cursor::new(vec![0u8; 512]));
        assert!(
            matches!(SymphoniaSource::open_reader(bad(),0,Arc::default()),
            Err(OpenError::Failed(e)) if e.kind==Kind::Content && e.step==ErrorStep::Probe)
        );
        assert!(matches!(
            SymphoniaSource::open_reader(bad(), 0, Arc::new(AtomicBool::new(true))),
            Err(OpenError::Cancelled)
        ));
    }

    fn channel() -> (Channel<ScanEvent>, mpsc::Receiver<serde_json::Value>) {
        let (tx, rx) = mpsc::channel();
        (
            Channel::new(move |body| {
                let tauri::ipc::InvokeResponseBody::Json(data) = body else {
                    panic!("expected JSON")
                };
                tx.send(serde_json::from_str(&data).unwrap()).unwrap();
                Ok(())
            }),
            rx,
        )
    }

    #[test]
    fn superseded_scans_terminate_while_io_is_blocked() {
        let mut h = Harness::new();
        let (entered, rx) = mpsc::channel();
        let (release, wait) = mpsc::channel();
        h.engine
            .scheduler
            .submit("old".into(), Work::Extras, move || {
                entered.send(()).unwrap();
                wait.recv_timeout(WAIT).unwrap();
                false
            });
        rx.recv_timeout(WAIT).unwrap();
        let (channel, events) = channel();
        for i in 0..100 {
            h.engine
                .handle(Command::StartScan("old".into(), channel.clone()));
            if i > 0 {
                assert_eq!(events.try_recv().unwrap()["type"], "cancelled");
            }
        }
        assert_eq!(h.engine.scheduler.inflight_count(), 1);
        h.engine.fault(ClassifiedError::new(
            Kind::StorageUnavailable,
            ErrorStep::Read,
        ));
        assert_eq!(events.try_recv().unwrap()["type"], "failed");
        release.send(()).unwrap();
        assert!(h.engine.scan.is_none());
        let root = tempfile::tempdir().unwrap();
        h.engine.handle(Command::StartScan(
            root.path().join("absent").to_string_lossy().into_owned(),
            channel,
        ));
        while h.engine.scan.is_some() {
            h.complete();
        }
        assert_eq!(events.try_recv().unwrap()["type"], "failed");
    }

    #[test]
    fn auxiliary_disconnect_suspends_volume_and_keeps_playable_track() {
        let mut h = Harness::new();
        h.play();
        assert!(h.engine.scheduler.low("old"));
        h.engine.handle(Command::Toggle);
        assert!(!h.engine.scheduler.low("old"));
        let code = if cfg!(windows) { 1167 } else { 19 };
        let e = ClassifiedError::io(io::Error::from_raw_os_error(code), ErrorStep::Read);
        h.engine.scheduler.report("old", &e);
        h.complete();
        assert_eq!(h.engine.phase, Phase::StorageUnavailable);
        assert!(
            !h.engine
                .scheduler
                .submit("old".into(), Work::Extras, || panic!("faulted volume"))
        );
        assert!(!h.engine.tracks[0].unplayable);
        h.retry(None);
        h.complete();
        assert_eq!(h.engine.phase, Phase::Paused);
        assert!(!h.engine.scheduler.faulted("old"));
    }

    #[test]
    fn same_volume_open_waits_but_other_mount_gets_a_slot() {
        let mut h = Harness::new();
        let (entered, release) = h.block();
        for (i, dir) in ["/Volumes/USB/one", "/Volumes/USB/two", "/Volumes/SD/three"]
            .into_iter()
            .enumerate()
        {
            h.engine.apply_scan(&scan(dir, Some(10)));
            h.engine.handle(Command::Play(format!("{dir}/a")));
            if i == 0 {
                entered.recv_timeout(WAIT).unwrap();
            }
            if i == 1 {
                assert_eq!(h.opener.calls.load(Acquire), 1);
                assert!(!h.engine.pending.as_ref().unwrap().started);
            }
        }
        h.complete();
        assert_eq!(h.engine.phase, Phase::Playing);
        assert_eq!(h.engine.queue.current(), Some("/Volumes/SD/three/a"));
        release.send(()).unwrap();
        h.complete();
        assert_eq!(h.engine.queue.current(), Some("/Volumes/SD/three/a"));
        assert!(h.engine.slots[&("/Volumes/USB".into(), 0)].worker.is_none());
    }

    #[test]
    fn extras_requests_share_waiters_and_drop_stale_queue() {
        let mut h = Harness::new();
        h.engine.scheduler.set_playback_low_buffer("old", true);
        let (tx, first) = tauri::async_runtime::channel(1);
        h.engine.handle(Command::Extras("old/a".into(), tx));
        let (tx, second) = tauri::async_runtime::channel(1);
        h.engine.handle(Command::Extras("old/a".into(), tx));
        let pending = h.engine.extras["old/a"].clone();
        assert_eq!(
            pending
                .upgrade()
                .unwrap()
                .lock()
                .unwrap()
                .as_ref()
                .unwrap()
                .len(),
            2
        );
        let (tx, _next) = tauri::async_runtime::channel(1);
        h.engine.handle(Command::Extras("old/b".into(), tx));
        assert!(first.is_closed() && second.is_closed());
        assert_eq!(pending.strong_count(), 0);
        assert!(!h.engine.extras.contains_key("old/a"));
    }

    #[test]
    fn slow_config_never_blocks_playback_and_preserves_user_theme() {
        let mut h = Harness::new();
        let (release, wait) = mpsc::channel();
        let tx = h._tx.clone();
        let root = tempfile::tempdir().unwrap();
        let dir = root.path().to_owned();
        h.engine.store = Some(AsyncConfigStore::spawn_with(
            move || {
                wait.recv_timeout(WAIT).unwrap();
                config::Storage::resolve(None, dir)
            },
            |_, _| Ok(()),
            move |e| {
                let _ = tx.send(Command::Config(e));
            },
        ));
        let (reply, mut initial) = tauri::async_runtime::channel(1);
        h.engine.handle(Command::Initial(reply));
        h.play();
        h.engine.handle(Command::Theme(config::Theme::Dark));
        h.advance(199);
        assert!(initial.try_recv().is_err());
        h.advance(1);
        let state = initial.try_recv().unwrap();
        assert_eq!(state.playback.phase, Phase::Playing);
        assert_eq!(state.theme, config::Theme::Dark);
        release.send(()).unwrap();
        h.complete();
        assert_eq!(h.engine.config.theme, config::Theme::Dark);
        assert_eq!(h.engine.config.last_directory.as_deref(), Some("old"));
    }

    #[test]
    fn diagnostics_never_include_media_or_user_data() {
        let mut h = Harness::new();
        h.engine
            .apply_scan(&scan("/Users/private-name/hidden-directory", Some(7)));
        h.engine.tracks[0].title = "private-title".into();
        h.engine.tracks[0].file_name = "private-file.flac".into();
        h.engine
            .handle(Command::Play(h.engine.tracks[0].id.clone()));
        h.complete();
        let mut err = output_error();
        err.message = "private-serial".into();
        h.engine.fault(err);
        let (tx, mut rx) = tauri::async_runtime::channel(1);
        h.engine.handle(Command::Diagnostics(tx));
        let json = serde_json::to_string(&rx.try_recv().unwrap()).unwrap();
        assert!(json.contains("output_unavailable") && json.contains("phase_change"));
        for secret in [
            "private-",
            "hidden-directory",
            "/Users",
            "track_id",
            "file_name",
            "title",
            "message",
        ] {
            assert!(!json.contains(secret));
        }
    }

    #[test]
    fn configurable_playback_slots_bound_stuck_reads_on_one_volume() {
        let mut h = Harness::new();
        let limits = crate::scheduler::SchedulerLimits {
            max_playback_per_volume: 2,
            ..Default::default()
        };
        h.engine.scheduler = IoScheduler::new(limits, |_, _| {});
        let (entered, release) = h.block();
        h.engine.handle(Command::Play("old/a".into()));
        entered.recv_timeout(WAIT).unwrap();
        h.engine.handle(Command::Play("old/b".into()));
        h.complete();
        assert_eq!(h.engine.phase, Phase::Playing);
        assert_eq!(h.engine.slots.len(), 2);
        assert_eq!(h.engine.active.as_ref().unwrap().slot, 1);
        release.send(()).unwrap();
        h.complete();
        assert_eq!(h.engine.queue.current(), Some("old/b"));
    }
}
