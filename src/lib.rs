mod benchmark;
pub mod diagnostics;
mod patterns;
pub mod platform;
pub mod reports;
use chrono::{DateTime, Utc};
pub use ramzes_core::NAMES;
use ramzes_core::{Algorithm, Step};
use serde::{Deserialize, Serialize};
use std::sync::{
    Mutex,
    atomic::{AtomicBool, AtomicUsize, Ordering::Relaxed},
    mpsc,
};
use std::thread;
use std::time::{Duration, Instant};

pub const TITLE: &str = concat!("RAMzes v", env!("CARGO_PKG_VERSION"));
pub const CREDIT: &str = "Developed by KOS LAB | Oleg Kosenko";
const PRESSURE: &str = "insufficient free memory or commit reserve";
const INVALID: &str = "invalid test configuration";
pub const MIB: usize = 1 << 20;
pub fn threads() -> usize {
    thread::available_parallelism().map_or(1, |n| n.get().saturating_sub(1).clamp(1, 32))
}

#[derive(Clone, Serialize, Deserialize)]
#[serde(default, rename_all = "PascalCase")]
pub struct Config {
    pub mode: String,
    #[serde(rename = "MiB")]
    pub mib: usize,
    pub threads: usize,
    pub passes: usize,
    pub fade_seconds: usize,
    pub reserve: usize,
    #[serde(rename = "BlockKiB")]
    pub block_kib: usize,
    pub rounds: usize,
    pub continuous: bool,
    pub guided: bool,
    pub stop_on_error: bool,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub retest_of: String,
    #[serde(deserialize_with = "nullable")]
    pub algorithms: Vec<String>,
}
fn nullable<'de, D: serde::Deserializer<'de>, T: Deserialize<'de>>(
    d: D,
) -> Result<Vec<T>, D::Error> {
    Ok(Option::<Vec<T>>::deserialize(d)?.unwrap_or_default())
}
impl Default for Config {
    fn default() -> Self {
        Self {
            mode: "quick".into(),
            mib: 0,
            threads: threads().min(4),
            passes: 1,
            fade_seconds: 60,
            reserve: 1024,
            block_kib: 64,
            rounds: 3,
            continuous: false,
            guided: false,
            stop_on_error: false,
            retest_of: String::new(),
            algorithms: vec![],
        }
    }
}
#[derive(Clone, Copy, Default, Serialize, Deserialize)]
#[serde(default, rename_all = "PascalCase")]
pub struct Memory {
    pub total: u64,
    pub available: u64,
    pub commit_free: u64,
    pub cache: u64,
}
impl Memory {
    fn free(self) -> u64 {
        self.available.min(self.commit_free)
    }
    fn limit(self, reserve: usize) -> usize {
        let free = (self.free() / MIB as u64) as usize;
        (free * 60 / 100).min(free.saturating_sub(reserve + 256))
    }
}
impl Config {
    fn prepare(&mut self, mem: Memory) -> Result<Vec<usize>, String> {
        if !(1..=threads()).contains(&self.threads)
            || !(1024..=1048576).contains(&self.reserve)
            || !(1..=86400).contains(&self.fade_seconds)
        {
            return Err(INVALID.into());
        }
        let limit = mem.limit(self.reserve);
        if self.guided {
            if !matches!(self.mode.as_str(), "quick" | "standard" | "deep") {
                return Err(INVALID.into());
            }
            self.mib = if self.mode == "quick" {
                512.min(limit)
            } else {
                limit.min(mem.available as usize / MIB / 2)
            };
            self.threads = threads().min(4);
            self.continuous = false;
            self.fade_seconds = 60;
        } else if self.mib == 0 {
            self.mib = 512.min(limit)
        }
        if self.mib == 0 || self.mib > limit || self.mib > isize::MAX as usize / MIB {
            return Err(format!("{PRESSURE} (max {limit} MiB)"));
        }
        let list = match self.mode.as_str() {
            "quick" => vec![0, 1],
            "standard" => (0..6).collect(),
            "deep" => (0..NAMES.len()).collect(),
            "custom" => {
                let mut out = vec![];
                if self.algorithms.is_empty() || !(1..=10000).contains(&self.passes) {
                    return Err(INVALID.into());
                }
                for name in &self.algorithms {
                    let id = NAMES.iter().position(|&n| n == name).ok_or(INVALID)?;
                    if out.contains(&id) {
                        return Err(INVALID.into());
                    }
                    out.push(id)
                }
                return Ok(out);
            }
            "benchmark" => {
                if !(1..=1024).contains(&self.block_kib)
                    || !(1..=15).contains(&self.rounds)
                    || self.rounds % 2 == 0
                    || self.mib < 16
                    || self.block_kib * 2 * self.threads > 1024 * self.mib
                {
                    return Err(INVALID.into());
                }
                self.continuous = false;
                self.stop_on_error = false;
                vec![]
            }
            _ => return Err(INVALID.into()),
        };
        self.passes = if self.mode == "deep" { 3 } else { 1 };
        self.algorithms = list.iter().map(|&i| NAMES[i].to_owned()).collect();
        Ok(list)
    }
}
#[derive(Clone, Serialize, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub struct Fault {
    pub algorithm: String,
    pub pass: usize,
    pub offset: usize,
    pub expected: String,
    pub actual: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub changes: Option<diagnostics::Changes>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rereads: Option<[String; 3]>,
    pub at: DateTime<Utc>,
}
#[derive(Clone, Default, Serialize, Deserialize)]
#[serde(default, rename_all = "PascalCase")]
pub struct Report {
    pub application: String,
    pub description: reports::Summary,
    pub config: Config,
    pub started: DateTime<Utc>,
    pub seconds: f64,
    pub estimated_total: f64,
    pub wait_ends_at: f64,
    pub checks: usize,
    pub checks_total: usize,
    pub status: String,
    pub message: String,
    pub current: String,
    pub pass: usize,
    pub done: usize,
    pub steps: usize,
    pub errors: usize,
    #[serde(deserialize_with = "nullable")]
    pub faults: Vec<Fault>,
    #[serde(deserialize_with = "nullable")]
    pub results: Vec<benchmark::Measurement>,
    pub memory: Memory,
}
#[derive(Default)]
pub struct Control {
    stopped: AtomicBool,
    stop_on_error: AtomicBool,
    failure: Mutex<Option<String>>,
    faults: Mutex<Vec<Fault>>,
    checks: AtomicUsize,
    wait_ms: AtomicUsize,
}
impl Control {
    pub fn stop(&self) {
        self.stopped.store(true, Relaxed)
    }
    fn fail(&self, msg: String) {
        self.failure.lock().unwrap().get_or_insert(msg);
        self.stop()
    }
    fn check(&self) -> Result<(), ()> {
        if self.stopped.load(Relaxed) {
            Err(())
        } else {
            Ok(())
        }
    }
    fn verified(&self) {
        self.checks.fetch_add(1, Relaxed);
    }
    fn record(&self, f: Fault) {
        let mut faults = self.faults.lock().unwrap();
        let first_only = self.stop_on_error.load(Relaxed);
        if first_only && !faults.is_empty() {
            return;
        }
        if faults.len() < 1024 {
            faults.push(f);
            if first_only {
                self.stop()
            } else if faults.len() == 1024 {
                self.fail("1024 fault safety limit".into())
            }
        }
    }
    fn wait(&self, start: Instant, fade: Duration) -> Result<(), ()> {
        let end = Instant::now() + fade;
        self.wait_ms
            .fetch_max((end - start).as_millis() as usize, Relaxed);
        while Instant::now() < end {
            self.check()?;
            thread::sleep(
                end.saturating_duration_since(Instant::now())
                    .min(Duration::from_millis(25)),
            );
        }
        self.check()
    }
    fn snapshot(&self, r: &mut Report, start: Instant) {
        r.seconds = start.elapsed().as_secs_f64();
        r.checks = self.checks.load(Relaxed);
        r.wait_ends_at = self.wait_ms.load(Relaxed) as f64 / 1000.;
        r.errors = self.faults.lock().unwrap().len();
    }
}

pub fn run(config: Config, control: &Control, mut update: impl FnMut(&Report)) -> Report {
    let start = Instant::now();
    let mut r = Report {
        application: TITLE.into(),
        config,
        started: Utc::now(),
        status: "running".into(),
        ..Default::default()
    };
    control.stop_on_error.store(r.config.stop_on_error, Relaxed);
    let result = execute(&mut r, control, start, &mut update);
    finalize(r, control, start, result)
}

fn finalize(
    mut r: Report,
    control: &Control,
    start: Instant,
    result: Result<(), String>,
) -> Report {
    control.snapshot(&mut r, start);
    r.faults = std::mem::take(&mut *control.faults.lock().unwrap());
    r.status = if let Some(error) = control
        .failure
        .lock()
        .unwrap()
        .take()
        .or_else(|| result.err())
    {
        r.message = error;
        "failed"
    } else if r.config.stop_on_error && r.errors > 0 {
        "errors"
    } else if control.check().is_err() {
        r.message = "context canceled".into();
        "cancelled"
    } else if r.errors > 0 {
        "errors"
    } else {
        "completed"
    }
    .into();
    r.description = reports::explain(&r);
    r
}
fn execute(
    r: &mut Report,
    c: &Control,
    start: Instant,
    update: &mut impl FnMut(&Report),
) -> Result<(), String> {
    if c.check().is_err() {
        return Ok(());
    }
    let _lock = platform::acquire()?;
    r.memory = platform::memory()?;
    let list = r.config.prepare(r.memory)?;
    let cfg = r.config.clone();
    let mut data = platform::Buffer::new(cfg.mib * MIB)?;
    thread::scope(|scope| {
        let (finish, rx) = mpsc::channel::<()>();
        scope.spawn(move || {
            while let Err(mpsc::RecvTimeoutError::Timeout) =
                rx.recv_timeout(Duration::from_millis(250))
            {
                match platform::memory() {
                    Ok(m) if m.free() >= (cfg.reserve * MIB) as u64 => continue,
                    Ok(_) => c.fail(PRESSURE.into()),
                    Err(e) => c.fail(e),
                }
                break;
            }
        });
        if cfg.mode == "benchmark" {
            benchmark::run(data.words(), r, c, |r| {
                c.snapshot(r, start);
                update(r)
            });
        } else {
            r.steps = list.len() * if cfg.continuous { 1 } else { cfg.passes };
            'passes: for pass in 1.. {
                r.pass = pass;
                if cfg.continuous {
                    r.done = 0
                }
                for &algorithm in &list {
                    if c.check().is_err() {
                        break 'passes;
                    }
                    c.checks.store(0, Relaxed);
                    c.wait_ms.store(0, Relaxed);
                    r.current = NAMES[algorithm].into();
                    r.checks_total = Algorithm::ALL[algorithm].checks() * cfg.threads;
                    c.snapshot(r, start);
                    update(r);
                    thread::scope(|s| {
                        let (tx, rx) = mpsc::channel::<()>();
                        let mut rest = data.words();
                        let len = rest.len();
                        for i in 0..cfg.threads {
                            let base = len * i / cfg.threads;
                            let (chunk, next) =
                                rest.split_at_mut(len * (i + 1) / cfg.threads - base);
                            rest = next;
                            let done = tx.clone();
                            s.spawn(move || {
                                let _done = done;
                                let mut host = patterns::DesktopHost { control: c, start };
                                let step = Step {
                                    base_words: base,
                                    pass,
                                    algorithm: Algorithm::ALL[algorithm],
                                    fade: Duration::from_secs(cfg.fade_seconds as u64),
                                };
                                if let Err(ramzes_core::Error::InvalidRange) =
                                    step.run(chunk, &mut host)
                                {
                                    c.fail("invalid worker range".into());
                                }
                            });
                        }
                        drop(tx);
                        while let Err(mpsc::RecvTimeoutError::Timeout) =
                            rx.recv_timeout(Duration::from_millis(400))
                        {
                            c.snapshot(r, start);
                            update(r)
                        }
                    });
                    if c.check().is_err() {
                        break 'passes;
                    }
                    // All workers have joined. Never advance on an incomplete round.
                    if c.checks.load(Relaxed) != r.checks_total {
                        c.fail("verification count mismatch".into());
                        break 'passes;
                    }
                    r.done += 1;
                    if !cfg.continuous && r.done.is_multiple_of(list.len()) && pass < cfg.passes {
                        r.estimated_total =
                            start.elapsed().as_secs_f64() * cfg.passes as f64 / pass as f64
                    }
                    c.snapshot(r, start);
                    update(r);
                }
                if !cfg.continuous && pass == cfg.passes {
                    break;
                }
            }
        }
        drop(finish);
    });
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    fn memory() -> Memory {
        Memory {
            total: 8192 << 20,
            available: 4096 << 20,
            commit_free: 3200 << 20,
            cache: 0,
        }
    }
    #[test]
    fn presets_and_reserve() {
        assert_eq!(memory().limit(1024), 1920);
        assert_eq!(memory().limit(3000), 0);
        for (mode, n, passes) in [("quick", 2, 1), ("standard", 6, 1), ("deep", 10, 3)] {
            let mut cfg = Config {
                mode: mode.into(),
                guided: true,
                continuous: true,
                fade_seconds: 1,
                ..Default::default()
            };
            assert_eq!(cfg.prepare(memory()).unwrap().len(), n);
            assert_eq!(cfg.passes, passes);
            assert_eq!(cfg.mib, if n == 2 { 512 } else { 1920 });
            assert!(!cfg.continuous);
            assert_eq!(cfg.fade_seconds, 60);
            cfg.guided = false;
            cfg.mib = 0;
            cfg.prepare(memory()).unwrap();
            assert_eq!(cfg.mib, 512);
        }
    }
    #[test]
    fn invalid_config() {
        let mut cfg = Config {
            mode: "custom".into(),
            algorithms: vec![NAMES[0].into(); 2],
            ..Default::default()
        };
        assert!(cfg.prepare(memory()).is_err());
        cfg.mode = "benchmark".into();
        cfg.rounds = 4;
        assert!(cfg.prepare(memory()).is_err());
        cfg.mode = "quick".into();
        cfg.mib = usize::MAX;
        assert!(cfg.prepare(memory()).unwrap_err().starts_with(PRESSURE));
    }
    #[test]
    fn fault_limit() {
        let c = Control::default();
        for offset in 0..1030 {
            c.record(Fault {
                offset: offset * 8,
                pass: 1,
                algorithm: NAMES[0].into(),
                expected: "0x0000000000000000".into(),
                actual: "0xFFFFFFFFFFFFFFFF".into(),
                changes: None,
                rereads: None,
                at: Utc::now(),
            });
        }
        assert!(c.check().is_err());
        assert_eq!(c.faults.lock().unwrap().len(), 1024);
    }
    #[test]
    fn cancellation_keeps_faults_and_exact_values() {
        use ramzes_core::{Host, Mismatch};
        let c = Control::default();
        let start = Instant::now();
        let mut host = patterns::DesktopHost { control: &c, start };
        host.mismatch(Mismatch {
            algorithm: Algorithm::Address,
            pass: 1,
            offset: 80,
            expected: 0x50,
            actual: (1u64 << 63) | 0x50,
            rereads: [0x50; 3],
        });
        c.stop();
        let r = finalize(Report::default(), &c, start, Ok(()));
        assert_eq!(r.status, "cancelled");
        assert_eq!((r.errors, r.faults.len(), r.done), (1, 1, 0));
        assert_eq!(r.faults[0].actual, "0x8000000000000050");
        for ru in [true, false] {
            let txt = reports::text(&r, ru);
            assert!(txt.contains("cancelled") && txt.contains("0x8000000000000050"));
        }
        let csv = String::from_utf8(reports::csv(&r).unwrap()).unwrap();
        assert!(csv.contains("cancelled") && csv.contains("0x8000000000000050"));
        let round_trip: Report = serde_json::from_slice(&serde_json::to_vec(&r).unwrap()).unwrap();
        assert_eq!(round_trip.faults[0].actual, r.faults[0].actual);
    }
    #[test]
    fn cancel_during_fade() {
        let c = Control::default();
        let start = Instant::now();
        thread::scope(|s| {
            s.spawn(|| {
                thread::sleep(Duration::from_millis(10));
                c.stop()
            });
            assert!(c.wait(start, Duration::from_secs(60)).is_err());
        });
        assert!(start.elapsed() < Duration::from_secs(2));
    }
    #[test]
    fn first_error_across_workers() {
        let c = Control::default();
        c.stop_on_error.store(true, Relaxed);
        let mut r = Report::default();
        r.config.stop_on_error = true;
        r.config.retest_of = "1700000000000000000.json".into();
        let start = Instant::now();
        thread::scope(|s| {
            for i in 0..4 {
                use ramzes_core::{Host, Mismatch};
                let mut host = patterns::DesktopHost { control: &c, start };
                s.spawn(move || {
                    host.mismatch(Mismatch {
                        algorithm: Algorithm::Modulo,
                        pass: 1,
                        offset: (i * 128 + 10) * 8,
                        expected: 0,
                        actual: 1 << 42,
                        rereads: [1 << 42; 3],
                    });
                    assert!(host.cancelled());
                });
            }
        });
        let result = finalize(r, &c, start, Ok(()));
        assert_eq!(result.errors, 1);
        assert_eq!(result.status, "errors");
        assert_eq!(result.faults[0].actual, "0x0000040000000000");
        assert_eq!(
            result.faults[0].changes.as_ref().unwrap().xor,
            result.faults[0].actual
        );
        assert!(
            result.faults[0]
                .rereads
                .as_ref()
                .unwrap()
                .iter()
                .all(|v| v == &result.faults[0].actual)
        );
        assert_eq!(result.faults[0].algorithm, "Modulo Pattern");
        assert!(result.description.en.contains("first mismatch"));
        let json = serde_json::to_value(&result).unwrap();
        assert_eq!(json["Config"]["RetestOf"], "1700000000000000000.json");
        assert_eq!(json["Config"]["StopOnError"], true);
    }
    #[test]
    fn parallel_workers() {
        let mut words = vec![0; 2051];
        let c = Control::default();
        thread::scope(|s| {
            for (i, slice) in words.chunks_mut(1026).enumerate() {
                let mut host = patterns::DesktopHost {
                    control: &c,
                    start: Instant::now(),
                };
                let step = Step {
                    algorithm: Algorithm::Address,
                    base_words: i * 1026,
                    pass: 1,
                    fade: Duration::ZERO,
                };
                s.spawn(move || step.run(slice, &mut host).unwrap());
            }
        });
        assert!(c.faults.lock().unwrap().is_empty());
        assert_eq!(c.checks.load(Relaxed), 2);
        for (i, w) in words.iter().enumerate() {
            assert_eq!(*w, (i * 8) as u64);
        }
    }
}
