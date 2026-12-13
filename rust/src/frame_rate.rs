//! The frame rate of the game.
//!
//! The game reads the rate of its core, render, simulation and sound threads from a table of three
//! presets, with one byte per thread, in Hz. Core and sound already run at 60. The systems advance by
//! the time that really passed, so a higher rate does not make the game faster.

pub const TABLE_LEN: usize = 12;
const THREADS: usize = 4;
const RENDER: usize = 1;
const SIMULATION: usize = 2;
const ORIGINAL: [u8; TABLE_LEN] = [60, 30, 30, 60, 60, 30, 30, 60, 60, 30, 30, 60];

/// Returns false, without a change, when `table` is not the one of the game.
pub fn set(table: &mut [u8; TABLE_LEN], fps: u8) -> bool {
    if *table != ORIGINAL {
        return false;
    }
    for preset in table.chunks_exact_mut(THREADS) {
        preset[RENDER] = fps;
        preset[SIMULATION] = fps;
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn changes_only_the_render_and_simulation_threads() {
        let mut table = ORIGINAL;
        assert!(set(&mut table, 60));
        assert_eq!(table, [60; TABLE_LEN]);
        table = ORIGINAL;
        assert!(set(&mut table, 45));
        assert_eq!(table, [60, 45, 45, 60, 60, 45, 45, 60, 60, 45, 45, 60]);
    }

    #[test]
    fn the_original_rate_changes_nothing() {
        let mut table = ORIGINAL;
        assert!(set(&mut table, 30));
        assert_eq!(table, ORIGINAL);
    }

    #[test]
    fn leaves_an_unknown_table_alone() {
        let mut table = [7; TABLE_LEN];
        assert!(!set(&mut table, 60));
        assert_eq!(table, [7; TABLE_LEN]);
    }
}
