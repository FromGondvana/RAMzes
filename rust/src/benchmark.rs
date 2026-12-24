use crate::{Control, Report};
use serde::{Deserialize, Serialize};
use std::{
    hint::black_box,
    sync::Barrier,
    time::{Duration, Instant},
};

#[derive(Clone, Serialize, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub struct Measurement {
    pub operation: String,
    pub threads: usize,
    #[serde(rename = "GBs")]
    pub gbs: f64,
    #[serde(rename = "NS")]
    pub ns: f64,
    pub cache_risk: bool,
}
fn next(mut x: u64) -> u64 {
    x ^= x << 13;
    x ^= x >> 7;
    x ^ (x << 17)
}
fn cycle(data: &mut [u64], c: &Control) {
    data[0] = 0;
    let mut x = 137;
    for i in 1..data.len() / 8 {
        if i % 4096 == 0 && c.check().is_err() {
            return;
        }
        x = next(x);
        let j = 8 * (x as usize % i);
        data[i * 8] = data[j];
        data[j] = (i * 8) as u64;
    }
}
fn work(data: &mut [u64], c: &Control, op: &str, block: usize) {
    let mut x = 431;
    let mut sum = 0u64;
    let n = match op {
        "Copy" => data.len() / 2,
        "Pointer chasing" => data.len() / 8,
        _ => data.len(),
    };
    for i in (0..n).step_by(block) {
        if c.check().is_err() {
            return;
        }
        let end = (i + block).min(n);
        match op {
            "Read" => {
                for v in &data[i..end] {
                    sum = sum.wrapping_add(*v)
                }
            }
            "Write" => {
                for (j, v) in data[i..end].iter_mut().enumerate() {
                    *v = (i + j) as u64 ^ x
                }
            }
            "Copy" => data.copy_within(i..end, n + i),
            "Random" => {
                for _ in i..end {
                    x = next(x);
                    sum = sum.wrapping_add(data[x as usize % n])
                }
            }
            "Pointer chasing" => {
                for _ in i..end {
                    sum = data[sum as usize % data.len()]
                }
            }
            _ => unreachable!(),
        }
    }
    black_box((sum, data));
}
fn parallel(data: &mut [u64], n: usize, f: impl Fn(&mut [u64]) + Sync) -> Duration {
    let ready = Barrier::new(n + 1);
    let go = Barrier::new(n + 1);
    let done = Barrier::new(n + 1);
    let width = data.len() / n;
    std::thread::scope(|s| {
        for part in data.chunks_exact_mut(width) {
            s.spawn(|| {
                ready.wait();
                go.wait();
                f(part);
                done.wait();
            });
        }
        ready.wait();
        let start = Instant::now();
        go.wait();
        done.wait();
        start.elapsed()
    })
}
pub fn run(data: &mut [u64], r: &mut Report, c: &Control, mut update: impl FnMut(&mut Report)) {
    for (i, v) in data.iter_mut().enumerate() {
        if i % 8192 == 0 && c.check().is_err() {
            return;
        }
        *v = i as u64 + 1;
    }
    let count = r.config.threads;
    let rounds = r.config.rounds;
    let block = r.config.block_kib * 128;
    let sets = if count == 1 { 1 } else { 2 };
    r.steps = 5 * sets;
    for &n in &[1, count][..sets] {
        let len = data.len() / (8 * n) * (8 * n);
        let buf = &mut data[..len];
        for op in ["Read", "Write", "Copy", "Random", "Pointer chasing"] {
            r.current = op.into();
            update(r);
            let latency = op == "Pointer chasing";
            if latency {
                parallel(buf, n, |b| cycle(b, c));
            }
            let mut times = Vec::with_capacity(rounds);
            for i in 0..=rounds {
                if c.check().is_err() {
                    return;
                }
                let d = parallel(buf, n, |b| work(b, c, op, block));
                if c.check().is_err() {
                    return;
                }
                if i != 0 {
                    times.push(d)
                }
            }
            times.sort_unstable();
            let ns = times[rounds / 2].as_nanos().max(1) as f64;
            r.results.push(Measurement {
                operation: op.into(),
                threads: n,
                ns: if latency {
                    ns / (len / 8 / n) as f64
                } else {
                    0.
                },
                gbs: if latency {
                    0.
                } else {
                    (len * if op == "Copy" { 4 } else { 8 }) as f64 / ns
                },
                cache_risk: r.memory.cache == 0 || ((len * 8) as u64) < 4 * r.memory.cache,
            });
            r.done += 1;
            update(r);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn single_cycle() {
        let mut buf = vec![0; 4096];
        cycle(&mut buf, &Control::default());
        let mut pos = 0;
        for i in 1..=512 {
            pos = buf[pos] as usize;
            assert_eq!(pos % 8, 0);
            assert_eq!(pos == 0, i == 512);
        }
    }
    #[test]
    fn two_sets() {
        let mut report = Report::default();
        report.config.threads = 2;
        report.config.rounds = 1;
        run(
            &mut vec![0; 16 * crate::MIB / 8],
            &mut report,
            &Control::default(),
            |_| {},
        );
        assert_eq!(report.done, 10);
        for (i, v) in report.results.iter().enumerate() {
            assert_eq!(v.threads, 1 + i / 5);
            assert!(if i % 5 == 4 { v.ns > 0. } else { v.gbs > 0. });
        }
    }
}
