//! Gives idle CPU cores back.
//!
//! On the console each game thread has a hardware thread for itself, so the game waits by asking
//! again and again: is it time for my next tick, has the GPU caught up, is the game over. On a PC
//! that keeps five cores at 100%, takes time from the thread that feeds the GPU, and in a laptop
//! takes power and cooling from the graphics card.

use std::cell::RefCell;
use std::time::{Duration, Instant};

/// The game clock has steps of 1 ms, so a thread that naps this long does not miss a tick.
/// `thread::sleep` uses a high resolution timer on Windows 10 1803 and later.
const NAP: Duration = Duration::from_micros(500);

/// Most waits for the GPU end sooner than a nap would, so poll this long first.
const GPU_SPIN: Duration = Duration::from_micros(100);
/// Polls further apart than this belong to different waits.
const GPU_WAIT_GAP: Duration = Duration::from_micros(50);

pub fn nap() {
    std::thread::sleep(NAP);
}

#[derive(Default)]
struct GpuWait(Option<(Instant, Instant)>);

impl GpuWait {
    /// One poll at `now`. True when the wait is long enough to nap.
    fn poll(&mut self, now: Instant) -> bool {
        let since = match self.0 {
            Some((since, last)) if now - last <= GPU_WAIT_GAP => since,
            _ => now,
        };
        self.0 = Some((since, now));
        now - since >= GPU_SPIN
    }

    /// The thread napped until `now`, and the next poll still belongs to the same wait.
    fn napped(&mut self, now: Instant) {
        if let Some((_, last)) = &mut self.0 {
            *last = now;
        }
    }
}

/// Call for each poll of a wait for the GPU.
pub fn gpu_poll() {
    thread_local!(static WAIT: RefCell<GpuWait> = RefCell::default());
    WAIT.with_borrow_mut(|wait| {
        if wait.poll(Instant::now()) {
            nap();
            wait.napped(Instant::now());
        } else {
            std::hint::spin_loop();
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    const US: Duration = Duration::from_micros(1);

    #[test]
    fn a_short_wait_never_naps() {
        let (mut wait, start) = (GpuWait::default(), Instant::now());
        assert!((0..100).all(|i| !wait.poll(start + US * i)));
    }

    #[test]
    fn a_long_wait_naps_until_it_ends() {
        let (mut wait, start) = (GpuWait::default(), Instant::now());
        for i in 0..100 {
            wait.poll(start + US * i);
        }
        assert!(wait.poll(start + US * 100));
        wait.napped(start + US * 700);
        assert!(wait.poll(start + US * 701));
    }

    #[test]
    fn the_next_wait_starts_by_polling() {
        let (mut wait, start) = (GpuWait::default(), Instant::now());
        for i in 0..=100 {
            wait.poll(start + US * i);
        }
        assert!(!wait.poll(start + US * 5000));
    }

    #[test]
    fn a_nap_is_shorter_than_two_steps_of_the_game_clock() {
        // The best of several, because another process can delay any one of them.
        let best = (0..20).map(|_| {
            let start = Instant::now();
            nap();
            start.elapsed()
        });
        let best = best.min().unwrap();
        assert!(best >= NAP && best < Duration::from_millis(2), "{best:?}");
    }
}
