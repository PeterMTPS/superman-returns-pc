//! The few Win32 calls the port needs.
#![allow(non_snake_case)]

use std::ffi::c_void;

pub const PAGE_READWRITE: u32 = 0x04;
pub const DXGI_ADAPTER_FLAG_SOFTWARE: u32 = 2;

#[repr(C)]
pub struct Guid(pub u32, pub u16, pub u16, pub [u8; 8]);

pub const IID_IDXGI_FACTORY1: Guid =
    Guid(0x770aae78, 0xf26f, 0x4dba, [0xa8, 0x29, 0x25, 0x3c, 0x83, 0xd1, 0xb3, 0x87]);

#[repr(C)]
pub struct DxgiAdapterDesc1 {
    pub description: [u16; 128],
    pub vendor_id: u32,
    pub device_id: u32,
    pub subsystem_id: u32,
    pub revision: u32,
    pub dedicated_video_memory: usize,
    pub dedicated_system_memory: usize,
    pub shared_system_memory: usize,
    pub luid: [u32; 2],
    pub flags: u32,
}

#[link(name = "kernel32")]
extern "system" {
    pub fn GetModuleHandleW(name: *const u16) -> *mut u8;
    pub fn VirtualProtect(address: *mut c_void, size: usize, new: u32, old: *mut u32) -> i32;
}

#[link(name = "dxgi")]
extern "system" {
    pub fn CreateDXGIFactory1(iid: *const Guid, out: *mut *mut c_void) -> i32;
}

pub fn wide(text: &str) -> Vec<u16> {
    text.encode_utf16().chain(Some(0)).collect()
}
