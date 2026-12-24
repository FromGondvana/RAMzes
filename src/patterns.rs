//! Desktop and CLI adapter. Scheduling, reports and timekeeping stay on the host.
use crate::{Control, Fault};
use chrono::Utc;
use ramzes_core::{Error, Host, Mismatch};
use std::time::{Duration, Instant};

pub(crate) struct DesktopHost<'a> {
    pub control: &'a Control,
    pub start: Instant,
}
impl Host for DesktopHost<'_> {
    fn cancelled(&mut self) -> bool {
        self.control.check().is_err()
    }
    fn verified(&mut self) {
        self.control.verified()
    }
    fn wait(&mut self, duration: Duration) -> Result<(), Error> {
        self.control
            .wait(self.start, duration)
            .map_err(|_| Error::Cancelled)
    }
    fn mismatch(&mut self, f: Mismatch) {
        self.control.record(Fault {
            algorithm: f.algorithm.name().into(),
            pass: f.pass,
            offset: f.offset,
            expected: format!("0x{:016X}", f.expected),
            actual: format!("0x{:016X}", f.actual),
            at: Utc::now(),
            changes: Some(crate::diagnostics::Changes::new(f.expected, f.actual)),
            rereads: Some(f.rereads.map(|v| format!("0x{v:016X}"))),
        });
    }
}
