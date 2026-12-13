//! The few things that need Windows itself.
use std::{
    ffi::OsStr,
    os::windows::{ffi::OsStrExt, process::CommandExt},
    path::Path,
    process::Command,
    ptr::{null, null_mut},
};
use windows_sys::Win32::{
    Globalization::{MultiByteToWideChar, CP_OEMCP},
    Storage::FileSystem::GetDiskFreeSpaceExW,
    System::SystemInformation::{GlobalMemoryStatusEx, MEMORYSTATUSEX},
    UI::{
        Shell::ShellExecuteW,
        WindowsAndMessaging::{MessageBoxW, MB_ICONERROR, SW_SHOWNORMAL},
    },
};

const CREATE_NO_WINDOW: u32 = 0x0800_0000;

fn wide(text: impl AsRef<OsStr>) -> Vec<u16> {
    text.as_ref().encode_wide().chain([0]).collect()
}

/// A command that does not flash a console window.
pub fn hidden(program: impl AsRef<OsStr>) -> Command {
    let mut command = Command::new(program);
    command.creation_flags(CREATE_NO_WINDOW);
    command
}

/// The compilers print UTF-8, and the programs of Windows the old code page of the console.
pub fn console_text(bytes: &[u8]) -> String {
    if let Ok(text) = std::str::from_utf8(bytes) {
        return text.to_owned();
    }
    // Every byte of these code pages gives at most one unit.
    let mut text = vec![0; bytes.len()];
    let (from, to) = (bytes.len() as i32, text.len() as i32);
    let n = unsafe { MultiByteToWideChar(CP_OEMCP, 0, bytes.as_ptr(), from, text.as_mut_ptr(), to) };
    String::from_utf16_lossy(&text[..n as usize])
}

pub fn message(text: &str) {
    let (text, title) = (wide(text), wide("Superman Returns"));
    unsafe { MessageBoxW(null_mut(), text.as_ptr(), title.as_ptr(), MB_ICONERROR) };
}

/// Opens a folder, a file or a web page with whatever the player uses for it.
pub fn open(target: impl AsRef<OsStr>) {
    let target = wide(target);
    unsafe { ShellExecuteW(null_mut(), null(), target.as_ptr(), null(), null(), SW_SHOWNORMAL) };
}

pub fn free_space(folder: &Path) -> u64 {
    let (folder, mut free) = (wide(folder), 0);
    let ok = unsafe { GetDiskFreeSpaceExW(folder.as_ptr(), &mut free, null_mut(), null_mut()) };
    if ok != 0 { free } else { u64::MAX }
}

pub fn memory() -> u64 {
    let mut status = MEMORYSTATUSEX { dwLength: size_of::<MEMORYSTATUSEX>() as u32, ..Default::default() };
    if unsafe { GlobalMemoryStatusEx(&mut status) } != 0 { status.ullTotalPhys } else { 8 << 30 }
}

/// Ends a process that this program started, and everything it started in turn.
pub fn kill_tree(id: u32) {
    let _ = hidden("taskkill").args(["/T", "/F", "/PID", &id.to_string()]).output();
}

/// Puts a shortcut to `target` on the desktop.
pub fn desktop_shortcut(target: &Path) -> bool {
    const SCRIPT: &str = "$s = (New-Object -ComObject WScript.Shell).CreateShortcut(\
        [IO.Path]::Combine([Environment]::GetFolderPath('Desktop'), 'Superman Returns.lnk')); \
        $s.TargetPath = $env:SR_TARGET; $s.WorkingDirectory = Split-Path $env:SR_TARGET; $s.Save()";
    hidden("powershell")
        .args(["-NoProfile", "-ExecutionPolicy", "Bypass", "-Command", SCRIPT])
        .env("SR_TARGET", target)
        .status()
        .is_ok_and(|s| s.success())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_what_both_kinds_of_programs_print() {
        assert_eq!(console_text("não".as_bytes()), "não");
        assert_eq!(console_text(b"n\x84o").chars().count(), 3);
    }
}
