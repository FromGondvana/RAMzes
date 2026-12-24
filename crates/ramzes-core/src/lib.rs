#![no_std]
//! RAMzes destructive, in-place checks for an exclusively owned slice.
//! The caller owns allocation, scheduling, clocks and fault storage.
//! All offsets refer to a logical buffer and are not physical addresses.

use core::time::Duration;

macro_rules! algorithms {
    ($($id:ident => ($name:literal,$checks:literal)),+ $(,)?) => {
        #[derive(Clone,Copy,Debug,Eq,PartialEq)]
        pub enum Algorithm { $($id),+ }
        impl Algorithm {
            pub const ALL: &'static [Self] = &[$(Self::$id),+];
            pub const fn name(self)->&'static str{match self {$(Self::$id=>$name),+}}
            pub const fn checks(self)->usize{match self {$(Self::$id=>$checks),+}}
        }
        pub const NAMES:[&str;Algorithm::ALL.len()]=[$($name),+];
        pub const CHECKS:[usize;Algorithm::ALL.len()]=[$($checks),+];
    }
}
algorithms! {
    Address => ("Address Pattern",1),
    Checkerboard => ("Checkerboard Pattern",2),
    Random => ("Random Data Pattern",1),
    Inversions => ("Moving Inversions",1),
    BlockMove => ("Block Move",1),
    Modulo => ("Modulo Pattern",20),
    WalkingOnes => ("Walking Ones",64),
    WalkingZeros => ("Walking Zeros",64),
    BitFade => ("Bit Fade",2),
    MarchC => ("March C-",5),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Mismatch {
    pub algorithm: Algorithm,
    pub pass: usize,
    /// Byte offset from the beginning of the entire logical buffer.
    pub offset: usize,
    pub expected: u64,
    pub actual: u64,
    pub rereads: [u64; 3],
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Error {
    Cancelled,
    InvalidRange,
}

/// A host may request cancellation, including from its mismatch handler.
/// The wait implementation must also handle cancellation during long pauses.
pub trait Host {
    fn cancelled(&mut self) -> bool;
    fn mismatch(&mut self, fault: Mismatch);
    fn verified(&mut self) {}
    fn wait(&mut self, duration: Duration) -> Result<(), Error>;
}

#[derive(Clone, Copy, Debug)]
pub struct Step {
    pub algorithm: Algorithm,
    /// Word index of the first word of the worker's slice.
    pub base_words: usize,
    pub pass: usize,
    /// Wait per pattern in Bit Fade.
    pub fade: Duration,
}
impl Step {
    /// Overwrites every word in the supplied slice. Only pass disposable buffers.
    /// A mismatch is delivered to Host even if the run continues successfully.
    pub fn run(self, data: &mut [u64], host: &mut impl Host) -> Result<(), Error> {
        Worker {
            step: self,
            host,
            #[cfg(test)]
            inject: false,
        }
        .run(data)
    }
}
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
    unsafe { core::ptr::read_volatile(word) }
}
fn write(word: &mut u64, value: u64) {
    // SAFETY: the mutable reference points to a live, aligned word.
    unsafe { core::ptr::write_volatile(word, value) }
}

struct Worker<'a, H> {
    step: Step,
    host: &'a mut H,
    #[cfg(test)]
    inject: bool,
}
impl<H: Host> Worker<'_, H> {
    fn poll(&mut self) -> Result<(), Error> {
        if self.host.cancelled() {
            Err(Error::Cancelled)
        } else {
            Ok(())
        }
    }
    fn before_read(&mut self, _data: &mut [u64]) {
        #[cfg(test)]
        if core::mem::take(&mut self.inject) {
            _data[10] ^= 1 << 42
        }
    }
    fn check(&mut self, i: usize, expected: u64, word: &u64) -> Result<(), Error> {
        let actual = read(word);
        if expected != actual {
            let rereads = core::array::from_fn(|_| read(word));
            self.host.mismatch(Mismatch {
                algorithm: self.step.algorithm,
                pass: self.step.pass,
                offset: (self.step.base_words + i) * 8,
                expected,
                actual,
                rereads,
            });
            self.poll()?;
        }
        Ok(())
    }
    fn fill(&mut self, data: &mut [u64], pattern: impl Fn(usize) -> u64) -> Result<(), Error> {
        for (i, w) in data.iter_mut().enumerate() {
            if i % 8192 == 0 {
                self.poll()?
            }
            write(w, pattern(i));
        }
        Ok(())
    }
    fn verify(&mut self, data: &mut [u64], pattern: impl Fn(usize) -> u64) -> Result<(), Error> {
        self.before_read(data);
        for (i, w) in data.iter().enumerate() {
            if i % 8192 == 0 {
                self.poll()?
            }
            self.check(i, pattern(i), w)?;
        }
        self.host.verified();
        self.poll()
    }
    fn round(&mut self, data: &mut [u64], pattern: impl Fn(usize) -> u64) -> Result<(), Error> {
        self.fill(data, &pattern)?;
        self.verify(data, pattern)
    }
    // Word-oriented March C- within this worker's logical address range.
    // 10 operations per word: w0, ↑(r0,w1), ↑(r1,w0), ↓(r0,w1), ↓(r1,w0), r0.
    fn march(&mut self, data: &mut [u64]) -> Result<(), Error> {
        self.fill(data, |_| 0)?;
        for reverse in [false, true] {
            for expected in [0, u64::MAX] {
                self.before_read(data);
                for step in 0..data.len() {
                    if step % 8192 == 0 {
                        self.poll()?
                    }
                    let i = if reverse { data.len() - 1 - step } else { step };
                    self.check(i, expected, &data[i])?;
                    write(&mut data[i], !expected);
                }
                self.poll()?;
                self.host.verified();
            }
        }
        self.verify(data, |_| 0)
    }
    fn run(&mut self, data: &mut [u64]) -> Result<(), Error> {
        use Algorithm::*;
        let base = self.step.base_words;
        if data.is_empty()
            || base
                .checked_add(data.len() - 1)
                .and_then(|i| i.checked_mul(8))
                .is_none()
        {
            return Err(Error::InvalidRange);
        }
        self.poll()?;
        let pass = self.step.pass as u64;
        match self.step.algorithm {
            Address => self.round(data, |i| ((base + i) * 8) as u64)?,
            Checkerboard => {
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
            Random => self.round(data, |i| mix((base + i) as u64 ^ (pass << 40)))?,
            Inversions => {
                self.fill(data, |_| 0)?;
                self.before_read(data);
                for (i, w) in data.iter_mut().enumerate() {
                    if i % 8192 == 0 {
                        self.poll()?
                    }
                    self.check(i, 0, w)?;
                    write(w, !0);
                }
                for (i, w) in data.iter_mut().enumerate().rev() {
                    if i % 8192 == 0 {
                        self.poll()?
                    }
                    self.check(i, !0, w)?;
                    write(w, 0);
                }
                self.verify(data, |_| 0)?;
            }
            BlockMove => {
                self.fill(data, |i| mix((base + i) as u64))?;
                let n = data.len() / 2;
                for i in 0..n {
                    if i % 512 == 0 {
                        self.poll()?
                    }
                    let v = read(&data[i]);
                    write(&mut data[n + i], v);
                }
                self.verify(data, |i| {
                    mix((base + if (n..2 * n).contains(&i) { i - n } else { i }) as u64)
                })?;
            }
            Modulo => {
                for k in 0..20 {
                    for i in (k..data.len()).step_by(20) {
                        if i % 8192 < 20 {
                            self.poll()?
                        }
                        write(&mut data[i], !0)
                    }
                    for (i, w) in data.iter_mut().enumerate() {
                        if i % 8192 == 0 {
                            self.poll()?
                        }
                        if i % 20 != k {
                            write(w, 0)
                        }
                    }
                    self.verify(data, |i| if i % 20 == k { !0 } else { 0 })?;
                }
            }
            WalkingOnes | WalkingZeros => {
                let mask = if self.step.algorithm == WalkingOnes {
                    0
                } else {
                    u64::MAX
                };
                for b in 0..64 {
                    self.round(data, |_| mask ^ (1 << b))?
                }
            }
            BitFade => {
                for v in [0, u64::MAX] {
                    self.fill(data, |_| v)?;
                    self.host.wait(self.step.fade)?;
                    self.verify(data, |_| v)?;
                }
            }
            MarchC => self.march(data)?,
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[derive(Default)]
    struct Capture {
        fault: Option<Mismatch>,
        checks: usize,
        waits: usize,
        stop: bool,
        stop_during_wait: bool,
        stop_on_error: bool,
    }
    impl Host for Capture {
        fn cancelled(&mut self) -> bool {
            self.stop
        }
        fn mismatch(&mut self, f: Mismatch) {
            assert!(
                self.fault.replace(f).is_none(),
                "unexpected additional mismatch"
            );
            self.stop = self.stop_on_error;
        }
        fn verified(&mut self) {
            self.checks += 1
        }
        fn wait(&mut self, duration: Duration) -> Result<(), Error> {
            assert_eq!(duration, Duration::from_secs(3));
            self.waits += 1;
            if self.stop_during_wait {
                Err(Error::Cancelled)
            } else {
                Ok(())
            }
        }
    }
    fn step(algorithm: Algorithm) -> Step {
        Step {
            algorithm,
            base_words: 103,
            pass: 2,
            fade: Duration::from_secs(3),
        }
    }

    #[test]
    fn patterns() {
        for (i, &algorithm) in Algorithm::ALL.iter().enumerate() {
            assert_eq!(algorithm.name(), NAMES[i]);
            for inject in [false, true] {
                let mut host = Capture::default();
                let mut data = [0; 2051];
                Worker {
                    host: &mut host,
                    step: step(algorithm),
                    inject,
                }
                .run(&mut data)
                .unwrap();
                assert_eq!(host.checks, CHECKS[i]);
                assert_eq!(
                    host.waits,
                    if algorithm == Algorithm::BitFade {
                        2
                    } else {
                        0
                    }
                );
                assert_eq!(host.fault.is_some(), inject, "{}", algorithm.name());
                if let Some(f) = host.fault {
                    assert_eq!((f.algorithm, f.pass, f.offset), (algorithm, 2, 904));
                    assert_eq!(f.expected ^ f.actual, 1 << 42);
                    assert_eq!(f.rereads, [f.actual; 3]);
                }
            }
        }
    }

    #[test]
    fn march_stops_before_overwriting_the_fault() {
        let mut host = Capture {
            stop_on_error: true,
            ..Default::default()
        };
        let mut data = [42; 16385];
        let result = Worker {
            step: step(Algorithm::MarchC),
            host: &mut host,
            inject: true,
        }
        .run(&mut data);
        assert_eq!(result, Err(Error::Cancelled));
        assert_eq!(data[10], 1 << 42);
        assert_eq!(data[11], 0);
        assert_eq!(host.checks, 0);
    }

    #[test]
    fn cancelled_before_start_or_during_fade() {
        for &a in Algorithm::ALL {
            let mut data = [42; 11];
            let mut host = Capture {
                stop: true,
                ..Default::default()
            };
            assert_eq!(step(a).run(&mut data, &mut host), Err(Error::Cancelled));
            assert_eq!(data, [42; 11]);
        }
        let mut host = Capture {
            stop_during_wait: true,
            ..Default::default()
        };
        assert_eq!(
            step(Algorithm::BitFade).run(&mut [0; 16], &mut host),
            Err(Error::Cancelled)
        );
        assert_eq!((host.waits, host.checks), (1, 0));
    }

    #[test]
    fn invalid_ranges_do_not_touch_memory() {
        let mut host = Capture::default();
        let mut s = step(Algorithm::Address);
        assert_eq!(s.run(&mut [], &mut host), Err(Error::InvalidRange));
        for base_words in [usize::MAX, usize::MAX / 8] {
            let mut data = [123, 456];
            s.base_words = base_words;
            assert_eq!(s.run(&mut data, &mut host), Err(Error::InvalidRange));
            assert_eq!(data, [123, 456]);
        }
    }

    #[test]
    fn small_slices_and_odd_tails() {
        for &a in Algorithm::ALL {
            for n in [1, 2, 19, 20, 21, 1025] {
                let mut data = [123; 1027];
                let mut host = Capture::default();
                step(a).run(&mut data[1..=n], &mut host).unwrap();
                assert_eq!((data[0], data[n + 1]), (123, 123));
                assert!(host.fault.is_none());
                assert_eq!(host.checks, a.checks());
            }
        }
    }
}
