//! The installation, from the disc image to the executable.
use crate::{compile, disc::Disc, download, paths::Paths, sources, unpack, win};
use std::{
    fs,
    path::PathBuf,
    sync::{
        atomic::{AtomicBool, Ordering},
        Arc, Mutex,
    },
};

#[derive(Debug, PartialEq)]
pub enum Stop {
    Cancelled,
    /// What went wrong and what to do about it, for the player to read.
    Failed(String),
}

impl From<String> for Stop {
    fn from(message: String) -> Self {
        Stop::Failed(message)
    }
}
impl From<&str> for Stop {
    fn from(message: &str) -> Self {
        Stop::Failed(message.to_owned())
    }
}
pub type Res<T> = Result<T, Stop>;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Stage {
    Game,
    Compiler,
    Sdk,
    Translate,
    Compile,
}

impl Stage {
    pub const ALL: [Stage; 5] =
        [Stage::Game, Stage::Compiler, Stage::Sdk, Stage::Translate, Stage::Compile];

    pub fn title(self) -> &'static str {
        match self {
            Stage::Game => "Copiando o jogo da ISO",
            Stage::Compiler => "Baixando o Clang",
            Stage::Sdk => "Baixando o ReXGlue",
            Stage::Translate => "Traduzindo o código do console",
            Stage::Compile => "Compilando para o seu PC",
        }
    }
    pub fn label(self) -> &'static str {
        ["Jogo", "Clang", "ReXGlue", "Tradução", "Compilação"][self as usize]
    }
}

#[derive(Clone, Default)]
pub struct Progress {
    pub stage: Option<Stage>,
    pub done: [f32; 5],
    pub detail: String,
    /// Set at the end. The error is empty when the player cancelled.
    pub result: Option<Result<(), String>>,
}

#[derive(Default)]
pub struct Job {
    progress: Mutex<Progress>,
    cancel: AtomicBool,
}

impl Job {
    pub fn progress(&self) -> Progress {
        self.progress.lock().unwrap().clone()
    }
    pub fn cancel(&self) {
        self.cancel.store(true, Ordering::Relaxed);
    }
    pub fn is_cancelled(&self) -> bool {
        self.cancel.load(Ordering::Relaxed)
    }
    fn step(&self, stage: Stage, from: f32, to: f32) -> Step<'_> {
        Step { job: self, stage, from, to }
    }
}

/// A part of a stage. It reports progress and learns about a cancelled installation.
pub struct Step<'a> {
    job: &'a Job,
    stage: Stage,
    from: f32,
    to: f32,
}

impl<'a> Step<'a> {
    pub fn check(&self) -> Res<()> {
        if self.job.is_cancelled() {
            return Err(Stop::Cancelled);
        }
        Ok(())
    }
    pub fn set(&self, fraction: f32, detail: impl Into<String>) {
        let mut p = self.job.progress.lock().unwrap();
        p.stage = Some(self.stage);
        for earlier in 0..self.stage as usize {
            p.done[earlier] = 1.0;
        }
        p.done[self.stage as usize] = self.from + (self.to - self.from) * fraction.clamp(0.0, 1.0);
        p.detail = detail.into();
    }
    pub fn bytes(&self, done: u64, total: u64) {
        let fraction = done as f32 / total.max(1) as f32;
        self.set(fraction, format!("{} de {}", size(done), size(total)));
    }
    /// All of another stage of the same installation.
    pub fn stage(&self, stage: Stage) -> Step<'a> {
        self.job.step(stage, 0.0, 1.0)
    }
}

pub fn size(bytes: u64) -> String {
    let mb = bytes as f64 / 1e6;
    if mb >= 1000.0 {
        format!("{:.1} GB", mb / 1000.0).replace('.', ",")
    } else {
        format!("{mb:.0} MB")
    }
}

/// Space for the game, the tools and the build, with some slack.
const DISK_SPACE: u64 = 5_000_000_000;

/// Starts in the background. `wake` runs at the end, so that the window notices.
pub fn start(paths: Paths, image: Option<PathBuf>, wake: impl Fn() + Send + 'static) -> Arc<Job> {
    let job = Arc::new(Job::default());
    let shared = job.clone();
    std::thread::spawn(move || {
        let result = match run(&shared, &paths, image) {
            Ok(()) => Ok(()),
            Err(Stop::Cancelled) => Err(String::new()),
            Err(Stop::Failed(message)) => Err(message),
        };
        shared.progress.lock().unwrap().result = Some(result);
        wake();
    });
    job
}

fn run(job: &Job, paths: &Paths, image: Option<PathBuf>) -> Res<()> {
    prepare(paths)?;
    let port_lib = if paths.is_checkout() {
        None
    } else {
        sources::write(&paths.root, &paths.port_lib())?;
        Some(paths.port_lib())
    };

    let step = job.step(Stage::Game, 0.0, 1.0);
    step.set(0.0, "Lendo a ISO");
    match image {
        Some(image) => Disc::open(&image)?.extract(&paths.game(), &step)?,
        None if paths.has_game() => {}
        None => return Err("Escolha a ISO do jogo primeiro.".into()),
    }

    for (stage, tool) in [(Stage::Compiler, &download::CLANG), (Stage::Sdk, &download::REXGLUE)] {
        let target = paths.tools().join(tool.folder);
        if !target.is_dir() {
            let archive = paths.downloads().join(tool.file);
            download::fetch(tool, &archive, &job.step(stage, 0.0, 0.75))?;
            unpack::unpack(&archive, &target, &job.step(stage, 0.75, 1.0))?;
            if !paths.is_checkout() {
                let _ = fs::remove_file(&archive);
            }
        }
        job.step(stage, 0.0, 1.0).set(1.0, "");
    }

    compile::run(paths, port_lib.as_deref(), &job.step(Stage::Translate, 0.0, 1.0))?;
    let _ = fs::write(paths.stamp(), sources::version());
    Ok(())
}

fn prepare(paths: &Paths) -> Res<()> {
    let root = &paths.root;
    if let Some(problem) = paths.problem() {
        return Err(problem.into());
    }
    fs::create_dir_all(root.join("logs")).map_err(|e| {
        format!("Não consegui criar a pasta {}: {e}. Escolha outra pasta.", root.display())
    })?;
    let free = win::free_space(root);
    if !paths.has_game() && free < DISK_SPACE {
        let missing = size(DISK_SPACE - free);
        return Err(format!("Faltam {missing} livres neste disco. Libere espaço ou escolha outra pasta.").into());
    }
    Ok(())
}

#[cfg(test)]
pub mod tests {
    use super::*;

    pub fn scratch(name: &str) -> PathBuf {
        let folder = std::env::temp_dir().join("superman_launcher_tests").join(name);
        let _ = fs::remove_dir_all(&folder);
        fs::create_dir_all(&folder).unwrap();
        folder
    }
    pub fn step() -> Step<'static> {
        Box::leak(Box::<Job>::default()).step(Stage::Game, 0.0, 1.0)
    }

    #[test]
    fn a_stage_completes_the_ones_before_it() {
        let job = Job::default();
        job.step(Stage::Sdk, 0.5, 1.0).set(0.5, "x");
        assert_eq!(job.progress().done, [1.0, 1.0, 0.75, 0.0, 0.0]);
    }

    #[test]
    fn a_cancelled_job_stops_its_steps() {
        let job = Job::default();
        job.cancel();
        assert_eq!(job.step(Stage::Game, 0.0, 1.0).check(), Err(Stop::Cancelled));
    }

    #[test]
    fn sizes_are_in_portuguese() {
        assert_eq!(size(2_140_000_000), "2,1 GB");
        assert_eq!(size(276_469_918), "276 MB");
    }
}
