#![no_main]
#![no_std]

//! A small integration probe, not a whole-machine RAM test.
//! Stays in Boot Services and touches only an allocation it owns.

use core::time::Duration;
use ramzes_core::{Algorithm, Error, Host, Mismatch, Step};
use uefi::{
    boot::{self, AllocateType, MemoryType},
    prelude::*,
    println,
    proto::console::text::{Key, ScanCode},
    system,
};

const MIB: usize = 4;
const BYTES: usize = MIB << 20;
const PAGES: usize = BYTES / 4096;
const TICK: Duration = Duration::from_millis(25);

#[derive(Default)]
struct Firmware {
    first: Option<Mismatch>,
    checks: usize,
    polls: usize,
}
fn escape() -> bool {
    system::with_stdin(|input| matches!(input.read_key(), Ok(Some(Key::Special(ScanCode::ESCAPE)))))
}
impl Host for Firmware {
    fn cancelled(&mut self) -> bool {
        // Avoid a firmware call on every chunk while scanning memory.
        self.polls += 1;
        self.first.is_some() || (self.polls.is_multiple_of(32) && escape())
    }
    fn mismatch(&mut self, f: Mismatch) {
        self.first.get_or_insert(f);
    }
    fn verified(&mut self) {
        self.checks += 1
    }
    fn wait(&mut self, mut duration: Duration) -> Result<(), Error> {
        while !duration.is_zero() {
            if escape() {
                return Err(Error::Cancelled);
            }
            let pause = duration.min(TICK);
            boot::stall(pause);
            duration -= pause;
        }
        Ok(())
    }
}
fn test(data: &mut [u64]) -> Status {
    let mut host = Firmware::default();
    for (i, &algorithm) in Algorithm::ALL.iter().enumerate() {
        println!(
            "{:02} / {}   {}",
            i + 1,
            Algorithm::ALL.len(),
            algorithm.name()
        );
        if escape() {
            return Status::ABORTED;
        }
        let step = Step {
            algorithm,
            base_words: 0,
            pass: 1,
            fade: Duration::from_secs(1),
        };
        let before = host.checks;
        let result = step.run(data, &mut host);
        if let Some(f) = host.first {
            println!("MISMATCH at buffer byte +{}", f.offset);
            println!("Expected {:016X}   Read {:016X}", f.expected, f.actual);
            println!("XOR {:016X}", f.expected ^ f.actual);
            return Status::DEVICE_ERROR;
        }
        if result == Err(Error::Cancelled) {
            return Status::ABORTED;
        }
        if result.is_err() || host.checks - before != algorithm.checks() {
            return Status::PROTOCOL_ERROR;
        }
    }
    println!(
        "Completed {} algorithms, {} verifications.",
        Algorithm::ALL.len(),
        host.checks
    );
    Status::SUCCESS
}
fn probe() -> Status {
    let ptr = match boot::allocate_pages(AllocateType::AnyPages, MemoryType::LOADER_DATA, PAGES) {
        Ok(ptr) => ptr,
        Err(e) => return e.status(),
    };
    let status = {
        // SAFETY: AllocatePages returned this many exclusive, writable 4 KiB
        // pages. Initialize them before creating the only u64 slice.
        let words = unsafe {
            ptr.as_ptr().write_bytes(0, BYTES);
            core::slice::from_raw_parts_mut(ptr.as_ptr().cast::<u64>(), BYTES / 8)
        };
        test(words)
    };
    // SAFETY: boot services are still active and all references have expired.
    if let Err(e) = unsafe { boot::free_pages(ptr, PAGES) } {
        return e.status();
    }
    status
}
#[entry]
fn main() -> Status {
    if let Err(e) = uefi::helpers::init() {
        return e.status();
    }
    println!(
        "RAMzes {}  |  UEFI x64  |  Integration probe",
        env!("CARGO_PKG_VERSION")
    );
    println!(
        "Only {} MiB allocated by firmware. Not a full memory test.",
        MIB
    );
    println!("One pass. Bit Fade: 2 x 1 s. Esc cancels.");
    let status = probe();
    match status {
        Status::SUCCESS => println!("PASS: no mismatches in the {} MiB test buffer.", MIB),
        Status::ABORTED => println!("CANCELLED: test incomplete."),
        _ => println!("FAILED: {:?}", status),
    }
    println!("Returning to firmware in 15 seconds. Press Esc to return now.");
    for _ in 0..600 {
        if escape() {
            break;
        }
        boot::stall(TICK);
    }
    status
}
