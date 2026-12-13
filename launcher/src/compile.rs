//! Runs build.cmd and turns what it prints into progress.
use crate::{
    install::{Res, Stage, Step, Stop},
    paths::Paths,
    win,
};
use std::{
    fs::{self, File},
    io::{BufRead, BufReader, Read, Write},
    path::Path,
    process::Stdio,
    sync::mpsc::{channel, RecvTimeoutError, Sender},
    time::{Duration, Instant},
};

/// "[12/153] Building ..." as (12, 153).
fn counter(line: &str) -> Option<(u32, u32)> {
    let (done, total) = line.strip_prefix('[')?.split_once(']')?.0.split_once('/')?;
    Some((done.parse().ok()?, total.parse().ok()?))
}

/// The line that says why the build failed.
fn cause(log: &str) -> Option<&str> {
    let is_error = |l: &&str| l.contains("error:") || l.contains("CMake Error");
    let last = || log.lines().rev().find(|l| !l.trim().is_empty());
    log.lines().find(is_error).or_else(last).map(str::trim)
}

/// A compiler process takes up to 1.5 GB for the largest files.
fn jobs() -> u64 {
    let cpus = std::thread::available_parallelism().map_or(4, |n| n.get() as u64);
    (cpus * 3 / 4).min(win::memory() * 2 / (3 << 30)).max(1)
}

fn forward(output: impl Read + Send + 'static, lines: Sender<String>) {
    std::thread::spawn(move || {
        for line in BufReader::new(output).split(b'\n').map_while(Result::ok) {
            let _ = lines.send(win::console_text(&line).trim_end().to_owned());
        }
    });
}

pub fn run(paths: &Paths, port_lib: Option<&Path>, translate: &Step) -> Res<()> {
    let compile = translate.stage(Stage::Compile);
    let log_path = paths.build_log();
    let mut log = File::create(&log_path).map_err(|e| format!("Não consegui criar o registro: {e}"))?;
    let mut command = win::hidden("cmd");
    command.args(["/d", "/c", ".\\build.cmd", "Release", &jobs().to_string()]).current_dir(&paths.root);
    match port_lib {
        Some(lib) => command.env("SR_PORT_LIB", lib),
        None => command.env_remove("SR_PORT_LIB"),
    };
    let mut child = command
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| format!("Não consegui iniciar a compilação: {e}"))?;
    let (send, lines) = channel();
    forward(child.stdout.take().unwrap(), send.clone());
    forward(child.stderr.take().unwrap(), send);

    let started = Instant::now();
    let mut compiling = false;
    loop {
        if translate.check().is_err() {
            win::kill_tree(child.id());
            let _ = child.wait();
            return Err(Stop::Cancelled);
        }
        match lines.recv_timeout(Duration::from_millis(200)) {
            Ok(line) => {
                let _ = writeln!(log, "{line}");
                // The translation is a build of its own with a few steps, before the many files.
                if let Some((done, total)) = counter(&line).filter(|c| c.1 > 10) {
                    compiling = true;
                    compile.set(done as f32 / total as f32, format!("Arquivo {done} de {total}"));
                }
            }
            Err(RecvTimeoutError::Timeout) => {}
            Err(RecvTimeoutError::Disconnected) => break,
        }
        if !compiling {
            // It prints nothing until it ends, so this goes by the time it usually takes.
            let seconds = started.elapsed().as_secs_f32();
            translate.set(1.0 - (-seconds / 20.0).exp(), "Cerca de meio minuto");
        }
    }
    let status = child.wait().map_err(|e| e.to_string())?;
    if !status.success() || !paths.exe().is_file() {
        let log = fs::read_to_string(&log_path).unwrap_or_default();
        return Err(format!("A compilação falhou: {}", cause(&log).unwrap_or("sem mensagem")).into());
    }
    compile.set(1.0, "");
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_the_counter() {
        assert_eq!(counter("[12/153] Building CXX object a.obj"), Some((12, 153)));
        assert_eq!(counter("-- Detecting [1/2]"), None);
        assert_eq!(counter("[ 5%] Building"), None);
    }

    #[test]
    fn finds_the_first_error_or_the_last_line() {
        let log = "ok\na.cpp:1:2: error: no such\nb.cpp: error: later\n";
        assert_eq!(cause(log), Some("a.cpp:1:2: error: no such"));
        assert_eq!(cause("one\nBuild Tools not found.\n\n"), Some("Build Tools not found."));
    }
}
