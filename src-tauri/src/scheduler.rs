use crate::{config::clean_windows_path, errors::ClassifiedError};
use std::{
    collections::{HashMap, HashSet, VecDeque},
    path::Path,
    sync::{
        Arc, Condvar, Mutex,
        atomic::{AtomicUsize, Ordering},
    },
    thread,
};

// Never stat a potentially hung device on the controller. Scan roots are canonicalized by workers.
pub fn volume_key(path: &Path) -> String {
    let name = clean_windows_path(&path.to_string_lossy());
    let windows = name.replace('/', "\\");
    if let Some(unc) = windows.strip_prefix(r"\\") {
        let mut parts = unc.split('\\').filter(|s| !s.is_empty());
        if let (Some(host), Some(share)) = (parts.next(), parts.next()) {
            return format!(r"\\{host}\{share}").to_lowercase();
        }
    }
    if matches!(windows.as_bytes(),[letter,b':',b'\\',..]|[letter,b':'] if letter.is_ascii_alphabetic())
    {
        return format!("{}\\", windows[..2].to_ascii_lowercase());
    }
    if name.starts_with('/') {
        let parts: Vec<_> = name.split('/').filter(|s| !s.is_empty()).collect();
        let count = match parts.as_slice() {
            ["Volumes" | "mnt", _, ..] => 2,
            ["media", _, _, ..] => 3,
            ["run", "media", _, _, ..] => 4,
            _ => 0,
        };
        if count > 0 {
            return format!("/{}", parts[..count].join("/"));
        }
    }
    let root = if path.extension().and_then(|e| e.to_str()).is_some_and(|e| {
        matches!(
            e.to_ascii_lowercase().as_str(),
            "mp3" | "flac" | "wav" | "m4a" | "ogg" | "opus" | "json"
        )
    }) {
        path.parent().unwrap_or(path)
    } else {
        path
    };
    root.components()
        .collect::<std::path::PathBuf>()
        .to_string_lossy()
        .into_owned()
}

#[derive(Clone, Copy)]
pub struct SchedulerLimits {
    pub max_playback_per_volume: usize,
    pub max_global_playback: usize,
    pub max_background_per_volume: usize,
    pub max_global_background: usize,
    pub max_queued_background: usize,
}
impl Default for SchedulerLimits {
    fn default() -> Self {
        Self {
            max_playback_per_volume: 1,
            max_global_playback: 2,
            max_background_per_volume: 1,
            max_global_background: 2,
            max_queued_background: 32,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Work {
    Scan,
    Extras,
}
struct Job {
    volume: String,
    work: Work,
    generation: u64,
    // A yielded job goes to the back so another volume or the current cover can run.
    step: Box<dyn FnMut() -> bool + Send>,
}
#[derive(Default)]
struct State {
    queue: VecDeque<Job>,
    running: HashMap<String, usize>,
    low: HashSet<String>,
    faulted: HashSet<String>,
    latest: [u64; 2],
    shutdown: bool,
}
struct Pool {
    state: Mutex<State>,
    ready: Condvar,
    limits: SchedulerLimits,
}
type FaultHandler = Box<dyn Fn(String, ClassifiedError) + Send + Sync>;
pub struct IoScheduler {
    pool: Arc<Pool>,
    fault: FaultHandler,
    playback: AtomicUsize,
}
impl IoScheduler {
    pub fn new(
        limits: SchedulerLimits,
        fault: impl Fn(String, ClassifiedError) + Send + Sync + 'static,
    ) -> Arc<Self> {
        assert!(
            limits.max_global_background > 0
                && limits.max_background_per_volume > 0
                && limits.max_queued_background > 0
        );
        let pool = Arc::new(Pool {
            state: Mutex::default(),
            ready: Condvar::new(),
            limits,
        });
        for _ in 0..limits.max_global_background {
            let pool = pool.clone();
            thread::spawn(move || pool.run());
        }
        Arc::new(Self {
            pool,
            fault: Box::new(fault),
            playback: AtomicUsize::new(0),
        })
    }
    pub fn limits(&self) -> SchedulerLimits {
        self.pool.limits
    }
    pub fn set_playback_count(&self, count: usize) {
        self.playback.store(count, Ordering::Relaxed);
    }
    pub fn inflight_count(&self) -> usize {
        self.playback.load(Ordering::Relaxed)
            + self
                .pool
                .state
                .lock()
                .unwrap()
                .running
                .values()
                .sum::<usize>()
    }
    pub fn set_playback_low_buffer(&self, volume: &str, low: bool) {
        let mut s = self.pool.state.lock().unwrap();
        if low {
            s.low.insert(volume.into());
        } else if s.low.remove(volume) {
            self.pool.ready.notify_all();
        }
    }
    pub fn low(&self, volume: &str) -> bool {
        self.pool.state.lock().unwrap().low.contains(volume)
    }
    pub fn faulted(&self, volume: &str) -> bool {
        self.pool.state.lock().unwrap().faulted.contains(volume)
    }
    pub fn mark_volume_faulted(&self, volume: &str) -> bool {
        let mut s = self.pool.state.lock().unwrap();
        s.queue.retain(|j| j.volume != volume);
        s.faulted.insert(volume.into())
    }
    pub fn report(&self, volume: &str, error: &ClassifiedError) {
        if error.explicit_disconnect && self.mark_volume_faulted(volume) {
            (self.fault)(volume.into(), error.clone());
        }
    }
    pub fn clear_volume_fault(&self, volume: &str) {
        self.pool.state.lock().unwrap().faulted.remove(volume);
    }
    pub fn supersede(&self, work: Work) {
        let mut s = self.pool.state.lock().unwrap();
        s.latest[work as usize] += 1;
        s.queue.retain(|j| j.work != work);
    }
    pub fn submit(
        &self,
        volume: String,
        work: Work,
        step: impl FnMut() -> bool + Send + 'static,
    ) -> bool {
        let mut s = self.pool.state.lock().unwrap();
        if s.faulted.contains(&volume) {
            return false;
        }
        let generation = s.latest[work as usize];
        if s.queue.len() >= self.pool.limits.max_queued_background {
            s.queue.pop_front();
        }
        s.queue.push_back(Job {
            volume,
            work,
            generation,
            step: Box::new(step),
        });
        self.pool.ready.notify_all();
        true
    }
}
impl Pool {
    fn run(&self) {
        loop {
            let mut job = {
                let mut s = self.state.lock().unwrap();
                loop {
                    if s.shutdown {
                        return;
                    }
                    if let Some(i) = s.queue.iter().position(|job| {
                        !s.low.contains(&job.volume)
                            && s.running.get(&job.volume).copied().unwrap_or_default()
                                < self.limits.max_background_per_volume
                    }) {
                        let job = s.queue.remove(i).unwrap();
                        *s.running.entry(job.volume.clone()).or_default() += 1;
                        break job;
                    }
                    s = self.ready.wait(s).unwrap();
                }
            };
            let resume = std::panic::catch_unwind(std::panic::AssertUnwindSafe(&mut job.step))
                .unwrap_or(false);
            let mut s = self.state.lock().unwrap();
            let count = s.running.get_mut(&job.volume).unwrap();
            *count -= 1;
            if *count == 0 {
                s.running.remove(&job.volume);
            }
            if resume
                && !s.shutdown
                && !s.faulted.contains(&job.volume)
                && s.latest[job.work as usize] == job.generation
                && s.queue.len() < self.limits.max_queued_background
            {
                s.queue.push_back(job);
            }
            self.ready.notify_all();
        }
    }
}
impl Drop for IoScheduler {
    fn drop(&mut self) {
        let mut state = self.pool.state.lock().unwrap();
        state.shutdown = true;
        state.queue.clear();
        self.pool.ready.notify_all();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{sync::mpsc, time::Duration};
    const WAIT: Duration = Duration::from_secs(2);
    #[test]
    fn volume_keys_cover_drive_unc_mounts_and_files() {
        for (name, key) in [
            (r"\\?\E:\Music\x.flac", r"e:\"),
            (r"\\?\UNC\NAS\Share\Artist", r"\\nas\share"),
            (r"\\NAS\Share\album", r"\\nas\share"),
            ("/Volumes/Travel/Artist", "/Volumes/Travel"),
            ("/media/user/USB/Music", "/media/user/USB"),
            ("/run/media/user/USB/Music", "/run/media/user/USB"),
            ("/mnt/stick/Album", "/mnt/stick"),
        ] {
            assert_eq!(volume_key(Path::new(name)), key);
        }
        assert_eq!(
            volume_key(Path::new("/library/song.mp3")),
            volume_key(Path::new("/library"))
        );
    }
    #[test]
    fn paused_jobs_yield_to_healthy_volume_and_resume() {
        let pool = IoScheduler::new(Default::default(), |_, _| {});
        pool.set_playback_low_buffer("a", true);
        let (tx, rx) = mpsc::channel();
        for volume in ["a", "b"] {
            let tx = tx.clone();
            pool.submit(volume.into(), Work::Scan, move || {
                tx.send(volume).unwrap();
                false
            });
        }
        assert_eq!(rx.recv_timeout(WAIT).unwrap(), "b");
        assert!(rx.try_recv().is_err());
        pool.set_playback_low_buffer("a", false);
        assert_eq!(rx.recv_timeout(WAIT).unwrap(), "a");
    }
    #[test]
    fn worker_and_queue_limits_survive_a_hundred_jobs() {
        let pool = IoScheduler::new(
            SchedulerLimits {
                max_queued_background: 4,
                ..Default::default()
            },
            |_, _| {},
        );
        let (entered, started) = mpsc::channel();
        let mut releases = vec![];
        for volume in ["a", "b"] {
            let (tx, rx) = mpsc::channel();
            releases.push(tx);
            let entered = entered.clone();
            pool.submit(volume.into(), Work::Scan, move || {
                entered.send(thread::current().id()).unwrap();
                rx.recv_timeout(WAIT).unwrap();
                false
            });
        }
        let ids = [
            started.recv_timeout(WAIT).unwrap(),
            started.recv_timeout(WAIT).unwrap(),
        ];
        assert_ne!(ids[0], ids[1]);
        let (tx, rx) = mpsc::channel();
        for i in 0..100 {
            let tx = tx.clone();
            pool.submit("a".into(), Work::Extras, move || {
                tx.send((i, thread::current().id())).unwrap();
                false
            });
            assert!(pool.pool.state.lock().unwrap().queue.len() <= 4);
        }
        assert_eq!(pool.inflight_count(), 2);
        releases[1].send(()).unwrap();
        assert!(rx.recv_timeout(Duration::from_millis(30)).is_err());
        releases[0].send(()).unwrap();
        for i in 96..100 {
            let (n, id) = rx.recv_timeout(WAIT).unwrap();
            assert_eq!(n, i);
            assert!(ids.contains(&id));
        }
    }
}
