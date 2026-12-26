use std::sync::{Arc, Condvar, Mutex};
use std::thread;
use std::time::{Duration, Instant};
use tauri::AppHandle;

struct Schedule {
    next_fire: Option<Instant>,
    remaining_on_pause: Option<Duration>,
    paused: bool,
    reminder_open: bool,
    interval_secs: u64,
    quit: bool,
}

#[derive(Clone)]
pub struct Scheduler {
    inner: Arc<(Mutex<Schedule>, Condvar)>,
}

impl Scheduler {
    pub fn new(interval_minutes: u64, paused: bool) -> Self {
        let interval_secs = interval_minutes.max(1) * 60;
        let now = Instant::now();
        let next_fire = if paused {
            None
        } else {
            Some(now + Duration::from_secs(interval_secs))
        };

        Self {
            inner: Arc::new((
                Mutex::new(Schedule {
                    next_fire,
                    remaining_on_pause: paused.then(|| Duration::from_secs(interval_secs)),
                    paused,
                    reminder_open: false,
                    interval_secs,
                    quit: false,
                }),
                Condvar::new(),
            )),
        }
    }

    pub fn spawn(&self, app: AppHandle) {
        let inner = Arc::clone(&self.inner);
        thread::Builder::new()
            .name("kiro-scheduler".into())
            .spawn(move || {
                let (lock, cvar) = &*inner;
                let mut s = lock.lock().unwrap();

                loop {
                    if s.quit {
                        break;
                    }

                    // Sleep in the OS kernel at 0% CPU while paused or while Kiro is already open.
                    if s.paused || s.reminder_open {
                        s = cvar.wait(s).unwrap();
                        continue;
                    }

                    let deadline = match s.next_fire {
                        Some(d) => d,
                        None => {
                            let d = Instant::now() + Duration::from_secs(s.interval_secs);
                            s.next_fire = Some(d);
                            d
                        }
                    };

                    let now = Instant::now();
                    if now < deadline {
                        let (guard, _) = cvar.wait_timeout(s, deadline - now).unwrap();
                        s = guard;
                        continue;
                    }

                    // Drop lock before invoking platform fullscreen checks.
                    drop(s);
                    let fullscreen = crate::fullscreen::is_fullscreen_active();
                    s = lock.lock().unwrap();

                    if s.quit || s.paused || s.reminder_open {
                        continue;
                    }
                    if !matches!(s.next_fire, Some(d) if Instant::now() >= d) {
                        continue;
                    }

                    if fullscreen {
                        // Stay quiet during fullscreen apps; re-check in 60 seconds.
                        s.next_fire = Some(Instant::now() + Duration::from_secs(60));
                        continue;
                    }

                    s.reminder_open = true;
                    s.next_fire = None;
                    drop(s);

                    crate::window::open_reminder(&app, false);
                    s = lock.lock().unwrap();
                }
            })
            .expect("failed to spawn Kiro scheduler thread");
    }

    pub fn mark_reminder_opened_manual(&self) {
        let (lock, cvar) = &*self.inner;
        let mut s = lock.lock().unwrap();
        s.reminder_open = true;
        cvar.notify_all();
    }

    pub fn schedule_after_drink(&self) {
        let (lock, cvar) = &*self.inner;
        let mut s = lock.lock().unwrap();
        let dur = Duration::from_secs(s.interval_secs);
        if s.paused {
            s.remaining_on_pause = Some(dur);
            s.next_fire = None;
        } else {
            s.next_fire = Some(Instant::now() + dur);
        }
        cvar.notify_all();
    }

    pub fn schedule_snooze(&self, snooze_secs: u64) {
        let (lock, cvar) = &*self.inner;
        let mut s = lock.lock().unwrap();
        let dur = Duration::from_secs(snooze_secs);
        if s.paused {
            s.remaining_on_pause = Some(dur);
            s.next_fire = None;
        } else {
            s.next_fire = Some(Instant::now() + dur);
        }
        cvar.notify_all();
    }

    pub fn on_window_closed(&self) {
        let (lock, cvar) = &*self.inner;
        let mut s = lock.lock().unwrap();
        s.reminder_open = false;
        if !s.paused && s.next_fire.is_none() {
            s.next_fire = Some(Instant::now() + Duration::from_secs(s.interval_secs));
        }
        cvar.notify_all();
    }

    pub fn set_paused(&self, paused: bool) {
        let (lock, cvar) = &*self.inner;
        let mut s = lock.lock().unwrap();
        if s.paused == paused {
            return;
        }
        s.paused = paused;
        if paused {
            let now = Instant::now();
            s.remaining_on_pause = s
                .next_fire
                .map(|d| d.saturating_duration_since(now))
                .or(Some(Duration::from_secs(s.interval_secs)));
            s.next_fire = None;
        } else {
            let rem = s
                .remaining_on_pause
                .take()
                .filter(|d| !d.is_zero())
                .unwrap_or_else(|| Duration::from_secs(s.interval_secs));
            s.next_fire = Some(Instant::now() + rem);
        }
        cvar.notify_all();
    }

    pub fn set_interval(&self, interval_minutes: u64) {
        let (lock, cvar) = &*self.inner;
        let mut s = lock.lock().unwrap();
        s.interval_secs = interval_minutes.max(1) * 60;
        let dur = Duration::from_secs(s.interval_secs);
        if s.paused {
            s.remaining_on_pause = Some(dur);
            s.next_fire = None;
        } else {
            s.next_fire = Some(Instant::now() + dur);
        }
        cvar.notify_all();
    }

    pub fn stop(&self) {
        let (lock, cvar) = &*self.inner;
        let mut s = lock.lock().unwrap();
        s.quit = true;
        cvar.notify_all();
    }
}
