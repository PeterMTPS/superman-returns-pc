//! Frame rate of the game, measured at its own present call.

use std::sync::Mutex;
use std::time::{Duration, Instant};

const INTERVAL: Duration = Duration::from_secs(2);

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Report {
    pub fps: f32,
    /// The longest time between two frames, which shows stutter that the average hides.
    pub worst_ms: f32,
}

struct Counter {
    since: Instant,
    last: Instant,
    worst: Duration,
    frames: u32,
}

impl Counter {
    fn new(now: Instant) -> Self {
        Counter { since: now, last: now, worst: Duration::ZERO, frames: 0 }
    }

    fn tick(&mut self, now: Instant) -> Option<Report> {
        self.frames += 1;
        self.worst = self.worst.max(now - self.last);
        self.last = now;
        let elapsed = now - self.since;
        if elapsed < INTERVAL {
            return None;
        }
        let report = Report {
            fps: self.frames as f32 / elapsed.as_secs_f32(),
            worst_ms: self.worst.as_secs_f32() * 1000.0,
        };
        *self = Counter::new(now);
        Some(report)
    }
}

static COUNTER: Mutex<Option<Counter>> = Mutex::new(None);

pub fn tick() -> Option<Report> {
    let now = Instant::now();
    let mut counter = COUNTER.lock().unwrap_or_else(|e| e.into_inner());
    counter.get_or_insert_with(|| Counter::new(now)).tick(now)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reports_the_rate_once_per_interval() {
        let start = Instant::now();
        let mut counter = Counter::new(start);
        let reports: Vec<_> =
            (1..=60).filter_map(|i| counter.tick(start + Duration::from_millis(i * 50))).collect();
        assert_eq!(reports, [Report { fps: 20.0, worst_ms: 50.0 }]);
    }

    #[test]
    fn shows_a_stutter_only_in_its_own_interval() {
        let start = Instant::now();
        let mut counter = Counter::new(start);
        assert_eq!(counter.tick(start + Duration::from_millis(1900)), None);
        assert_eq!(counter.tick(start + Duration::from_millis(2000)).unwrap().worst_ms, 1900.0);
        assert_eq!(counter.tick(start + Duration::from_millis(4000)).unwrap().worst_ms, 2000.0);
    }
}
