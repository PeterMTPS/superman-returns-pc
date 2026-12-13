//! Frame rate of the game, measured at its own present call.

use std::sync::Mutex;
use std::time::{Duration, Instant};

const INTERVAL: Duration = Duration::from_secs(2);

struct Counter {
    since: Instant,
    frames: u32,
}

impl Counter {
    fn tick(&mut self, now: Instant) -> u32 {
        self.frames += 1;
        let elapsed = now - self.since;
        if elapsed < INTERVAL {
            return 0;
        }
        let fps = (self.frames as f64 * 100.0 / elapsed.as_secs_f64()).round() as u32;
        *self = Counter { since: now, frames: 0 };
        fps
    }
}

static COUNTER: Mutex<Option<Counter>> = Mutex::new(None);

pub fn tick() -> u32 {
    let now = Instant::now();
    let mut counter = COUNTER.lock().unwrap_or_else(|e| e.into_inner());
    counter.get_or_insert(Counter { since: now, frames: 0 }).tick(now)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reports_the_rate_once_per_interval() {
        let start = Instant::now();
        let mut counter = Counter { since: start, frames: 0 };
        let reports: Vec<u32> =
            (1..=60).map(|i| counter.tick(start + Duration::from_millis(i * 50))).collect();
        assert_eq!(reports.iter().filter(|&&r| r != 0).count(), 1);
        assert_eq!(reports[39], 2000);
    }
}
