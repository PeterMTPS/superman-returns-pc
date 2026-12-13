//! Where everything lives inside the installation folder. It is the same layout as the repository.
use std::path::{Path, PathBuf};

#[derive(Clone, PartialEq, Debug)]
pub struct Paths {
    pub root: PathBuf,
}

impl Paths {
    pub fn new(root: impl Into<PathBuf>) -> Self {
        Self { root: root.into() }
    }
    pub fn game(&self) -> PathBuf {
        self.root.join("game")
    }
    pub fn tools(&self) -> PathBuf {
        self.root.join(".tools")
    }
    pub fn downloads(&self) -> PathBuf {
        self.tools().join("dl")
    }
    pub fn port_lib(&self) -> PathBuf {
        self.tools().join("superman_port.lib")
    }
    pub fn exe_folder(&self) -> PathBuf {
        self.root.join("out/build/win-amd64/Release")
    }
    pub fn exe(&self) -> PathBuf {
        self.exe_folder().join("superman_returns.exe")
    }
    pub fn build_log(&self) -> PathBuf {
        self.root.join("logs").join("instalacao.log")
    }
    pub fn stamp(&self) -> PathBuf {
        self.root.join("out").join("launcher-version.txt")
    }
    pub fn settings(&self) -> PathBuf {
        self.root.join("out").join("launcher.ini")
    }
    /// A working copy of the repository, whose sources the launcher must not touch.
    pub fn is_checkout(&self) -> bool {
        self.root.join(".git").exists() || self.root.join("rust/Cargo.toml").exists()
    }
    /// Why the tools could not build the game in this folder.
    pub fn problem(&self) -> Option<&'static str> {
        let path = self.root.to_string_lossy();
        if self.is_checkout() {
            return None;
        }
        // ReXGlue does not open files behind other letters, and CMake leaves some symbols unquoted.
        if !path.chars().all(|c| c.is_ascii_alphanumeric() || r"\/:._- ".contains(c)) {
            return Some("As ferramentas não aceitam acentos, parênteses e outros símbolos no caminho da pasta. \
                         Escolha outra, como C:\\SupermanReturns.");
        }
        // The build writes files some 110 characters deeper, and its tools stop at 250.
        if path.len() > 120 {
            return Some("O caminho da pasta é longo demais para as ferramentas. Escolha um mais curto, como \
                         C:\\SupermanReturns.");
        }
        None
    }
    pub fn has_game(&self) -> bool {
        self.game().join("default.xex").is_file()
    }
    pub fn is_ready(&self) -> bool {
        self.exe().is_file() && self.has_game()
    }
}

fn memo() -> Option<PathBuf> {
    Some(PathBuf::from(std::env::var_os("APPDATA")?).join("SupermanReturnsLauncher/pasta.txt"))
}

/// The repository that contains the launcher, the folder used last time, or a new one.
pub fn initial() -> Paths {
    let inside = |exe: PathBuf| exe.ancestors().skip(1).find(|f| is_project(f)).map(Path::to_owned);
    if let Some(root) = std::env::current_exe().ok().and_then(inside) {
        return Paths::new(root);
    }
    if let Some(root) = memo().and_then(|m| std::fs::read_to_string(m).ok()) {
        if Path::new(root.trim()).is_dir() {
            return Paths::new(root.trim());
        }
    }
    let folder = |name| PathBuf::from(std::env::var_os(name).unwrap_or_else(|| "C:".into()));
    default(&folder("LOCALAPPDATA"), &folder("SystemDrive"))
}

/// The folder of a user called João has a letter that the tools do not accept.
fn default(local: &Path, drive: &Path) -> Paths {
    let usual = Paths::new(local.join("SupermanReturns"));
    if usual.problem().is_none() {
        return usual;
    }
    Paths::new(format!("{}\\SupermanReturns", drive.display()))
}

pub fn is_project(folder: &Path) -> bool {
    folder.join("superman_returns_manifest.toml").is_file() && folder.join("CMakeLists.txt").is_file()
}

pub fn remember(paths: &Paths) {
    if let Some(memo) = memo() {
        let _ = std::fs::create_dir_all(memo.parent().unwrap());
        let _ = std::fs::write(memo, paths.root.to_string_lossy().as_bytes());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn installs_where_the_tools_work() {
        let default = |local: &str| default(Path::new(local), Path::new("C:")).root;
        let usual = "C:\\Users\\Maria Silva\\AppData\\Local";
        assert_eq!(default(usual), Path::new(usual).join("SupermanReturns"));
        assert_eq!(default("C:\\Users\\João\\AppData\\Local"), Path::new("C:\\SupermanReturns"));
    }

    #[test]
    fn tells_which_folders_do_not_work() {
        for bad in ["C:/Vídeos", "C:/100%", "C:/Jogos (PC)", &format!("C:/{}", "x".repeat(130))] {
            assert!(Paths::new(bad).problem().is_some(), "{bad}");
        }
        assert_eq!(Paths::new("D:/Meus Jogos/Superman").problem(), None);
    }
}
