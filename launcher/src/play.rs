//! The player's options and the running game.
use crate::{paths::Paths, win};
use std::process::Child;

#[derive(Clone, PartialEq, Debug)]
pub struct Options {
    pub fullscreen: bool,
    /// Multiplies the console's 1280x720.
    pub scale: u8,
    pub fps: u8,
}

impl Default for Options {
    fn default() -> Self {
        Self { fullscreen: true, scale: 1, fps: 30 }
    }
}

impl Options {
    pub fn load(paths: &Paths) -> Self {
        Self::parse(&std::fs::read_to_string(paths.settings()).unwrap_or_default())
    }
    pub fn save(&self, paths: &Paths) {
        let _ = std::fs::create_dir_all(paths.settings().parent().unwrap());
        let _ = std::fs::write(paths.settings(), self.text());
    }
    fn text(&self) -> String {
        format!("fullscreen={}\nscale={}\nfps={}\n", self.fullscreen, self.scale, self.fps)
    }
    fn parse(text: &str) -> Self {
        let mut options = Self::default();
        for (name, value) in text.lines().filter_map(|l| l.split_once('=')) {
            match (name.trim(), value.trim()) {
                ("fullscreen", "false") => options.fullscreen = false,
                ("scale", "2") => options.scale = 2,
                ("fps", "60") => options.fps = 60,
                _ => {}
            }
        }
        options
    }
    fn arguments(&self) -> Vec<String> {
        vec![
            format!("--ui.fullscreen={}", self.fullscreen),
            format!("--gpu.resolution_scale_x={}", self.scale),
            format!("--gpu.resolution_scale_y={}", self.scale),
            format!("--port.fps={}", self.fps),
        ]
    }
}

pub fn start(paths: &Paths, options: &Options) -> std::io::Result<Child> {
    win::hidden(paths.exe()).args(options.arguments()).current_dir(paths.exe_folder()).spawn()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn options_survive_a_restart() {
        let options = Options { fullscreen: false, scale: 2, fps: 60 };
        assert_eq!(Options::parse(&options.text()), options);
    }

    #[test]
    fn nonsense_falls_back_to_the_defaults() {
        assert_eq!(Options::parse("scale=9\nfps=abc\n\u{0}"), Options::default());
    }
}
