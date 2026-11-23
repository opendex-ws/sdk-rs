//! Clock abstraction. The core session is synchronous and drives timers from
//! `advance_time`; production callers can use [`SystemClock`] and a scheduler, while
//! tests use [`ManualClock`].

use std::cell::Cell;
use std::time::Instant;

pub trait Clock {
    /// Current virtual time in milliseconds.
    fn now_ms(&self) -> u64;

    /// Advance a manual clock. `SystemClock` ignores this and returns wall time.
    /// `RealtimeSession::advance_time` fires timers whenever the returned value
    /// reaches their deadline, so a production scheduler can call it with `0`.
    fn advance_ms(&self, ms: u64) -> u64 {
        let _ = ms;
        self.now_ms()
    }
}

/// Deterministic clock used by conformance fixtures and tests. Starts at `0`.
#[derive(Debug, Default)]
pub struct ManualClock {
    now: Cell<u64>,
}

impl ManualClock {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn advance(&self, ms: u64) -> u64 {
        let next = self.now.get().saturating_add(ms);
        self.now.set(next);
        next
    }
}

impl Clock for ManualClock {
    fn now_ms(&self) -> u64 {
        self.now.get()
    }

    fn advance_ms(&self, ms: u64) -> u64 {
        self.advance(ms)
    }
}

/// Wall-clock implementation starting at the moment of construction.
#[derive(Debug)]
pub struct SystemClock {
    origin: Instant,
}

impl SystemClock {
    pub fn new() -> Self {
        Self {
            origin: Instant::now(),
        }
    }
}

impl Default for SystemClock {
    fn default() -> Self {
        Self::new()
    }
}

impl Clock for SystemClock {
    fn now_ms(&self) -> u64 {
        self.origin.elapsed().as_millis() as u64
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn manual_clock_advances() {
        let clock = ManualClock::new();
        assert_eq!(clock.now_ms(), 0);
        assert_eq!(clock.advance(250), 250);
        assert_eq!(clock.now_ms(), 250);
    }
}
