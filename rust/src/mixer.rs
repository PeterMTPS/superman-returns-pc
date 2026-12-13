//! Keeps the game's audio mixer from waiting forever.
//!
//! The mixer (`sub_826592F0`) polls the XMA decoder until a stream has enough samples, with no time
//! limit. When a stream never gets them, the audio thread hangs, nothing empties the 1 MB sound
//! command queue, and the game writes past its end (`sub_8264CE48` has no bounds check) and crashes.
//!
//! A hook at the end of that loop asks this module what to do while a stream is short of samples.

use std::collections::HashMap;
use std::time::{Duration, Instant};

/// The decoder normally answers well under this time, so the mixer just polls.
const FIRST_KICK: Duration = Duration::from_micros(500);
const KICK_EVERY: Duration = Duration::from_millis(1);
const GIVE_UP: Duration = Duration::from_millis(10);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum Action {
    /// Poll the stream again.
    Retry = 0,
    /// Start the decoder again, then poll.
    Kick = 1,
    /// Start the decoder again and mix this pass without the stream.
    Skip = 2,
    /// `Skip` for the first time since the stream last delivered. Worth a line in the log.
    SkipFirst = 3,
}

struct Wait {
    since: Instant,
    last_kick: Option<Instant>,
}

#[derive(Default)]
pub struct Mixer {
    waits: HashMap<u32, Wait>,
    /// Streams that were skipped and have not delivered since. Waiting for each of them in every
    /// pass would make the mixer slower than real time.
    starved: HashMap<u32, u32>,
}

impl Mixer {
    /// `stream` got its samples. Returns how many passes went without it.
    pub fn delivered(&mut self, stream: u32) -> u32 {
        self.waits.remove(&stream);
        self.starved.remove(&stream).unwrap_or(0)
    }

    /// `stream` is short of samples.
    pub fn short(&mut self, stream: u32, now: Instant) -> Action {
        if let Some(passes) = self.starved.get_mut(&stream) {
            *passes += 1;
            return Action::Skip;
        }
        let wait = self.waits.entry(stream).or_insert(Wait { since: now, last_kick: None });
        let waited = now - wait.since;
        if waited >= GIVE_UP {
            self.waits.remove(&stream);
            self.starved.insert(stream, 1);
            return Action::SkipFirst;
        }
        let due = match wait.last_kick {
            None => waited >= FIRST_KICK,
            Some(at) => now - at >= KICK_EVERY,
        };
        if due {
            wait.last_kick = Some(now);
            Action::Kick
        } else {
            Action::Retry
        }
    }
}

/// One line with the fields of an XMA context that explain why it stopped.
pub fn describe(context: &[u8; 64]) -> String {
    let word = |i: usize| u32::from_be_bytes(context[i * 4..i * 4 + 4].try_into().unwrap());
    let bits = |i: usize, shift: u32, count: u32| (word(i) >> shift) & ((1 << count) - 1);
    format!(
        "in0 valid={} packets={} in1 valid={} packets={} current={} in_bits={} loops={} \
         out valid={} blocks={} read={} write={} subframes={} padding={} stereo={} error={}",
        bits(0, 20, 1),
        bits(0, 0, 12),
        bits(0, 21, 1),
        bits(1, 0, 12),
        bits(4, 31, 1),
        bits(2, 0, 26),
        bits(0, 12, 8),
        bits(1, 31, 1),
        bits(0, 22, 5),
        bits(9, 0, 5),
        bits(0, 27, 5),
        bits(1, 20, 4),
        bits(1, 24, 3),
        bits(1, 29, 1),
        bits(2, 26, 5),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    const A: u32 = 0x1000;
    const B: u32 = 0x2000;

    /// Polls every 100 us until the mixer may go on. Returns the time it took and the kicks.
    fn wait(mixer: &mut Mixer, stream: u32, start: Instant) -> (Duration, u32, Action) {
        let (mut t, mut kicks) = (Duration::ZERO, 0);
        loop {
            match mixer.short(stream, start + t) {
                Action::Retry => {}
                Action::Kick => kicks += 1,
                done => return (t, kicks, done),
            }
            t += Duration::from_micros(100);
            assert!(t < Duration::from_secs(1), "the mixer still waits forever");
        }
    }

    #[test]
    fn a_dead_stream_never_hangs_the_mixer() {
        let mut mixer = Mixer::default();
        let (took, kicks, action) = wait(&mut mixer, A, Instant::now());
        assert_eq!((took, action), (GIVE_UP, Action::SkipFirst));
        assert!(kicks >= 5);
    }

    #[test]
    fn a_starved_stream_costs_no_time_in_later_passes() {
        let mut mixer = Mixer::default();
        let now = Instant::now();
        wait(&mut mixer, A, now);
        assert_eq!(wait(&mut mixer, A, now), (Duration::ZERO, 0, Action::Skip));
        assert_eq!(mixer.delivered(A), 2);
        assert_eq!(mixer.short(A, now), Action::Retry);
    }

    #[test]
    fn streams_do_not_affect_each_other() {
        let mut mixer = Mixer::default();
        let now = Instant::now();
        wait(&mut mixer, A, now);
        assert_eq!(mixer.short(B, now), Action::Retry);
        assert_eq!(mixer.delivered(B), 0);
    }

    #[test]
    fn describes_a_context() {
        let mut raw = [0u8; 64];
        raw[0..4].copy_from_slice(&((3u32 << 27) | (24 << 22) | (1 << 20) | 8).to_be_bytes());
        raw[36..40].copy_from_slice(&5u32.to_be_bytes());
        let text = describe(&raw);
        assert!(text.starts_with("in0 valid=1 packets=8 in1 valid=0"), "{text}");
        assert!(text.contains("blocks=24 read=5 write=3"), "{text}");
    }
}
