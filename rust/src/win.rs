//! The few Win32 calls the port needs.
#![allow(non_snake_case)]

use std::ffi::c_void;

pub const PAGE_READWRITE: u32 = 0x04;
pub const DISPLAY_DEVICE_MIRRORING_DRIVER: u32 = 0x8;

#[repr(C)]
pub struct DisplayDeviceW {
    pub cb: u32,
    pub device_name: [u16; 32],
    pub device_string: [u16; 128],
    pub state_flags: u32,
    pub device_id: [u16; 128],
    pub device_key: [u16; 128],
}

#[link(name = "kernel32")]
extern "system" {
    pub fn GetModuleHandleW(name: *const u16) -> *mut u8;
    pub fn VirtualProtect(address: *mut c_void, size: usize, new: u32, old: *mut u32) -> i32;
}

#[link(name = "user32")]
extern "system" {
    pub fn EnumDisplayDevicesW(
        device: *const u16,
        index: u32,
        out: *mut DisplayDeviceW,
        flags: u32,
    ) -> i32;
}

pub fn wide(text: &str) -> Vec<u16> {
    text.encode_utf16().chain(Some(0)).collect()
}

pub fn narrow(text: &[u16]) -> String {
    let end = text.iter().position(|&c| c == 0).unwrap_or(text.len());
    String::from_utf16_lossy(&text[..end])
}
