//! Microsoft's C++ tools. They cannot be shipped, so they are found, or installed by winget.
use crate::win;
use std::{
    path::{Path, PathBuf},
    process::{Child, Command},
};

const COMPONENTS: [&str; 3] = [
    "Microsoft.VisualStudio.Component.VC.Tools.x86.x64",
    "Microsoft.VisualStudio.Component.VC.CMake.Project",
    "Microsoft.VisualStudio.Component.Windows11SDK.26100",
];
pub const DOWNLOAD_PAGE: &str = "https://visualstudio.microsoft.com/visual-cpp-build-tools/";

fn program_files() -> PathBuf {
    std::env::var_os("ProgramFiles(x86)").unwrap_or("C:\\Program Files (x86)".into()).into()
}

/// The installation that build.cmd would pick.
fn visual_studio() -> Option<PathBuf> {
    let vswhere = program_files().join("Microsoft Visual Studio/Installer/vswhere.exe");
    let output = win::hidden(&vswhere)
        .args(["-latest", "-products", "*", "-property", "installationPath", "-utf8"])
        .output()
        .ok()?;
    let path = String::from_utf8(output.stdout).ok()?;
    let path = PathBuf::from(path.lines().next()?.trim());
    path.is_dir().then_some(path)
}

fn any_child_has(folder: &Path, file: &str) -> bool {
    std::fs::read_dir(folder).is_ok_and(|list| list.flatten().any(|e| e.path().join(file).is_file()))
}

fn is_complete(vs: &Path) -> bool {
    let cmake = vs.join("Common7/IDE/CommonExtensions/Microsoft/CMake");
    any_child_has(&vs.join("VC/Tools/MSVC"), "lib/x64/msvcprt.lib")
        && cmake.join("CMake/bin/cmake.exe").is_file()
        && cmake.join("Ninja/ninja.exe").is_file()
}

pub fn is_installed() -> bool {
    let kits = program_files().join("Windows Kits/10");
    visual_studio().is_some_and(|vs| is_complete(&vs))
        && any_child_has(&kits.join("Include"), "um/windows.h")
        && any_child_has(&kits.join("bin"), "x64/rc.exe")
}

fn install_command(existing: Option<&Path>) -> Command {
    let add = COMPONENTS.map(|c| format!("--add {c}")).join(" ");
    if let Some(vs) = existing {
        // An installation without the C++ parts gets them from its own installer.
        const RUN: &str = "Start-Process -Wait -Verb RunAs $env:SR_SETUP $env:SR_ARGUMENTS";
        let arguments = format!("modify --installPath \"{}\" {add} --passive --norestart", vs.display());
        let mut command = win::hidden("powershell");
        command
            .args(["-NoProfile", "-Command", RUN])
            .env("SR_SETUP", program_files().join("Microsoft Visual Studio/Installer/setup.exe"))
            .env("SR_ARGUMENTS", arguments);
        return command;
    }
    let mut command = win::hidden("winget");
    command
        .args(["install", "--id", "Microsoft.VisualStudio.BuildTools", "--exact", "--source", "winget"])
        .args(["--accept-source-agreements", "--accept-package-agreements", "--disable-interactivity"])
        .args(["--override", &format!("--passive --wait --norestart {add}")]);
    command
}

/// Windows asks for permission, and Microsoft's installer shows its own progress.
pub fn install() -> std::io::Result<Child> {
    install_command(visual_studio().as_deref()).spawn()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn asks_for_every_component() {
        for existing in [None, Some(Path::new("C:/vs"))] {
            let text = format!("{:?}", install_command(existing));
            let command = install_command(existing);
            let envs = command.get_envs().map(|(_, v)| format!("{v:?}")).collect::<String>();
            assert!(COMPONENTS.iter().all(|c| text.contains(c) || envs.contains(c)), "{text}");
        }
    }
}
