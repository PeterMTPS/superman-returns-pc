//! The port's own layer. The recompiled game and the ReXGlue runtime are C++, and call this crate
//! through the C functions below (declared in `src/port.h`).

mod frame_rate;
mod frame_stats;
mod gpu;
mod mixer;
mod pacing;
mod settings;
mod win;

use std::ffi::{c_char, c_void};
use std::sync::atomic::{AtomicU8, Ordering};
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

static FPS: AtomicU8 = AtomicU8::new(30);

/// The frame rate that `sr_set_thread_rates` gives to the game.
#[no_mangle]
pub extern "C" fn sr_set_frame_rate(fps: u8) {
    FPS.store(fps, Ordering::Relaxed);
}

/// Changes the table with the rates of the game threads, before the game starts them. Returns false
/// when the table is not the expected one.
///
/// # Safety
/// `table` must have 12 writable bytes.
#[no_mangle]
pub unsafe extern "C" fn sr_set_thread_rates(table: *mut u8) -> bool {
    let table = &mut *table.cast::<[u8; frame_rate::TABLE_LEN]>();
    frame_rate::set(table, FPS.load(Ordering::Relaxed))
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
