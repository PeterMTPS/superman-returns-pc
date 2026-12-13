//! Replaces a defective shader of the ReXGlue Direct3D 12 driver.
//!
//! The driver adds a pixel shader to draws that write only depth, to convert the depth to the
//! precision of the console. ReXGlue 0.14.0 ships it compiled with 17 interpolators before
//! SV_Position, but the vertex shader of such a draw exports none. Direct3D 12 rejects every one of
//! these pipelines, the game's depth pass draws nothing and its 3D scene stays black.

use crate::win;

const MODULES: [&str; 2] = ["rexgpu-xenos-d3d12.dll", "rexgpu-xenos-d3d12rd.dll"];
const FIXED: &[u8; 1164] = include_bytes!("../shaders/float24_truncate_ps.dxbc");
/// DXBC checksum of the defective shader, which follows the magic number.
const BROKEN_CHECKSUM: [u8; 16] = include!("../shaders/float24_truncate_ps.broken.in");

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum Outcome {
    Fixed = 0,
    NoDriver = 1,
    NothingToFix = 2,
}

/// Offset of the DXBC container with `checksum` and the length of the replacement.
fn find(image: &[u8], checksum: &[u8; 16]) -> Option<usize> {
    image.windows(FIXED.len()).position(|w| {
        w.starts_with(b"DXBC")
            && w[4..20] == *checksum
            && w[24..28] == (FIXED.len() as u32).to_le_bytes()
    })
}

pub fn fix_depth_only_shader() -> Outcome {
    let Some(base) = MODULES.iter().find_map(|name| {
        let handle = unsafe { win::GetModuleHandleW(win::wide(name).as_ptr()) };
        (!handle.is_null()).then_some(handle)
    }) else {
        return Outcome::NoDriver;
    };
    // SAFETY: the loader mapped `SizeOfImage` bytes at the handle, and the driver stays loaded.
    unsafe {
        let pe = base.add(base.add(0x3C).cast::<u32>().read_unaligned() as usize);
        let size = pe.add(0x50).cast::<u32>().read_unaligned() as usize;
        let Some(offset) = find(std::slice::from_raw_parts(base, size), &BROKEN_CHECKSUM) else {
            return Outcome::NothingToFix;
        };
        let target = base.add(offset);
        let mut old = 0;
        if win::VirtualProtect(target.cast(), FIXED.len(), win::PAGE_READWRITE, &mut old) == 0 {
            return Outcome::NothingToFix;
        }
        std::ptr::copy_nonoverlapping(FIXED.as_ptr(), target, FIXED.len());
        win::VirtualProtect(target.cast(), FIXED.len(), old, &mut old);
    }
    Outcome::Fixed
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn replacement_is_a_whole_container() {
        assert!(FIXED.starts_with(b"DXBC"));
        assert_eq!(FIXED[24..28], (FIXED.len() as u32).to_le_bytes());
        assert_ne!(FIXED[4..20], BROKEN_CHECKSUM);
    }

    #[test]
    fn finds_only_the_matching_shader() {
        let mut image = vec![0u8; 64];
        image.extend_from_slice(FIXED);
        let checksum: [u8; 16] = FIXED[4..20].try_into().unwrap();
        assert_eq!(find(&image, &checksum), Some(64));
        assert_eq!(find(&image, &BROKEN_CHECKSUM), None);
    }
}
