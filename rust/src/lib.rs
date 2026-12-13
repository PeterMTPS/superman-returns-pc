//! The port's own layer. The recompiled game and the ReXGlue runtime are C++, and call this crate
//! through the C functions below (declared in `src/port.h`).

mod driver_patch;
mod frame_stats;
mod gpu;
mod mixer;
mod pacing;
mod settings;
mod win;

use std::ffi::{c_char, c_void};
use std::sync::{LazyLock, Mutex};
use std::time::Instant;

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
    let adapters = gpu::adapters();
    for (name, value) in settings::defaults(gpu::nvidia(&adapters), settings::find_game_root()) {
        sink(user, name.as_ptr().cast(), name.len(), value.as_ptr().cast(), value.len());
    }
}

/// Fixes the Direct3D 12 driver in memory. Call after the driver is loaded and before the game
/// starts. Returns 0 when fixed, 1 when the driver is not loaded, 2 when it has no known defect.
#[no_mangle]
pub extern "C" fn sr_patch_graphics_driver() -> i32 {
    driver_patch::fix_depth_only_shader() as i32
}

/// Counts one frame presented by the game. Returns true once per interval, with `report` filled.
///
/// # Safety
/// `report` must be writable.
#[no_mangle]
pub unsafe extern "C" fn sr_frame_presented(report: *mut frame_stats::Report) -> bool {
    match frame_stats::tick() {
        Some(r) => {
            report.write(r);
            true
        }
        None => false,
    }
}

/// A game thread has nothing to do before the next step of the game clock.
#[no_mangle]
pub extern "C" fn sr_idle() {
    pacing::nap();
}

/// The render thread polls the GPU once more.
#[no_mangle]
pub extern "C" fn sr_gpu_poll() {
    pacing::gpu_poll();
}

static MIXER: LazyLock<Mutex<mixer::Mixer>> = LazyLock::new(Default::default);

/// `stream` is short of samples. Returns a `mixer::Action`.
#[no_mangle]
pub extern "C" fn sr_mixer_stream_short(stream: u32) -> i32 {
    let action = MIXER.lock().unwrap_or_else(|e| e.into_inner()).short(stream, Instant::now());
    if action == mixer::Action::Retry {
        std::thread::yield_now();
    }
    action as i32
}

/// `stream` got its samples. Returns how many mixer passes went without it.
#[no_mangle]
pub extern "C" fn sr_mixer_stream_delivered(stream: u32) -> u32 {
    MIXER.lock().unwrap_or_else(|e| e.into_inner()).delivered(stream)
}

/// Writes a description of an XMA context to `out`, without a null terminator. Returns its length.
///
/// # Safety
/// `context` must have 64 readable bytes and `out` must have `capacity` writable bytes.
#[no_mangle]
pub unsafe extern "C" fn sr_describe_xma_context(
    context: *const u8,
    out: *mut c_char,
    capacity: usize,
) -> usize {
    let text = mixer::describe(&*context.cast::<[u8; 64]>());
    let length = text.len().min(capacity);
    std::ptr::copy_nonoverlapping(text.as_ptr(), out.cast(), length);
    length
}
