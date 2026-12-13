//! Packs what the installer writes to the player's disk: the project's sources and the compiled Rust
//! layer. Nothing from the game is in here.
use std::{env, fs, io::Write, path::*, process::Command};

const PROJECT: &[&str] = &[
    "CMakeLists.txt",
    "CMakePresets.json",
    "build.cmd",
    "superman_returns_manifest.toml",
    "res/icon.ico",
    "res/icon.rc",
    "res/superman_returns.manifest",
    "src/main.cpp",
    "src/port.h",
    "src/superman_returns_hooks.cpp",
];

fn main() {
    let out = PathBuf::from(env::var("OUT_DIR").unwrap());
    let root = PathBuf::from(env::var("CARGO_MANIFEST_DIR").unwrap()).join("..").canonicalize().unwrap();
    let root = PathBuf::from(root.to_str().unwrap().trim_start_matches(r"\\?\"));

    let mut list = String::from("pub const FILES: &[(&str, &[u8])] = &[\n");
    for name in PROJECT {
        let path = root.join(name);
        println!("cargo:rerun-if-changed={}", path.display());
        list += &format!("    ({name:?}, include_bytes!({:?})),\n", path.to_str().unwrap());
    }
    fs::write(out.join("files.rs"), list + "];\n").unwrap();

    println!("cargo:rerun-if-changed={}", root.join("rust").display());
    let port = out.join("port");
    let built = Command::new(env::var("CARGO").unwrap())
        .args(["build", "--release", "--offline", "--lib", "--manifest-path"])
        .arg(root.join("rust/Cargo.toml"))
        .arg("--target-dir")
        .arg(&port)
        .status()
        .unwrap();
    assert!(built.success(), "the Rust layer did not build");
    let lib = fs::read(port.join("release/superman_port.lib")).unwrap();
    let file = fs::File::create(out.join("superman_port.lib.z")).unwrap();
    let mut z = flate2::write::ZlibEncoder::new(file, flate2::Compression::best());
    z.write_all(&lib).unwrap();
    z.finish().unwrap();

    // The window's icon is the largest picture of the .ico, which is a PNG.
    let ico = fs::read(root.join("res/icon.ico")).unwrap();
    let field = |at: usize| u32::from_le_bytes(ico[at..at + 4].try_into().unwrap()) as usize;
    let pictures = (0..ico[4] as usize).map(|i| &ico[field(18 + i * 16)..][..field(14 + i * 16)]);
    let largest = pictures.filter(|p| p.starts_with(b"\x89PNG")).max_by_key(|p| p.len()).unwrap();
    fs::write(out.join("icon.png"), largest).unwrap();

    let mut res = winresource::WindowsResource::new();
    res.set_icon(root.join("res/icon.ico").to_str().unwrap());
    res.set("ProductName", "Superman Returns Launcher");
    res.set("FileDescription", "Superman Returns Launcher");
    res.compile().unwrap();
}
