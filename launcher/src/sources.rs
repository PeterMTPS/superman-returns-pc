//! The project files that the launcher carries.
use crate::install::Res;
use sha2::{Digest, Sha256};
use std::{fs, io::Read, path::Path};

include!(concat!(env!("OUT_DIR"), "/files.rs"));
const PORT_LIB: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/superman_port.lib.z"));

/// Changes whenever the port changes, so an older installation is offered an update.
pub fn version() -> String {
    let mut hash = Sha256::new();
    for (name, data) in FILES {
        hash.update(name.as_bytes());
        hash.update(data);
    }
    hash.update(PORT_LIB);
    hash.finalize().iter().take(8).map(|b| format!("{b:02x}")).collect()
}

pub fn write(root: &Path, port_lib: &Path) -> Res<()> {
    for (name, data) in FILES {
        write_if_changed(&root.join(name), data)?;
    }
    let mut lib = Vec::new();
    flate2::read::ZlibDecoder::new(PORT_LIB).read_to_end(&mut lib).map_err(|e| e.to_string())?;
    write_if_changed(port_lib, &lib)
}

/// Leaves equal files alone, so that the build only redoes what changed.
fn write_if_changed(path: &Path, data: &[u8]) -> Res<()> {
    if fs::read(path).is_ok_and(|old| old == data) {
        return Ok(());
    }
    let failed = |e| format!("Não consegui gravar {}: {e}", path.display());
    fs::create_dir_all(path.parent().unwrap()).map_err(failed)?;
    Ok(fs::write(path, data).map_err(failed)?)
}
