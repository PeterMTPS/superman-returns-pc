//! Finds the graphics cards, to render on the NVIDIA one and to pick the defaults that suit it.

use crate::win;
use std::ffi::c_void;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Vendor {
    Nvidia,
    Other,
}

#[derive(Clone, Debug)]
pub struct Adapter {
    /// Position in the DXGI list, which is what `gpu.d3d12.adapter` takes.
    pub index: u32,
    pub vendor: Vendor,
    pub video_memory: u64,
    pub software: bool,
}

/// The NVIDIA card with the most video memory. Windows can list the integrated GPU of a laptop
/// first, and the driver takes the first one by default.
pub fn nvidia(adapters: &[Adapter]) -> Option<&Adapter> {
    adapters
        .iter()
        .filter(|a| a.vendor == Vendor::Nvidia && !a.software)
        .max_by_key(|a| (a.video_memory, std::cmp::Reverse(a.index)))
}

/// A COM object, released when dropped.
struct Com(*mut *const *const c_void);

impl Com {
    /// # Safety
    /// `slot` must be a method of the object's interface with the signature `F`.
    unsafe fn method<F: Copy>(&self, slot: usize) -> F {
        std::mem::transmute_copy(&*(*self.0).add(slot))
    }
}

impl Drop for Com {
    fn drop(&mut self) {
        type Release = unsafe extern "system" fn(*mut *const *const c_void) -> u32;
        unsafe { self.method::<Release>(2)(self.0) };
    }
}

pub fn adapters() -> Vec<Adapter> {
    type EnumAdapters1 = unsafe extern "system" fn(
        *mut *const *const c_void,
        u32,
        *mut *mut *const *const c_void,
    ) -> i32;
    type GetDesc1 =
        unsafe extern "system" fn(*mut *const *const c_void, *mut win::DxgiAdapterDesc1) -> i32;
    const ENUM_ADAPTERS1: usize = 12;
    const GET_DESC1: usize = 10;

    let mut factory = std::ptr::null_mut();
    if unsafe { win::CreateDXGIFactory1(&win::IID_IDXGI_FACTORY1, &mut factory) } < 0 {
        return Vec::new();
    }
    let factory = Com(factory.cast());
    let mut list = Vec::new();
    for index in 0..16 {
        let mut adapter = std::ptr::null_mut();
        if unsafe { factory.method::<EnumAdapters1>(ENUM_ADAPTERS1)(factory.0, index, &mut adapter) }
            < 0
        {
            break;
        }
        let adapter = Com(adapter);
        let mut desc: win::DxgiAdapterDesc1 = unsafe { std::mem::zeroed() };
        if unsafe { adapter.method::<GetDesc1>(GET_DESC1)(adapter.0, &mut desc) } < 0 {
            continue;
        }
        list.push(Adapter {
            index,
            vendor: if desc.vendor_id == 0x10DE { Vendor::Nvidia } else { Vendor::Other },
            video_memory: desc.dedicated_video_memory as u64,
            software: desc.flags & win::DXGI_ADAPTER_FLAG_SOFTWARE != 0,
        });
    }
    list
}

#[cfg(test)]
mod tests {
    use super::*;

    fn adapter(index: u32, vendor: Vendor, video_memory: u64) -> Adapter {
        Adapter { index, vendor, video_memory, software: false }
    }

    #[test]
    fn picks_the_nvidia_card_behind_the_integrated_gpu() {
        let list = [adapter(0, Vendor::Other, 128 << 20), adapter(1, Vendor::Nvidia, 6 << 30)];
        assert_eq!(nvidia(&list).unwrap().index, 1);
    }

    #[test]
    fn picks_the_largest_of_several_nvidia_cards() {
        let list = [
            adapter(0, Vendor::Nvidia, 6 << 30),
            adapter(1, Vendor::Nvidia, 12 << 30),
            adapter(2, Vendor::Nvidia, 12 << 30),
        ];
        assert_eq!(nvidia(&list).unwrap().index, 1);
    }

    #[test]
    fn no_nvidia_card() {
        assert!(nvidia(&[adapter(0, Vendor::Other, 8 << 30)]).is_none());
        assert!(nvidia(&[]).is_none());
    }

    #[test]
    fn lists_the_cards_of_this_machine() {
        // Windows always has at least its software adapter.
        let list = adapters();
        assert!(!list.is_empty());
        assert!(list.windows(2).all(|pair| pair[0].index < pair[1].index));
    }
}
