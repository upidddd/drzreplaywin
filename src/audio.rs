use crate::config::Config;
use std::collections::VecDeque;
use std::io::Write;
use std::process::ChildStdin;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Condvar, Mutex};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

pub const RATE: usize = 48000;
const LATENCY: f64 = 0.05;
const MAX_BACKLOG: f64 = 0.15;
// a mic always sends samples, even silence, so nothing for this long means it's stuck
const MIC_STALL: Duration = Duration::from_secs(3);
const RECHECK: Duration = Duration::from_secs(3);

pub type Log = Arc<dyn Fn(String) + Send + Sync>;

#[derive(Default)]
struct Buf {
    data: VecDeque<f32>,
    primed: bool,
}

pub struct Source {
    buf: Arc<Mutex<Buf>>,
    stop: Arc<AtomicBool>,
    alive: Arc<AtomicBool>,
    last_data: Arc<Mutex<Instant>>,
    thread: Option<JoinHandle<()>>,
}

#[derive(Clone, Copy, PartialEq)]
pub enum Kind {
    System,
    Mic,
}

impl Source {
    pub fn open(kind: Kind, name: &str, log: Log) -> Result<(Source, String), String> {
        let buf = Arc::new(Mutex::new(Buf::default()));
        let stop = Arc::new(AtomicBool::new(false));
        let alive = Arc::new(AtomicBool::new(true));
        let last_data = Arc::new(Mutex::new(Instant::now()));
        let (tx, rx) = std::sync::mpsc::channel::<Result<String, String>>();
        let (b, s, a, l, n) = (buf.clone(), stop.clone(), alive.clone(), last_data.clone(), name.to_string());
        let thread = std::thread::spawn(move || {
            if let Err(e) = platform::capture(kind, &n, &b, &s, &l, &tx) {
                let _ = tx.send(Err(e.clone()));
                log(format!("audio: capture stopped: {e}"));
            }
            a.store(false, Ordering::Relaxed);
        });
        match rx.recv_timeout(Duration::from_secs(5)) {
            Ok(Ok(info)) => Ok((Source { buf, stop, alive, last_data, thread: Some(thread) }, info)),
            Ok(Err(e)) => {
                stop.store(true, Ordering::Relaxed);
                Err(e)
            }
            Err(_) => {
                stop.store(true, Ordering::Relaxed);
                Err("the device didn't start".into())
            }
        }
    }

    fn clear(&self) {
        let mut g = self.buf.lock().unwrap();
        g.data.clear();
        g.primed = false;
    }

    fn pull(&self, n: usize) -> Option<Vec<f32>> {
        let mut g = self.buf.lock().unwrap();
        let count = g.data.len() / 2;
        if !g.primed {
            if (count as f64) < n as f64 + LATENCY * RATE as f64 {
                return None;
            }
            g.primed = true;
        }
        let extra = count as i64 - n as i64 - (MAX_BACKLOG * RATE as f64) as i64;
        if extra > 0 {
            let drop = count - n - (LATENCY * RATE as f64) as usize;
            g.data.drain(..drop * 2);
        }
        let count = g.data.len() / 2;
        if count < n {
            g.primed = false;
            let mut got: Vec<f32> = g.data.drain(..).collect();
            got.resize(n * 2, 0.0);
            return Some(got);
        }
        Some(g.data.drain(..n * 2).collect())
    }

    fn healthy(&self, kind: Kind) -> bool {
        self.alive.load(Ordering::Relaxed) && (kind == Kind::System || self.last_data.lock().unwrap().elapsed() < MIC_STALL)
    }

    fn close(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
        if let Some(t) = self.thread.take() {
            let _ = t.join();
        }
    }
}

pub fn devices() -> (Vec<String>, Vec<String>) {
    platform::devices()
}

fn default_endpoint(kind: Kind) -> Option<String> {
    platform::default_endpoint(kind)
}

struct Shared {
    anchor: Mutex<Option<Instant>>,
    anchored: Condvar,
    stop: AtomicBool,
    working: AtomicBool,
}

pub struct Mixer {
    shared: Arc<Shared>,
    thread: Option<JoinHandle<()>>,
}

impl Mixer {
    pub fn start(cfg: &Config, out: ChildStdin, log: Log) -> Mixer {
        let shared = Arc::new(Shared { anchor: Mutex::new(None), anchored: Condvar::new(), stop: AtomicBool::new(false), working: AtomicBool::new(true) });
        let (s, cfg) = (shared.clone(), cfg.clone());
        let thread = std::thread::Builder::new().name("audio".into()).spawn(move || run(&cfg, out, &s, log)).ok();
        Mixer { shared, thread }
    }

    pub fn stop(&mut self) {
        self.shared.stop.store(true, Ordering::Relaxed);
        self.shared.anchored.notify_all();
        self.thread.take();
    }

    pub fn set_anchor(&self, t: Instant) {
        let mut a = self.shared.anchor.lock().unwrap();
        if a.is_none() {
            *a = Some(t + Duration::from_secs_f64(LATENCY));
            self.shared.anchored.notify_all();
        }
    }

    pub fn working(&self) -> bool {
        self.shared.working.load(Ordering::Relaxed)
    }
}

fn wanted(cfg: &Config) -> Vec<(Kind, String)> {
    let mut v = vec![];
    if cfg.b("system_audio") {
        v.push((Kind::System, cfg.s("system_device")));
    }
    if cfg.b("mic") {
        v.push((Kind::Mic, cfg.s("mic_device")));
    }
    v
}

fn open_one(kind: Kind, name: &str, log: &Log, quiet: bool) -> Option<Source> {
    let label = if kind == Kind::System { "system" } else { "mic" };
    match Source::open(kind, name, log.clone()) {
        Ok((s, info)) => {
            log(format!("audio: {label} = {info}"));
            Some(s)
        }
        Err(e) => {
            if !quiet {
                log(format!("audio: {label} failed: {e}"));
            }
            None
        }
    }
}

fn run(cfg: &Config, mut out: ChildStdin, sh: &Shared, log: Log) {
    let want = wanted(cfg);
    let follow = (cfg.s("system_device").is_empty() && cfg.b("system_audio"), cfg.s("mic_device").is_empty() && cfg.b("mic"));
    let ids = |f: (bool, bool)| (f.0.then(|| default_endpoint(Kind::System)).flatten(), f.1.then(|| default_endpoint(Kind::Mic)).flatten());
    let mut cur_ids = ids(follow);
    let mut sources: Vec<(Kind, String, Option<Source>)> = want.iter().map(|(k, n)| (*k, n.clone(), open_one(*k, n, &log, false))).collect();
    // reopen devices in the background so the mix never waits on a slow one
    let mut opening: Vec<Option<std::sync::mpsc::Receiver<Option<Source>>>> = sources.iter().map(|_| None).collect();
    let any_open = |v: &Vec<(Kind, String, Option<Source>)>| v.is_empty() || v.iter().any(|s| s.2.is_some());
    sh.working.store(any_open(&sources), Ordering::Relaxed);
    let anchor = {
        let mut a = sh.anchor.lock().unwrap();
        let end = Instant::now() + Duration::from_secs(5);
        while a.is_none() && !sh.stop.load(Ordering::Relaxed) {
            let left = end.saturating_duration_since(Instant::now());
            if left.is_zero() {
                break;
            }
            a = sh.anchored.wait_timeout(a, left).unwrap().0;
        }
        *a.get_or_insert_with(|| Instant::now() + Duration::from_secs_f64(LATENCY))
    };
    for s in sources.iter().filter_map(|s| s.2.as_ref()) {
        s.clear();
    }
    let vol = |k: Kind| if k == Kind::System { cfg.f("system_volume") / 100.0 } else { cfg.f("mic_volume") / 100.0 } as f32;
    let mut written: i64 = 0;
    let mut next_check = Instant::now() + RECHECK;
    while !sh.stop.load(Ordering::Relaxed) {
        let now = Instant::now();
        let need = (now.saturating_duration_since(anchor).as_secs_f64() * RATE as f64) as i64 - written;
        if need > 0 {
            let n = need as usize;
            let mut mix = vec![0.0f32; n * 2];
            for (kind, _, src) in &sources {
                if let Some(part) = src.as_ref().and_then(|s| s.pull(n)) {
                    let v = vol(*kind);
                    for (m, p) in mix.iter_mut().zip(part) {
                        *m += p * v;
                    }
                }
            }
            let mut bytes = Vec::with_capacity(n * 4);
            for m in &mix {
                bytes.extend_from_slice(&((m.clamp(-1.0, 1.0) * 32767.0) as i16).to_le_bytes());
            }
            if out.write_all(&bytes).is_err() {
                break;
            }
            written += need;
        }
        for (i, rx) in opening.iter_mut().enumerate() {
            if let Some(Ok(got)) = rx.as_ref().map(|r| r.try_recv()) {
                if let Some(s) = got.as_ref() {
                    s.clear();
                }
                sources[i].2 = got;
                *rx = None;
                sh.working.store(any_open(&sources), Ordering::Relaxed);
            }
        }
        if now >= next_check {
            next_check = now + RECHECK;
            let switched = (follow.0 || follow.1) && {
                let new = ids(follow);
                let changed = new != cur_ids;
                cur_ids = new;
                changed
            };
            if switched {
                log("audio: default device changed, reopening".into());
            }
            for (i, (kind, name, slot)) in sources.iter_mut().enumerate() {
                let lost = slot.as_ref().is_some_and(|s| !s.healthy(*kind));
                if opening[i].is_some() || !(switched || lost || slot.is_none()) {
                    continue;
                }
                if lost {
                    log(format!("audio: {} device lost or stuck, reopening", if *kind == Kind::System { "system" } else { "mic" }));
                }
                if let Some(mut s) = slot.take() {
                    s.close();
                }
                let (tx, rx) = std::sync::mpsc::channel();
                let (k, n, l, quiet) = (*kind, name.clone(), log.clone(), !(switched || lost));
                std::thread::spawn(move || {
                    let _ = tx.send(open_one(k, &n, &l, quiet));
                });
                opening[i] = Some(rx);
            }
        }
        std::thread::sleep(Duration::from_millis(10));
    }
    for s in sources.iter_mut().filter_map(|s| s.2.as_mut()) {
        s.close();
    }
}

#[cfg(windows)]
mod platform {
    use super::*;
    use wasapi::{initialize_mta, DeviceEnumerator, Direction, SampleType, StreamMode, WaveFormat};

    pub fn devices() -> (Vec<String>, Vec<String>) {
        let _ = initialize_mta();
        let list = |d: Direction| -> Vec<String> {
            let Ok(en) = DeviceEnumerator::new() else { return vec![] };
            let Ok(col) = en.get_device_collection(d) else { return vec![] };
            (&col).into_iter().filter_map(|dev| dev.ok()?.get_friendlyname().ok()).collect()
        };
        (list(Direction::Render), list(Direction::Capture))
    }

    pub fn default_endpoint(kind: Kind) -> Option<String> {
        let _ = initialize_mta();
        let en = DeviceEnumerator::new().ok()?;
        let d = en.get_default_device(if kind == Kind::System { Direction::Render } else { Direction::Capture }).ok()?;
        d.get_id().ok()
    }

    pub fn capture(
        kind: Kind,
        name: &str,
        buf: &Arc<Mutex<Buf>>,
        stop: &AtomicBool,
        last_data: &Mutex<Instant>,
        tx: &std::sync::mpsc::Sender<Result<String, String>>,
    ) -> Result<(), String> {
        let e = |e: wasapi::WasapiError| e.to_string();
        let _ = initialize_mta();
        let en = DeviceEnumerator::new().map_err(e)?;
        let dir = if kind == Kind::System { Direction::Render } else { Direction::Capture };
        let device = if name.is_empty() {
            en.get_default_device(dir).map_err(e)?
        } else {
            let col = en.get_device_collection(dir).map_err(e)?;
            (&col).into_iter().filter_map(|d| d.ok()).find(|d| d.get_friendlyname().is_ok_and(|n| n.starts_with(name))).ok_or_else(|| "no device".to_string())?
        };
        let label = device.get_friendlyname().unwrap_or_default();
        let fmt = WaveFormat::new(32, 32, SampleType::Float, RATE, 2, None);
        // capturing from a playback device is the loopback. event timing first, some drivers refuse it, then polling
        let mut started = None;
        let mut why = String::new();
        for events in [true, false] {
            let mut c = device.get_iaudioclient().map_err(e)?;
            let (_, min_time) = c.get_device_period().map_err(e)?;
            let mode = if events {
                StreamMode::EventsShared { autoconvert: true, buffer_duration_hns: min_time }
            } else {
                StreamMode::PollingShared { autoconvert: true, buffer_duration_hns: 1_000_000 }
            };
            match c.initialize_client(&fmt, Direction::Capture, mode, None) {
                Ok(()) => {
                    started = Some((c, events));
                    break;
                }
                Err(x) => why = format!("{why}{}{x}", if why.is_empty() { "" } else { "; then " }),
            }
        }
        let Some((client, events)) = started else { return Err(why) };
        let ev = if events { Some(client.set_get_eventhandle().map_err(e)?) } else { None };
        let cap = client.get_audiocaptureclient().map_err(e)?;
        client.start_stream().map_err(e)?;
        let _ = tx.send(Ok(format!("{label} ({RATE} Hz, stereo{})", if events { "" } else { ", polling" })));
        let mut bytes: VecDeque<u8> = VecDeque::new();
        while !stop.load(Ordering::Relaxed) {
            if let Err(x) = cap.read_from_device_to_deque(&mut bytes) {
                let _ = client.stop_stream();
                return Err(x.to_string());
            }
            if !bytes.is_empty() {
                *last_data.lock().unwrap() = Instant::now();
                let n = bytes.len() / 4 * 4;
                let mut samples = Vec::with_capacity(n / 4);
                let raw: Vec<u8> = bytes.drain(..n).collect();
                for c in raw.chunks_exact(4) {
                    samples.push(f32::from_le_bytes([c[0], c[1], c[2], c[3]]));
                }
                buf.lock().unwrap().data.extend(samples);
            }
            match &ev {
                // loopback sends nothing while nothing plays, the timeout is normal
                Some(ev) => {
                    let _ = ev.wait_for_event(200);
                }
                None => std::thread::sleep(Duration::from_millis(10)),
            }
        }
        let _ = client.stop_stream();
        Ok(())
    }
}

#[cfg(not(windows))]
mod platform {
    use super::*;

    pub fn devices() -> (Vec<String>, Vec<String>) {
        (vec![], vec![])
    }
    pub fn default_endpoint(_kind: Kind) -> Option<String> {
        None
    }
    pub fn capture(
        _kind: Kind,
        _name: &str,
        _buf: &Arc<Mutex<Buf>>,
        _stop: &AtomicBool,
        _last_data: &Mutex<Instant>,
        _tx: &std::sync::mpsc::Sender<Result<String, String>>,
    ) -> Result<(), String> {
        Err("sound capture only works on Windows".into())
    }
}
