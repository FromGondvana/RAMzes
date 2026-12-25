#![no_main]
#![no_std]

//! A small integration probe, not a whole-machine RAM test.
//! Stays in Boot Services and touches only an allocation it owns.

extern crate alloc;
mod graphics;
mod ui;
use core::time::Duration;
use graphics::Screen;
use ramzes_core::{Algorithm, Error, Host, Mismatch, Step};
use uefi::{
    boot::{self, AllocateType, MemoryType},
    prelude::*,
    println,
    proto::console::text::{Key, ScanCode},
    system,
};
use ui::Language;

const MIB: usize = 4;
const BYTES: usize = MIB << 20;
const PAGES: usize = BYTES / 4096;
const TICK: Duration = Duration::from_millis(25);

#[derive(Clone, Copy, PartialEq, Eq)]
enum Mode {
    Quick,
    Standard,
    Extended,
}
impl Mode {
    const ALL: [Self; 3] = [Self::Quick, Self::Standard, Self::Extended];
    fn count(self) -> usize {
        match self {
            Self::Quick => 2,
            Self::Standard => 6,
            Self::Extended => Algorithm::ALL.len(),
        }
    }
    fn passes(self) -> usize {
        if self == Self::Extended { 3 } else { 1 }
    }
    fn steps(self) -> usize {
        self.passes() * self.count()
    }
    fn checks(self) -> usize {
        Algorithm::ALL[..self.count()]
            .iter()
            .map(|a| a.checks())
            .sum::<usize>()
            * self.passes()
    }
}

#[derive(Default)]
struct Firmware {
    first: Option<Mismatch>,
    checks: usize,
    done: usize,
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
struct App {
    screen: Option<Screen>,
    language: Language,
    mode: Mode,
}
fn wait_key() -> uefi::Result<Key> {
    system::with_stdin(|input| {
        loop {
            if let Some(key) = input.read_key()? {
                return Ok(key);
            }
            if let Some(event) = input.wait_for_key_event() {
                boot::wait_for_event(&mut [event]).discard_errdata()?;
            } else {
                boot::stall(TICK);
            }
        }
    })
}
impl App {
    fn text_mode(&mut self) {
        self.screen = None;
        system::with_stdout(|o| {
            let _ = o.clear();
        });
        println!("RAMzes {} | UEFI x64 | Text", env!("CARGO_PKG_VERSION"));
    }
    fn menu(&mut self) -> uefi::Result<bool> {
        loop {
            if self
                .screen
                .as_mut()
                .is_some_and(|s| !s.menu(self.language, self.mode))
            {
                self.text_mode();
            }
            if self.screen.is_none() {
                println!("Only {} MiB. Not a full memory test.", MIB);
                println!("1 Quick   2 Thorough   3 Extended   Enter Run   Esc Exit");
                println!(
                    "Selected: {} algorithms x {} pass(es). Bit Fade: 2 x 1 s.",
                    self.mode.count(),
                    self.mode.passes()
                );
            }
            match wait_key()? {
                Key::Special(ScanCode::ESCAPE) => return Ok(false),
                Key::Special(ScanCode::UP | ScanCode::LEFT) => {
                    self.mode = Mode::ALL[(self.mode as usize + 2) % 3]
                }
                Key::Special(ScanCode::DOWN | ScanCode::RIGHT) => {
                    self.mode = Mode::ALL[(self.mode as usize + 1) % 3]
                }
                Key::Printable(c) => match char::from(c).to_ascii_lowercase() {
                    '\r' | '\n' => return Ok(true),
                    '1'..='3' => self.mode = Mode::ALL[char::from(c) as usize - '1' as usize],
                    'l' if self.screen.is_some() => self.language.0 = !self.language.0,
                    't' if self.screen.is_some() => self.text_mode(),
                    _ => continue,
                },
                _ => continue,
            }
        }
    }
    fn show(&mut self, f: &Firmware, status: Option<Status>) {
        if self
            .screen
            .as_mut()
            .is_some_and(|s| !s.run_view(self.language, self.mode, f, status))
        {
            self.text_mode();
            if let Some(status) = status {
                print_result(f, status);
            }
        }
    }
    fn test(&mut self, data: &mut [u64], host: &mut Firmware) -> Status {
        for i in 0..self.mode.steps() {
            let algorithm = Algorithm::ALL[i % self.mode.count()];
            let pass = i / self.mode.count() + 1;
            if self.screen.is_none() || algorithm == Algorithm::BitFade {
                println!(
                    "{:02} / {}   {}",
                    i + 1,
                    self.mode.steps(),
                    algorithm.name()
                );
            }
            self.show(host, None);
            if escape() {
                return Status::ABORTED;
            }
            let step = Step {
                algorithm,
                base_words: 0,
                pass,
                fade: Duration::from_secs(1),
            };
            let before = host.checks;
            let result = step.run(data, host);
            if host.first.is_some() {
                return Status::DEVICE_ERROR;
            }
            if result == Err(Error::Cancelled) {
                return Status::ABORTED;
            }
            if result.is_err() || host.checks - before != algorithm.checks() {
                return Status::PROTOCOL_ERROR;
            }
            host.done += 1;
        }
        Status::SUCCESS
    }
    fn probe(&mut self, host: &mut Firmware) -> Status {
        let ptr = match boot::allocate_pages(AllocateType::AnyPages, MemoryType::LOADER_DATA, PAGES)
        {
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
            self.test(words, host)
        };
        // SAFETY: boot services are still active and all references have expired.
        if let Err(e) = unsafe { boot::free_pages(ptr, PAGES) } {
            return e.status();
        }
        status
    }
}

fn print_result(f: &Firmware, status: Status) {
    if let Some(err) = f.first {
        println!(
            "MISMATCH {} pass {} at buffer byte +{}",
            err.algorithm.name(),
            err.pass,
            err.offset
        );
        println!("Expected {:016X}   Read {:016X}", err.expected, err.actual);
        let mask = err.expected ^ err.actual;
        println!("XOR {mask:016X}");
        if mask.is_power_of_two() {
            let bit = mask.trailing_zeros();
            let before = (err.expected >> bit) & 1;
            println!("Bit {bit}: {before} -> {}", before ^ 1);
        }
    }
    println!("Completed {} steps, {} verifications.", f.done, f.checks);
    match status {
        Status::SUCCESS => println!("PASS: no mismatches in the {} MiB test buffer.", MIB),
        Status::ABORTED => println!("CANCELLED: test incomplete."),
        _ => println!("FAILED: {:?}", status),
    }
    println!("Enter: menu   Esc: return to firmware");
}
#[entry]
fn main() -> Status {
    if let Err(e) = uefi::helpers::init() {
        return e.status();
    }
    // The setup and result views wait for user input, possibly for minutes.
    let _ = boot::set_watchdog_timer(0, 0x10000, None);
    println!(
        "RAMzes {} | Boot Probe | {} MiB",
        env!("CARGO_PKG_VERSION"),
        MIB
    );
    let mut app = App {
        screen: Screen::new(),
        mode: Mode::Standard,
        language: Language(false),
    };
    if app.screen.is_some() {
        println!("Hybrid GOP ready");
    }
    loop {
        match app.menu() {
            Ok(true) => (),
            Ok(false) => return Status::SUCCESS,
            Err(e) => return e.status(),
        }
        let mut host = Firmware::default();
        println!(
            "Starting {} steps on {} MiB. Esc cancels.",
            app.mode.steps(),
            MIB
        );
        let status = app.probe(&mut host);
        print_result(&host, status);
        loop {
            app.show(&host, Some(status));
            let key = match wait_key() {
                Ok(key) => key,
                Err(e) => return e.status(),
            };
            match key {
                Key::Special(ScanCode::ESCAPE) => return status,
                Key::Printable(c) => match char::from(c).to_ascii_lowercase() {
                    '\r' | '\n' => break,
                    'l' if app.screen.is_some() => app.language.0 = !app.language.0,
                    _ => continue,
                },
                _ => continue,
            }
        }
    }
}
