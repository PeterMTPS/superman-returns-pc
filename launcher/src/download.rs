//! Downloads the two tools from their official releases and checks them.
use crate::{
    disc::hex,
    install::{Res, Step},
};
use sha2::{Digest, Sha256};
use std::{
    fs::{self, File, OpenOptions},
    io::{Read, Write},
    path::Path,
    time::Duration,
};
use ureq::{
    http::StatusCode,
    tls::{TlsConfig, TlsProvider},
    Agent,
};

pub struct Tool {
    /// Its folder inside .tools.
    pub folder: &'static str,
    pub file: &'static str,
    pub url: &'static str,
    pub size: u64,
    pub sha256: &'static str,
}

pub const CLANG: Tool = Tool {
    folder: "llvm",
    file: "clang+llvm-23.1.2-x86_64-pc-windows-msvc.tar.zst",
    url: "https://github.com/llvm/llvm-project/releases/download/llvmorg-23.1.2/\
          clang%2Bllvm-23.1.2-x86_64-pc-windows-msvc.tar.zst",
    size: 276_469_918,
    sha256: "ceaee048142fece144752c6f6431cb0905a7a6160f78ab8cf5cf0b6216f99418",
};
pub const REXGLUE: Tool = Tool {
    folder: "rexglue-sdk",
    file: "rexglue-sdk-0.14.0-win-amd64.zip",
    url: "https://github.com/rexglue/rexglue-sdk/releases/download/v0.14.0/\
          rexglue-sdk-0.14.0-win-amd64.zip",
    size: 109_385_620,
    sha256: "43e047a2947943cac130eb1659805ba66ad61273cf6124b10c9b3b130c3e2629",
};
const ATTEMPTS: u32 = 4;

fn agent() -> Agent {
    Agent::config_builder()
        .tls_config(TlsConfig::builder().provider(TlsProvider::NativeTls).build())
        .timeout_connect(Some(Duration::from_secs(20)))
        .timeout_recv_response(Some(Duration::from_secs(30)))
        .http_status_as_error(false)
        .user_agent("superman-returns-launcher")
        .build()
        .into()
}

/// Leaves the checked file at `target`. A part that an earlier run left behind is continued.
pub fn fetch(tool: &Tool, target: &Path, step: &Step) -> Res<()> {
    if target.is_file() && digest(target, step)? == tool.sha256 {
        return Ok(());
    }
    fs::create_dir_all(target.parent().unwrap()).map_err(|e| e.to_string())?;
    let mut name = target.file_name().unwrap().to_owned();
    name.push(".part");
    let part = target.with_file_name(name);
    let agent = agent();
    let mut attempt = 1;
    while let Err(stop) = transfer(&agent, tool, &part, step) {
        step.check()?;
        if attempt == ATTEMPTS {
            return Err(stop);
        }
        attempt += 1;
        std::thread::sleep(Duration::from_secs(2));
    }
    if digest(&part, step)? != tool.sha256 {
        let _ = fs::remove_file(&part);
        let file = tool.file;
        return Err(format!("O download de {file} chegou corrompido e foi apagado. Tente de novo.").into());
    }
    Ok(fs::rename(&part, target).map_err(|e| e.to_string())?)
}

fn transfer(agent: &Agent, tool: &Tool, part: &Path, step: &Step) -> Res<()> {
    let have = fs::metadata(part).map_or(0, |m| m.len());
    if have == tool.size {
        return Ok(());
    }
    let have = if have > tool.size { 0 } else { have };
    let offline = |e: &dyn std::fmt::Display| {
        format!("O download parou: {e}. Confira a internet e tente de novo, ele continua de onde parou.")
    };
    let response =
        agent.get(tool.url).header("Range", format!("bytes={have}-")).call().map_err(|e| offline(&e))?;
    let mut done = match response.status() {
        StatusCode::PARTIAL_CONTENT => have,
        StatusCode::OK => 0,
        status => return Err(offline(&format!("o servidor respondeu {status}")).into()),
    };
    let mut open = OpenOptions::new();
    if done > 0 {
        open.append(true);
    } else {
        open.create(true).write(true).truncate(true);
    }
    let mut out = open.open(part).map_err(|e| format!("Não consegui gravar {}: {e}", part.display()))?;
    let mut body = response.into_body().into_reader();
    let mut buffer = vec![0; 256 << 10];
    loop {
        step.check()?;
        let n = body.read(&mut buffer).map_err(|e| offline(&e))?;
        if n == 0 {
            break;
        }
        out.write_all(&buffer[..n]).map_err(|e| format!("Não consegui gravar o download: {e}"))?;
        done += n as u64;
        step.bytes(done, tool.size);
    }
    if done < tool.size {
        return Err(offline(&"a conexão caiu").into());
    }
    Ok(())
}

fn digest(path: &Path, step: &Step) -> Res<String> {
    let mut file = File::open(path).map_err(|e| e.to_string())?;
    let (mut hash, mut buffer) = (Sha256::new(), vec![0; 1 << 20]);
    loop {
        step.check()?;
        let n = file.read(&mut buffer).map_err(|e| e.to_string())?;
        if n == 0 {
            return Ok(hex(&hash.finalize()));
        }
        hash.update(&buffer[..n]);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::install::{
        tests::{scratch, step},
        Stop,
    };
    use std::{
        io::{BufRead, BufReader},
        net::TcpListener,
    };

    /// Serves `body`, and drops the first `cuts` connections halfway through.
    fn serve(body: Vec<u8>, mut cuts: u32) -> &'static str {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let url = format!("http://{}/file", listener.local_addr().unwrap());
        std::thread::spawn(move || {
            for stream in listener.incoming() {
                let mut stream = stream.unwrap();
                let mut from = 0;
                for line in BufReader::new(stream.try_clone().unwrap()).lines() {
                    let line = line.unwrap().to_lowercase();
                    if let Some(range) = line.strip_prefix("range: bytes=") {
                        from = range.trim_end_matches('-').parse().unwrap();
                    }
                    if line.is_empty() {
                        break;
                    }
                }
                let rest = &body[from..];
                let length = rest.len();
                let _ = write!(
                    stream,
                    "HTTP/1.1 206 Partial Content\r\nContent-Length: {length}\r\nConnection: close\r\n\r\n"
                );
                let sent = if cuts > 0 { length / 2 } else { length };
                cuts = cuts.saturating_sub(1);
                let _ = stream.write_all(&rest[..sent]);
            }
        });
        url.leak()
    }

    fn tool(url: &'static str, body: &[u8]) -> Tool {
        let sha256 = hex(&Sha256::digest(body)).leak();
        Tool { folder: "", file: "file", url, size: body.len() as u64, sha256 }
    }

    #[test]
    fn continues_after_a_dropped_connection() {
        let body: Vec<u8> = (0..3_000_000u32).map(|i| ((i * 7) >> 3) as u8).collect();
        let target = scratch("download").join("file");
        fetch(&tool(serve(body.clone(), 1), &body), &target, &step()).unwrap();
        assert!(fs::read(&target).unwrap() == body);
        assert!(!target.with_file_name("file.part").exists());
    }

    #[test]
    fn refuses_a_file_that_is_not_the_expected_one() {
        let target = scratch("download_bad").join("file");
        let wanted = tool(serve(b"tampered!".to_vec(), 0), b"original!");
        assert!(matches!(fetch(&wanted, &target, &step()), Err(Stop::Failed(_))));
        assert!(!target.exists() && !target.with_file_name("file.part").exists());
    }

    /// cargo test -- --ignored: asks the real servers for the first bytes of each file.
    #[test]
    #[ignore]
    fn the_real_links_answer() {
        for (tool, magic) in [(CLANG, &[0x28, 0xB5, 0x2F, 0xFD]), (REXGLUE, b"PK\x03\x04")] {
            let r = agent().get(tool.url).header("Range", "bytes=0-3").call().unwrap();
            assert_eq!(r.status(), StatusCode::PARTIAL_CONTENT);
            let range = r.headers()["content-range"].to_str().unwrap().to_owned();
            assert!(range.ends_with(&format!("/{}", tool.size)), "{range}");
            let mut first = Vec::new();
            r.into_body().into_reader().read_to_end(&mut first).unwrap();
            assert_eq!(first, magic);
        }
    }
}
