//! The port's default settings. Names are from the ReXGlue settings reference.

use crate::gpu::Adapter;
use std::path::{Path, PathBuf};

pub type Setting = (&'static str, String);

/// `nvidia` is the NVIDIA card to render on, if there is one.
pub fn defaults(nvidia: Option<&Adapter>, game_root: Option<PathBuf>) -> Vec<Setting> {
    let mut list: Vec<Setting> = Vec::new();
    let mut set = |name, value: &str| list.push((name, value.to_owned()));

    set("ui.title", "Superman Returns");
    set("hid.mnk_mode", "true");
    set("hid.mnk_mouse", "true");

    // The game draws depth first and then shades only the pixels with an equal depth. Without the
    // conversion both passes keep different precision and the whole 3D scene is rejected (black).
    // It needs the shader of `driver_patch` too.
    set("gpu.xenos.depth_float24_convert_in_pixel_shader", "true");
    // Render target views instead of rasterizer ordered views, which are far slower.
    set("gpu.d3d12.render_target_path", "rtv");

    if let Some(card) = nvidia {
        set("gpu.d3d12.adapter", &card.index.to_string());
        // Interpolated alpha differs in the last bits between passes on NVIDIA, which makes alpha
        // tested surfaces such as the trees flicker.
        set("gpu.d3d12.use_fuzzy_alpha_epsilon", "true");
    }
    if let Some(root) = game_root.as_deref().and_then(Path::to_str) {
        set("title.game_root", root);
    }
    list
}

/// The `game` folder next to the executable, or in a parent folder when it runs from the build tree.
pub fn find_game_root() -> Option<PathBuf> {
    find_game_root_from(std::env::current_exe().ok()?.parent()?)
}

fn find_game_root_from(folder: &Path) -> Option<PathBuf> {
    folder
        .ancestors()
        .take(6)
        .map(|f| f.join("game"))
        .find(|f| f.join("default.xex").is_file())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gpu::Vendor;

    const CARD: Adapter =
        Adapter { index: 1, vendor: Vendor::Nvidia, video_memory: 6 << 30, software: false };

    fn value<'a>(list: &'a [Setting], name: &str) -> Option<&'a str> {
        list.iter().find(|s| s.0 == name).map(|s| s.1.as_str())
    }

    #[test]
    fn every_card_gets_the_depth_fix() {
        for card in [None, Some(&CARD)] {
            let list = defaults(card, None);
            assert_eq!(value(&list, "gpu.xenos.depth_float24_convert_in_pixel_shader"), Some("true"));
            assert_eq!(value(&list, "title.game_root"), None);
        }
    }

    #[test]
    fn only_nvidia_gets_the_nvidia_profile() {
        let (with, without) = (defaults(Some(&CARD), None), defaults(None, None));
        for (name, expected) in
            [("gpu.d3d12.adapter", "1"), ("gpu.d3d12.use_fuzzy_alpha_epsilon", "true")]
        {
            assert_eq!(value(&with, name), Some(expected));
            assert_eq!(value(&without, name), None);
        }
    }

    #[test]
    fn finds_the_game_in_a_parent_folder() {
        let root = std::env::temp_dir().join(format!("sr_port_test_{}", std::process::id()));
        let deep = root.join("out/build/Release");
        std::fs::create_dir_all(&deep).unwrap();
        assert_eq!(find_game_root_from(&deep), None);
        std::fs::create_dir_all(root.join("game")).unwrap();
        std::fs::write(root.join("game/default.xex"), b"x").unwrap();
        assert_eq!(find_game_root_from(&deep), Some(root.join("game")));
        std::fs::remove_dir_all(&root).unwrap();
    }
}
