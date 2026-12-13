//! Unpacks the tools. Of Clang only the programs that the build runs, a tenth of the release.
use crate::install::{Res, Step};
use std::{
    fs::{self, File},
    io::{self, Read},
    path::Path,
};

const CLANG_PROGRAMS: &[&str] = &[
    "clang++.exe",
    "clang-scan-deps.exe",
    "lld-link.exe",
    "llvm-ar.exe",
    "llvm-ranlib.exe",
];

fn wanted(path: &Path) -> bool {
    let parts: Vec<&str> = path.iter().skip(1).filter_map(|p| p.to_str()).collect();
    match parts[..] {
        ["bin", name] => CLANG_PROGRAMS.contains(&name),
        ["lib", "clang", ..] => true,
        _ => false,
    }
}

/// `target` appears only when everything is in place, so a cancelled run starts over.
pub fn unpack(archive: &Path, target: &Path, step: &Step) -> Res<()> {
    let part = target.with_extension("part");
    let _ = fs::remove_dir_all(&part);
    step.set(0.0, "Extraindo");
    let result = if archive.extension().is_some_and(|e| e == "zip") {
        unzip(archive, &part, step)
    } else {
        untar(archive, &part, step)
    };
    step.check()?;
    result
        .and_then(|()| fs::rename(&part, target))
        .map_err(|e| format!("Não consegui extrair {}: {e}", archive.display()).into())
}

/// Both stop early when the installation was cancelled. `unpack` looks at that afterwards.
fn unzip(archive: &Path, folder: &Path, step: &Step) -> io::Result<()> {
    let mut zip = zip::ZipArchive::new(File::open(archive)?)?;
    let count = zip.len();
    for i in 0..count {
        if step.check().is_err() {
            break;
        }
        step.set(i as f32 / count as f32, "Extraindo");
        let mut entry = zip.by_index(i)?;
        let Some(name) = entry.enclosed_name() else {
            return Err(io::Error::other("nome de arquivo inválido"));
        };
        let out = folder.join(name);
        if entry.is_dir() {
            fs::create_dir_all(&out)?;
        } else {
            fs::create_dir_all(out.parent().unwrap())?;
            io::copy(&mut entry, &mut File::create(&out)?)?;
        }
    }
    Ok(())
}

fn untar(archive: &Path, folder: &Path, step: &Step) -> io::Result<()> {
    let file = File::open(archive)?;
    let size = file.metadata()?.len();
    let mut zstd = zstd::Decoder::new(Counted { inner: file, read: 0, size, step })?;
    // The release was compressed with a window of 1 GB.
    zstd.window_log_max(31)?;
    fs::create_dir_all(folder)?;
    for entry in tar::Archive::new(zstd).entries()? {
        if step.check().is_err() {
            break;
        }
        let mut entry = entry?;
        if wanted(&entry.path()?) {
            entry.unpack_in(folder)?;
        }
    }
    Ok(())
}

struct Counted<'a, 'b> {
    inner: File,
    read: u64,
    size: u64,
    step: &'a Step<'b>,
}

impl Read for Counted<'_, '_> {
    fn read(&mut self, buffer: &mut [u8]) -> io::Result<usize> {
        let n = self.inner.read(buffer)?;
        self.read += n as u64;
        self.step.set(self.read as f32 / self.size as f32, "Extraindo");
        Ok(n)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keeps_only_what_the_build_uses() {
        for (path, keep) in [
            ("llvm/bin/clang++.exe", true),
            ("llvm/lib/clang/23/include/stddef.h", true),
            ("llvm/bin/clangd.exe", false),
            ("llvm/lib/LLVMCore.lib", false),
            ("llvm/share/bin/clang++.exe", false),
        ] {
            assert_eq!(wanted(Path::new(path)), keep, "{path}");
        }
    }
}
