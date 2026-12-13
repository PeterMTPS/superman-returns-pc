//! The port's own layer. The recompiled game and the ReXGlue runtime are C++, and call this crate
//! through the C functions below (declared in `src/port.h`).

mod driver_patch;
mod frame_stats;
mod gpu;
mod settings;
mod win;

use std::ffi::{c_char, c_void};

/// Receives one default setting as UTF-8 text, not null terminated.
pub type SettingSink = extern "C" fn(
    user: *mut c_void,
    name: *const c_char,
    name_len: usize,
    value: *const c_char,
    value_len: usize,
);

/// Passes every default setting of the port to `sink`. The player's config file and command line
/// override them.
#[no_mangle]
pub extern "C" fn sr_default_settings(sink: SettingSink, user: *mut c_void) {
    for (name, value) in settings::defaults(gpu::detect(), settings::find_game_root()) {
        sink(user, name.as_ptr().cast(), name.len(), value.as_ptr().cast(), value.len());
    }
}

/// Fixes the Direct3D 12 driver in memory. Call after the driver is loaded and before the game
/// starts. Returns 0 when fixed, 1 when the driver is not loaded, 2 when it has no known defect.
#[no_mangle]
pub extern "C" fn sr_patch_graphics_driver() -> i32 {
    driver_patch::fix_depth_only_shader() as i32
}

/// Counts one frame presented by the game. Returns the frame rate in hundredths once per interval,
/// and 0 in between.
#[no_mangle]
pub extern "C" fn sr_frame_presented() -> u32 {
    frame_stats::tick()
}
