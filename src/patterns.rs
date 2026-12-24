use crate::{Control, Fault};
use chrono::Utc;
use std::time::{Duration, Instant};

pub const NAMES: [&str; 10] = [
    "Address Pattern",
    "Checkerboard Pattern",
    "Random Data Pattern",
    "Moving Inversions",
    "Block Move",
    "Modulo Pattern",
    "Walking Ones",
    "Walking Zeros",
    "Bit Fade",
    "March C-",
];
pub const CHECKS: [usize; NAMES.len()] = [1, 2, 1, 1, 1, 20, 64, 64, 2, 5];

fn mix(x: u64) -> u64 {
    let x = x.wrapping_add(0x9e3779b97f4a7c15);
    let x = (x ^ (x >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
    let x = (x ^ (x >> 27)).wrapping_mul(0x94d049bb133111eb);
    x ^ (x >> 31)
}

// Each worker holds an exclusive slice for one step. Volatile access keeps
// the compiler from folding a load into the value we expected to find.
fn read(word: &u64) -> u64 {
    // SAFETY: the aligned word is initialized and exclusively owned by this worker.
    unsafe { std::ptr::read_volatile(word) }
}
fn write(word: &mut u64, value: u64) {
    // SAFETY: the mutable reference points to a live, aligned word.
    unsafe { std::ptr::write_volatile(word, value) }
}

pub(crate) struct Worker<'a> {
    pub control: &'a Control,
    pub base: usize,
    pub pass: usize,
    pub algorithm: usize,
    pub fade: Duration,
    pub start: Instant,
    #[cfg(test)]
    pub inject: bool,
}
impl Worker<'_> {
    fn before_read(&mut self, _data: &mut [u64]) {
        #[cfg(test)]
        if std::mem::take(&mut self.inject) {
            _data[10] ^= 1 << 42;
        }
    }
    fn check(&self, i: usize, expected: u64, word: &u64) -> Result<(), ()> {
        let actual = read(word);
        if expected != actual {
            // Keep the first observation. These are extra loads, not independent tests.
            let samples: [u64; 3] = std::array::from_fn(|_| read(word));
            self.control.record(Fault {
                algorithm: NAMES[self.algorithm].to_owned(),
                pass: self.pass,
                offset: (self.base + i) * 8,
                expected: format!("0x{expected:016X}"),
                actual: format!("0x{actual:016X}"),
                at: Utc::now(),
                changes: Some(crate::diagnostics::Changes::new(expected, actual)),
                rereads: Some(samples.map(|v| format!("0x{v:016X}"))),
            });
            self.control.check()?;
        }
        Ok(())
    }
    fn fill(&self, data: &mut [u64], pattern: impl Fn(usize) -> u64) -> Result<(), ()> {
        for (i, w) in data.iter_mut().enumerate() {
            if i % 8192 == 0 {
                self.control.check()?
            }
            write(w, pattern(i));
        }
        Ok(())
    }
    fn verify(&mut self, data: &mut [u64], pattern: impl Fn(usize) -> u64) -> Result<(), ()> {
        self.before_read(data);
        for (i, w) in data.iter().enumerate() {
            if i % 8192 == 0 {
                self.control.check()?
            }
            self.check(i, pattern(i), w)?;
        }
        self.control.verified();
        self.control.check()
    }
    fn round(&mut self, data: &mut [u64], pattern: impl Fn(usize) -> u64) -> Result<(), ()> {
        self.fill(data, &pattern)?;
        self.verify(data, pattern)
    }
    // Word-oriented March C- within this worker's logical address range.
    // 10 operations per word: w0, ↑(r0,w1), ↑(r1,w0), ↓(r0,w1), ↓(r1,w0), r0.
    fn march(&mut self, data: &mut [u64]) -> Result<(), ()> {
        self.fill(data, |_| 0)?;
        for reverse in [false, true] {
            for expected in [0, u64::MAX] {
                self.before_read(data);
                for step in 0..data.len() {
                    if step % 8192 == 0 {
                        self.control.check()?
                    }
                    let i = if reverse { data.len() - 1 - step } else { step };
                    self.check(i, expected, &data[i])?;
                    write(&mut data[i], !expected);
                }
                self.control.check()?;
                self.control.verified();
            }
        }
        self.verify(data, |_| 0)
    }
    pub fn run(&mut self, data: &mut [u64]) -> Result<(), ()> {
        let base = self.base;
        let pass = self.pass as u64;
        match self.algorithm {
            0 => self.round(data, |i| ((base + i) * 8) as u64)?,
            1 => {
                for k in 0..2 {
                    self.round(data, |i| {
                        if (base + i + k) % 2 == 0 {
                            0xaaaaaaaaaaaaaaaa
                        } else {
                            0x5555555555555555
                        }
                    })?
                }
            }
            2 => self.round(data, |i| mix((base + i) as u64 ^ (pass << 40)))?,
            3 => {
                self.fill(data, |_| 0)?;
                self.before_read(data);
                for (i, w) in data.iter_mut().enumerate() {
                    if i % 8192 == 0 {
                        self.control.check()?
                    }
                    self.check(i, 0, w)?;
                    write(w, !0);
                }
                for (i, w) in data.iter_mut().enumerate().rev() {
                    if i % 8192 == 0 {
                        self.control.check()?
                    }
                    self.check(i, !0, w)?;
                    write(w, 0);
                }
                self.verify(data, |_| 0)?;
            }
            4 => {
                self.fill(data, |i| mix((base + i) as u64))?;
                let n = data.len() / 2;
                for i in 0..n {
                    if i % 512 == 0 {
                        self.control.check()?
                    }
                    let v = read(&data[i]);
                    write(&mut data[n + i], v);
                }
                self.verify(data, |i| {
                    mix((base + if (n..2 * n).contains(&i) { i - n } else { i }) as u64)
                })?;
            }
            5 => {
                for k in 0..20 {
                    for i in (k..data.len()).step_by(20) {
                        if i % 8192 < 20 {
                            self.control.check()?
                        }
                        write(&mut data[i], !0)
                    }
                    for (i, w) in data.iter_mut().enumerate() {
                        if i % 8192 == 0 {
                            self.control.check()?
                        }
                        if i % 20 != k {
                            write(w, 0)
                        }
                    }
                    self.verify(data, |i| if i % 20 == k { !0 } else { 0 })?;
                }
            }
            6 | 7 => {
                let mask = if self.algorithm == 6 { 0 } else { u64::MAX };
                for b in 0..64 {
                    self.round(data, |_| mask ^ (1 << b))?
                }
            }
            8 => {
                for v in [0, u64::MAX] {
                    self.fill(data, |_| v)?;
                    self.control.wait(self.start, self.fade)?;
                    self.verify(data, |_| v)?;
                }
            }
            9 => self.march(data)?,
            _ => unreachable!(),
        }
        Ok(())
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn march_stops_after_first_mismatch() {
        let c = Control::default();
        c.stop_on_error
            .store(true, std::sync::atomic::Ordering::Relaxed);
        let mut worker = Worker {
            control: &c,
            algorithm: 9,
            base: 0,
            pass: 1,
            fade: Duration::ZERO,
            start: Instant::now(),
            inject: true,
        };
        let mut data = vec![42; 16385];
        assert!(worker.run(&mut data).is_err());
        assert_eq!(c.faults.lock().unwrap().len(), 1);
        assert_eq!(data[11], 0);
        assert_eq!(c.checks.load(std::sync::atomic::Ordering::Relaxed), 0);
    }
    #[test]
    fn patterns() {
        for (algorithm, checks) in CHECKS.into_iter().enumerate() {
            for inject in [false, true] {
                let c = Control::default();
                let mut worker = Worker {
                    control: &c,
                    base: 103,
                    pass: 2,
                    algorithm,
                    fade: Duration::from_millis(1),
                    start: Instant::now(),
                    inject,
                };
                let mut data = vec![0; 2051];
                worker.run(&mut data).unwrap();
                assert_eq!(c.checks.load(std::sync::atomic::Ordering::Relaxed), checks);
                let faults = c.faults.lock().unwrap();
                assert_eq!(faults.len(), usize::from(inject), "{}", NAMES[algorithm]);
                for f in faults.iter() {
                    assert_eq!(f.offset, 113 * 8);
                    assert!(f.rereads.as_ref().unwrap().iter().all(|v| v == &f.actual));
                    assert_eq!(f.changes.as_ref().unwrap().xor, "0x0000040000000000");
                    let parse = |s: &str| u64::from_str_radix(&s[2..], 16).unwrap();
                    assert_eq!(parse(&f.actual) ^ parse(&f.expected), 1 << 42);
                }
                drop(faults);
                c.stop();
                assert!(worker.run(&mut data).is_err());
            }
        }
    }
}
