//! Reads Xbox 360 disc images (XDVDFS).
use crate::install::{Res, Step};
use sha2::{Digest, Sha256};
use std::{
    collections::HashSet,
    fs::{self, File},
    io::{Read, Seek, SeekFrom, Write},
    path::{Path, PathBuf},
};

/// default.xex of the only release that the port knows.
const XEX_SHA256: &str = "c8f243acd99de9a91f5ae4f409721c0e954e3d5eb96861419d3da07b8106db2b";
const MAGIC: &[u8] = b"MICROSOFT*XBOX*MEDIA";
const SECTOR: u64 = 2048;
/// Where the game partition starts: a bare partition, then the known disc layouts.
const BASES: [u64; 4] = [0, 0xFD9_0000, 0x208_0000, 0x1830_0000];

#[derive(Debug)]
struct Entry {
    path: PathBuf,
    offset: u64,
    size: u64,
}

pub struct Disc {
    file: File,
    files: Vec<Entry>,
}

impl Disc {
    /// Opens the image and checks that it is this game.
    pub fn open(image: &Path) -> Res<Self> {
        let mut disc = Self::read_index(image)?;
        let Some(xex) = disc.files.iter().position(|f| f.path == Path::new("default.xex")) else {
            return Err("Esta ISO não tem um jogo de Xbox 360.".into());
        };
        let mut data = vec![0; disc.files[xex].size as usize];
        disc.file.seek(SeekFrom::Start(disc.files[xex].offset)).map_err(read_failed)?;
        disc.file.read_exact(&mut data).map_err(read_failed)?;
        if hex(&Sha256::digest(&data)) != XEX_SHA256 {
            return Err("Esta ISO é de outro jogo, ou de uma versão de Superman Returns que o port \
                        ainda não conhece."
                .into());
        }
        Ok(disc)
    }

    fn read_index(image: &Path) -> Res<Self> {
        let mut file = File::open(image).map_err(|e| format!("Não consegui abrir a ISO: {e}"))?;
        let mut header = [0; 28];
        for base in BASES {
            file.seek(SeekFrom::Start(base + 0x10000)).map_err(read_failed)?;
            if file.read_exact(&mut header).is_err() || &header[..20] != MAGIC {
                continue;
            }
            let (sector, size) = (u32_at(&header, 20), u32_at(&header, 24));
            let mut files = Vec::new();
            walk(&mut file, base, sector, size, Path::new(""), 0, &mut files)?;
            files.retain(|f| !f.path.iter().next().is_some_and(|p| p.eq_ignore_ascii_case("$systemupdate")));
            return Ok(Self { file, files });
        }
        Err("Este arquivo não é uma imagem de disco de Xbox 360.".into())
    }

    pub fn size(&self) -> u64 {
        self.files.iter().map(|f| f.size).sum()
    }

    /// Copies every file that is not in `folder` yet.
    pub fn extract(&mut self, folder: &Path, step: &Step) -> Res<()> {
        let total = self.size();
        let mut done = 0;
        let mut buffer = vec![0; 4 << 20];
        for entry in &self.files {
            let target = folder.join(&entry.path);
            if fs::metadata(&target).is_ok_and(|m| m.len() == entry.size) {
                done += entry.size;
                continue;
            }
            let failed = |e| format!("Não consegui gravar {}: {e}", target.display());
            fs::create_dir_all(target.parent().unwrap()).map_err(failed)?;
            let mut out = File::create(&target).map_err(failed)?;
            self.file.seek(SeekFrom::Start(entry.offset)).map_err(read_failed)?;
            let mut left = entry.size;
            while left > 0 {
                step.check()?;
                let n = buffer.len().min(left as usize);
                self.file.read_exact(&mut buffer[..n]).map_err(read_failed)?;
                out.write_all(&buffer[..n]).map_err(failed)?;
                left -= n as u64;
                done += n as u64;
                step.bytes(done, total);
            }
        }
        step.bytes(total, total);
        Ok(())
    }
}

fn read_failed(e: std::io::Error) -> String {
    format!("A ISO está incompleta ou não pôde ser lida: {e}")
}

/// A directory is a binary tree of entries. `left` and `right` count in units of 4 bytes.
fn walk(file: &mut File, base: u64, sector: u32, size: u32, parent: &Path, depth: u32,
        out: &mut Vec<Entry>) -> Res<()> {
    if size == 0 {
        return Ok(());
    }
    if size > 16 << 20 || depth > 32 {
        return Err("A ISO está corrompida.".into());
    }
    let mut table = vec![0; size as usize];
    file.seek(SeekFrom::Start(base + sector as u64 * SECTOR)).map_err(read_failed)?;
    file.read_exact(&mut table).map_err(read_failed)?;
    let (mut stack, mut seen) = (vec![0usize], HashSet::new());
    while let Some(at) = stack.pop() {
        if at + 14 > table.len() || !seen.insert(at) {
            continue;
        }
        let left = u16::from_le_bytes([table[at], table[at + 1]]);
        let right = u16::from_le_bytes([table[at + 2], table[at + 3]]);
        if left == 0xFFFF {
            continue;
        }
        let (sector, size) = (u32_at(&table, at + 4), u32_at(&table, at + 8));
        let (attributes, length) = (table[at + 12], table[at + 13] as usize);
        let Some(name) = table.get(at + 14..at + 14 + length) else {
            return Err("A ISO está corrompida.".into());
        };
        let name: String = name.iter().map(|&b| b as char).collect();
        if matches!(name.as_str(), "" | "." | "..") || name.contains(['/', '\\', ':']) {
            return Err(format!("A ISO tem um nome de arquivo inválido: {name:?}").into());
        }
        stack.extend([left, right].iter().filter(|&&n| n != 0).map(|&n| n as usize * 4));
        let path = parent.join(name);
        if attributes & 0x10 != 0 {
            walk(file, base, sector, size, &path, depth + 1, out)?;
        } else {
            out.push(Entry { path, offset: base + sector as u64 * SECTOR, size: size as u64 });
        }
    }
    Ok(())
}

fn u32_at(data: &[u8], at: usize) -> u32 {
    u32::from_le_bytes(data[at..at + 4].try_into().unwrap())
}

pub fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::install::tests::{scratch, step};

    fn entry(left: u16, right: u16, sector: u32, size: u32, attributes: u8, name: &str) -> Vec<u8> {
        let mut e = Vec::new();
        e.extend(left.to_le_bytes());
        e.extend(right.to_le_bytes());
        e.extend(sector.to_le_bytes());
        e.extend(size.to_le_bytes());
        e.extend([attributes, name.len() as u8]);
        e.extend(name.as_bytes());
        while e.len() % 4 != 0 {
            e.push(0xFF);
        }
        e
    }

    /// root: b.txt, with a.txt on its left and the folder sub on its right. sub: c.bin.
    fn image(name: &str, first: &str) -> PathBuf {
        let mut disc = vec![0u8; 40 * 2048];
        let mut put = |sector: usize, data: &[u8]| disc[sector * 2048..][..data.len()].copy_from_slice(data);
        let a = entry(0, 0, 36, 3, 0, first);
        let b_len = entry(0, 0, 0, 0, 0, "b.txt").len();
        let b = entry((b_len / 4) as u16, ((b_len + a.len()) / 4) as u16, 37, 5, 0, "b.txt");
        let root = [b, a, entry(0, 0, 34, 2048, 0x10, "sub")].concat();
        let mut header = MAGIC.to_vec();
        header.extend(33u32.to_le_bytes());
        header.extend((root.len() as u32).to_le_bytes());
        put(32, &header);
        put(33, &root);
        let mut sub = entry(0, 0, 38, 2, 0, "c.bin");
        sub.resize(2048, 0xFF);
        put(34, &sub);
        put(36, b"aaa");
        put(37, b"bbbbb");
        put(38, b"cc");
        let path = scratch(name).join("disc.iso");
        fs::write(&path, disc).unwrap();
        path
    }

    #[test]
    fn extracts_nested_files_and_resumes() {
        let iso = image("disc", "a.txt");
        let out = iso.parent().unwrap().join("out");
        let mut disc = Disc::read_index(&iso).unwrap();
        assert_eq!(disc.size(), 10);
        disc.extract(&out, &step()).unwrap();
        assert_eq!(fs::read(out.join("a.txt")).unwrap(), b"aaa");
        assert_eq!(fs::read(out.join("sub/c.bin")).unwrap(), b"cc");
        // A file cut short by a cancelled run is copied again, a whole one is kept.
        fs::write(out.join("b.txt"), b"bb").unwrap();
        fs::write(out.join("a.txt"), b"xyz").unwrap();
        disc.extract(&out, &step()).unwrap();
        assert_eq!(fs::read(out.join("b.txt")).unwrap(), b"bbbbb");
        assert_eq!(fs::read(out.join("a.txt")).unwrap(), b"xyz");
    }

    #[test]
    fn refuses_names_that_leave_the_folder() {
        assert!(Disc::read_index(&image("disc_evil", "..\\x")).is_err());
    }

    #[test]
    fn refuses_other_files_and_other_games() {
        let junk = scratch("disc_junk").join("x.iso");
        fs::write(&junk, b"not a disc").unwrap();
        assert!(Disc::open(&junk).is_err());
        assert!(Disc::open(&image("disc_other", "default.xex")).is_err());
    }
}
