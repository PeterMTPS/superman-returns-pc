//! Finds the graphics card, to pick the defaults that suit it.

use crate::win;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Vendor {
    Nvidia,
    Amd,
    Intel,
    Unknown,
}

pub fn vendor_of(device_id: &str) -> Vendor {
    let id = device_id.to_ascii_uppercase();
    match id.split("VEN_").nth(1).and_then(|rest| rest.get(..4)) {
        Some("10DE") => Vendor::Nvidia,
        Some("1002") | Some("1022") => Vendor::Amd,
        Some("8086") => Vendor::Intel,
        _ => Vendor::Unknown,
    }
}

/// The best card wins: a laptop lists its integrated GPU too, and the executable exports the
/// symbols that make the driver pick the discrete one.
pub fn best(vendors: impl IntoIterator<Item = Vendor>) -> Vendor {
    let rank = |v: &Vendor| match v {
        Vendor::Nvidia => 3,
        Vendor::Amd => 2,
        Vendor::Intel => 1,
        Vendor::Unknown => 0,
    };
    vendors.into_iter().max_by_key(rank).unwrap_or(Vendor::Unknown)
}

pub fn detect() -> Vendor {
    best((0..32).map_while(|index| {
        let mut device: win::DisplayDeviceW = unsafe { std::mem::zeroed() };
        device.cb = std::mem::size_of::<win::DisplayDeviceW>() as u32;
        let found = unsafe { win::EnumDisplayDevicesW(std::ptr::null(), index, &mut device, 0) };
        (found != 0).then(|| {
            if device.state_flags & win::DISPLAY_DEVICE_MIRRORING_DRIVER != 0 {
                Vendor::Unknown
            } else {
                vendor_of(&win::narrow(&device.device_id))
            }
        })
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_the_vendor_from_the_device_id() {
        assert_eq!(vendor_of(r"PCI\VEN_10DE&DEV_25AC&SUBSYS_0"), Vendor::Nvidia);
        assert_eq!(vendor_of(r"pci\ven_8086&dev_46a3"), Vendor::Intel);
        assert_eq!(vendor_of(r"PCI\VEN_1002&DEV_73BF"), Vendor::Amd);
        assert_eq!(vendor_of(r"ROOT\BasicRender"), Vendor::Unknown);
        assert_eq!(vendor_of("VEN_1"), Vendor::Unknown);
    }

    #[test]
    fn prefers_the_discrete_card_of_a_laptop() {
        assert_eq!(best([Vendor::Intel, Vendor::Nvidia]), Vendor::Nvidia);
        assert_eq!(best([]), Vendor::Unknown);
    }
}
