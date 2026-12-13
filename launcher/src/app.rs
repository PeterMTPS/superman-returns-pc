//! The launcher's window: choose the disc image, watch the installation, play.
use crate::{
    city::{City, CAPE, LIGHT},
    disc::Disc,
    download,
    install::{self, size, Job, Stage, Stop},
    paths::{self, Paths},
    play::{self, Options},
    sources, toolchain, win,
};
use eframe::egui::{
    self, pos2, vec2, Align2, Color32, CornerRadius, FontData, FontDefinitions, FontFamily, FontId, Id,
    Painter, Pos2, Rect, Sense, Stroke, StrokeKind, Ui, ViewportBuilder, WidgetInfo,
};
use std::{path::PathBuf, process::Child, sync::Arc, time::Duration};

const SIZE: [f32; 2] = [960.0, 600.0];
const LEFT: f32 = 56.0;
const WHITE: Color32 = Color32::WHITE;
const SOFT: Color32 = Color32::from_rgb(0xCF, 0xDA, 0xF5);

pub fn run() -> eframe::Result {
    let icon = eframe::icon_data::from_png_bytes(include_bytes!(concat!(env!("OUT_DIR"), "/icon.png")));
    let options = eframe::NativeOptions {
        viewport: ViewportBuilder::default()
            .with_inner_size(SIZE)
            .with_resizable(false)
            .with_maximize_button(false)
            .with_icon(icon.unwrap_or_default()),
        centered: true,
        ..Default::default()
    };
    eframe::run_native("Superman Returns", options, Box::new(|cc| {
        set_fonts(&cc.egui_ctx);
        Ok(Box::new(Launcher::new()))
    }))
}

/// Bahnschrift comes with Windows and has every weight and width in one file.
fn set_fonts(ctx: &egui::Context) {
    let mut fonts = FontDefinitions::default();
    let windows = std::env::var_os("SystemRoot").map(PathBuf::from).unwrap_or_else(|| "C:/Windows".into());
    let file = std::fs::read(windows.join("Fonts/bahnschrift.ttf")).ok();
    let families = [
        ("text", FontFamily::Proportional, 400.0, 100.0),
        ("strong", strong(), 600.0, 100.0),
        ("title", title(), 700.0, 75.0),
    ];
    let fallback = fonts.families[&FontFamily::Proportional].clone();
    for (name, family, weight, width) in families {
        let mut names = fallback.clone();
        if let Some(file) = &file {
            let mut data = FontData::from_owned(file.clone());
            data.tweak.coords = egui::epaint::text::VariationCoords::new([(b"wght", weight), (b"wdth", width)]);
            fonts.font_data.insert(name.into(), Arc::new(data));
            names.insert(0, name.into());
        }
        fonts.families.insert(family, names);
    }
    ctx.set_fonts(fonts);
}
fn strong() -> FontFamily {
    FontFamily::Name("strong".into())
}
fn title() -> FontFamily {
    FontFamily::Name("title".into())
}

struct Launcher {
    city: City,
    paths: Paths,
    options: Options,
    image: Option<PathBuf>,
    tools_ready: bool,
    tools_installer: Option<Child>,
    job: Option<Arc<Job>>,
    /// The windows that are lit on screen. They follow the progress of the job.
    lit: [f32; 5],
    game: Option<Child>,
    notice: Option<Notice>,
    has_shortcut: bool,
}

struct Notice {
    text: String,
    /// A button that helps, and what it opens.
    help: Option<(&'static str, PathBuf)>,
}

impl From<String> for Notice {
    fn from(text: String) -> Self {
        Self { text, help: None }
    }
}

#[derive(PartialEq)]
enum Look {
    Main,
    Plain,
    Link,
}

impl Launcher {
    fn new() -> Self {
        let paths = paths::initial();
        let mut launcher = Self {
            city: City::new(SIZE[0]),
            options: Options::load(&paths),
            paths,
            image: None,
            tools_ready: toolchain::is_installed(),
            tools_installer: None,
            job: None,
            lit: [0.0; 5],
            game: None,
            notice: None,
            has_shortcut: false,
        };
        // An image that was dropped on the launcher's icon.
        if let Some(image) = std::env::args_os().nth(1) {
            launcher.choose_image(image.into());
        }
        launcher
    }

    fn choose_image(&mut self, image: PathBuf) {
        self.notice = None;
        match Disc::open(&image) {
            Ok(_) => self.image = Some(image),
            Err(Stop::Failed(text)) => {
                self.image = None;
                self.notice = Some(text.into());
            }
            Err(Stop::Cancelled) => {}
        }
    }

    fn choose_folder(&mut self, folder: PathBuf) {
        // A folder with other things in it gets one of its own for the game.
        let empty = std::fs::read_dir(&folder).is_ok_and(|mut list| list.next().is_none());
        let ours = paths::is_project(&folder);
        let paths = Paths::new(if empty || ours { folder } else { folder.join("SupermanReturns") });
        self.notice = paths.problem().map(|text| text.to_owned().into());
        if self.notice.is_none() {
            self.options = Options::load(&paths);
            self.paths = paths;
        }
    }

    fn install(&mut self, ctx: &egui::Context) {
        paths::remember(&self.paths);
        self.notice = None;
        self.lit = [0.0; 5];
        let ctx = ctx.clone();
        let wake = move || ctx.request_repaint();
        self.job = Some(install::start(self.paths.clone(), self.image.clone(), wake));
    }

    /// Looks after the installation, Microsoft's installer and the game.
    fn poll(&mut self, ctx: &egui::Context) {
        if let Some(job) = &self.job {
            let progress = job.progress();
            let step = ctx.input(|i| i.stable_dt).min(0.1) * 4.0;
            for (lit, done) in self.lit.iter_mut().zip(progress.done) {
                *lit += (done - *lit) * step.min(1.0);
            }
            if let Some(result) = progress.result {
                self.job = None;
                if let Err(text) = result {
                    if !text.is_empty() {
                        let log = self.paths.build_log();
                        let help = text.contains("compilação").then_some(("Abrir registro", log));
                        self.notice = Some(Notice { text, help });
                    }
                }
            }
            ctx.request_repaint_after(Duration::from_millis(33));
        }
        if let Some(installer) = &mut self.tools_installer {
            if let Ok(Some(_)) = installer.try_wait() {
                self.tools_installer = None;
                self.tools_ready = toolchain::is_installed();
                if !self.tools_ready {
                    self.notice = Some(Notice {
                        text: "As ferramentas da Microsoft não foram instaladas. Tente de novo ou instale \
                               pelo site, marcando \"Desenvolvimento para desktop com C++\"."
                            .into(),
                        help: Some(("Abrir o site", toolchain::DOWNLOAD_PAGE.into())),
                    });
                }
            }
            ctx.request_repaint_after(Duration::from_millis(500));
        }
        if let Some(game) = &mut self.game {
            if let Ok(Some(status)) = game.try_wait() {
                self.game = None;
                if !status.success() {
                    self.notice = Some(Notice {
                        text: "O jogo fechou com erro. O registro mostra o que aconteceu.".into(),
                        help: Some(("Abrir registros", self.paths.exe_folder().join("logs"))),
                    });
                }
            }
            ctx.request_repaint_after(Duration::from_millis(500));
        }
    }

    fn setup(&mut self, ui: &mut Ui, frame: &eframe::Frame) {
        let p = ui.painter().clone();
        if self.notice.is_none() {
            paragraph(&p, 116.0, "Escolha a ISO do seu disco de Xbox 360. A versão de PC é montada aqui, no \
                                  seu computador.");
        }
        let row = |y: f32, label: &str, value: String, good: bool| {
            p.text(pos2(LEFT, y), Align2::LEFT_CENTER, label, FontId::proportional(16.0), SOFT);
            let color = if good { WHITE } else { LIGHT };
            p.text(pos2(LEFT + 116.0, y), Align2::LEFT_CENTER, value, FontId::new(16.0, strong()), color);
        };
        let action = |y: f32| Rect::from_min_size(pos2(640.0, y - 18.0), vec2(200.0, 36.0));

        let (y, game_is_here) = (212.0, self.paths.has_game());
        match &self.image {
            Some(image) => {
                let name = image.file_name().unwrap_or_default().to_string_lossy();
                row(y, "ISO do jogo", format!("{}, jogo reconhecido", shorten(&name, 30)), true);
            }
            None if game_is_here => row(y, "ISO do jogo", "Já copiada para a pasta".into(), true),
            None => row(y, "ISO do jogo", "Nenhuma escolhida".into(), false),
        }
        if button(ui, action(y), "Escolher ISO", Look::Plain, true) {
            let picker = rfd::FileDialog::new().set_parent(frame).set_title("ISO de Superman Returns");
            if let Some(image) = picker.add_filter("Imagem de disco", &["iso", "xiso", "img"]).pick_file() {
                self.choose_image(image);
            }
        }

        let y = 258.0;
        row(y, "Pasta", shorten(&self.paths.root.to_string_lossy(), 48), true);
        if button(ui, action(y), "Mudar pasta", Look::Plain, true) {
            if let Some(folder) = rfd::FileDialog::new().set_parent(frame).pick_folder() {
                self.choose_folder(folder);
            }
        }

        let y = 304.0;
        let installing_tools = self.tools_installer.is_some();
        if self.tools_ready {
            row(y, "Compilador", "Ferramentas da Microsoft encontradas".into(), true);
        } else if installing_tools {
            row(y, "Compilador", "Acompanhe na janela da Microsoft".into(), true);
        } else {
            row(y, "Compilador", "Faltam as ferramentas de C++ da Microsoft".into(), false);
            let note = "São alguns GB. Instalar significa aceitar a licença da Microsoft.";
            p.text(pos2(LEFT + 116.0, y + 22.0), Align2::LEFT_CENTER, note, FontId::proportional(13.0), SOFT);
        }
        if !self.tools_ready && button(ui, action(y), "Instalar ferramentas", Look::Plain, !installing_tools) {
            match toolchain::install() {
                Ok(child) => self.tools_installer = Some(child),
                Err(_) => win::open(toolchain::DOWNLOAD_PAGE),
            }
        }

        let ready = self.tools_ready && (self.image.is_some() || game_is_here);
        let install = Rect::from_min_size(pos2(LEFT, 350.0), vec2(190.0, 50.0));
        if button(ui, install, "Instalar", Look::Main, ready) {
            self.install(ui.ctx());
        }
        let bytes = size(download::CLANG.size + download::REXGLUE.size);
        let note = format!("Baixa {bytes} de ferramentas e ocupa uns 3 GB.");
        p.text(pos2(LEFT + 210.0, 375.0), Align2::LEFT_CENTER, note, FontId::proportional(15.0), WHITE);
    }

    fn working(&mut self, ui: &mut Ui) {
        let Some(job) = &self.job else { return };
        let progress = job.progress();
        let stage = progress.stage.unwrap_or(Stage::Game);
        let p = ui.painter();
        let heading = format!("{} de 5: {}", stage as usize + 1, stage.title());
        p.text(pos2(LEFT, 196.0), Align2::LEFT_CENTER, heading, FontId::new(27.0, strong()), WHITE);
        p.text(pos2(LEFT, 232.0), Align2::LEFT_CENTER, progress.detail, FontId::proportional(17.0), SOFT);
        let cancel = Rect::from_min_size(pos2(LEFT, 266.0), vec2(130.0, 38.0));
        let label = if job.is_cancelled() { "Cancelando" } else { "Cancelar" };
        if button(ui, cancel, label, Look::Plain, !job.is_cancelled()) {
            job.cancel();
        }
    }

    fn ready(&mut self, ui: &mut Ui) {
        let playing = self.game.is_some();
        let outdated = !self.paths.is_checkout()
            && std::fs::read_to_string(self.paths.stamp()).is_ok_and(|v| v != sources::version());
        if self.notice.is_none() && outdated {
            paragraph(ui.painter(), 116.0, "Este launcher traz uma versão mais nova do port.");
        }
        let play = Rect::from_min_size(pos2(LEFT, 164.0), vec2(230.0, 62.0));
        if button(ui, play, if playing { "Jogo aberto" } else { "Jogar" }, Look::Main, !playing) {
            self.notice = None;
            match play::start(&self.paths, &self.options) {
                Ok(game) => self.game = Some(game),
                Err(e) => self.notice = Some(format!("O jogo não abriu: {e}").into()),
            }
        }

        let before = self.options.clone();
        let mut windowed = usize::from(!self.options.fullscreen);
        choice(ui, 262.0, "Tela", &["Tela cheia", "Janela"], &mut windowed);
        self.options.fullscreen = windowed == 0;
        let mut scale = usize::from(self.options.scale - 1);
        choice(ui, 306.0, "Resolução", &["720p", "1440p"], &mut scale);
        self.options.scale = scale as u8 + 1;
        let mut fast = usize::from(self.options.fps == 60);
        choice(ui, 350.0, "Quadros por segundo", &["30", "60, em teste"], &mut fast);
        self.options.fps = if fast == 1 { 60 } else { 30 };
        if self.options != before {
            self.options.save(&self.paths);
        }

        let link = |row: f32| Rect::from_min_size(pos2(648.0, 168.0 + row * 38.0), vec2(262.0, 32.0));
        let label = if self.has_shortcut { "Atalho criado" } else { "Criar atalho na área de trabalho" };
        if button(ui, link(0.0), label, Look::Link, !self.has_shortcut) {
            // The shortcut opens the launcher, which is where the options are.
            self.has_shortcut = std::env::current_exe().is_ok_and(|exe| win::desktop_shortcut(&exe));
        }
        if button(ui, link(1.0), "Abrir pasta dos saves", Look::Link, true) {
            let saves = self.paths.exe_folder().join("user");
            let _ = std::fs::create_dir_all(&saves);
            win::open(saves);
        }
        let label = if outdated { "Atualizar" } else { "Compilar de novo" };
        if button(ui, link(2.0), label, Look::Link, !playing && self.tools_ready) {
            self.install(ui.ctx());
        }
    }

    fn show_notice(&mut self, ui: &mut Ui) {
        let Some(notice) = &self.notice else { return };
        let help_width = if notice.help.is_some() { 170.0 } else { 0.0 };
        let font = FontId::proportional(15.0);
        let galley = ui.painter().layout(notice.text.clone(), font, WHITE, 784.0 - help_width);
        let height = (galley.size().y.max(30.0) + 16.0).min(84.0);
        let area = Rect::from_min_size(pos2(LEFT, 106.0), vec2(816.0, height));
        let above = ((height - galley.size().y) / 2.0).max(8.0);
        let p = ui.painter().with_clip_rect(area);
        p.rect_filled(area, 4.0, Color32::from_rgb(0x8E, 0x12, 0x22));
        p.galley(area.min + vec2(14.0, above), galley, WHITE);
        if let Some((label, target)) = &notice.help {
            let place = Rect::from_min_size(area.right_top() + vec2(-164.0, 8.0), vec2(150.0, 30.0));
            if button(ui, place, label, Look::Plain, true) {
                win::open(target);
            }
        }
    }
}

impl eframe::App for Launcher {
    fn ui(&mut self, ui: &mut Ui, frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        self.poll(&ctx);
        let is_ready = self.paths.is_ready();
        if self.job.is_none() && !is_ready {
            let dropped: Option<PathBuf> = ctx.input(|i| i.raw.dropped_files.first().map(|f| f.path().to_owned()));
            if let Some(image) = dropped {
                self.choose_image(image);
            }
        }

        let area = Rect::from_min_size(Pos2::ZERO, SIZE.into());
        let p = ui.painter().clone();
        self.city.sky(&p, area);
        p.text(pos2(LEFT, 66.0), Align2::LEFT_CENTER, "Superman Returns", FontId::new(62.0, title()), WHITE);

        if self.job.is_some() {
            let stage = self.job.as_ref().and_then(|j| j.progress().stage);
            self.city.flight(&p, area, self.lit.iter().sum());
            self.city.draw(&p, area, self.lit, stage.or(Some(Stage::Game)));
            self.working(ui);
        } else {
            self.city.draw(&p, area, if is_ready { [1.0; 5] } else { [0.0; 5] }, None);
            self.show_notice(ui);
            if is_ready {
                self.ready(ui);
            } else {
                self.setup(ui, frame);
            }
        }
    }

    fn on_exit(&mut self, _gl: Option<&eframe::glow::Context>) {
        if let Some(job) = &self.job {
            job.cancel();
            while job.progress().result.is_none() {
                std::thread::sleep(Duration::from_millis(50));
            }
        }
    }
}

fn paragraph(p: &Painter, y: f32, text: &str) {
    let galley = p.layout(text.to_owned(), FontId::proportional(17.0), SOFT, 620.0);
    p.galley(pos2(LEFT, y), galley, SOFT);
}

/// Keeps the beginning and the end, which say the most in a path.
fn shorten(text: &str, limit: usize) -> String {
    let letters: Vec<char> = text.chars().collect();
    if letters.len() <= limit {
        return text.to_owned();
    }
    let (head, tail) = (limit / 3, limit - limit / 3 - 1);
    let part = |range: &[char]| range.iter().collect::<String>();
    format!("{}…{}", part(&letters[..head]), part(&letters[letters.len() - tail..]))
}

fn button(ui: &mut Ui, rect: Rect, text: &str, look: Look, enabled: bool) -> bool {
    let sense = if enabled { Sense::click() } else { Sense::hover() };
    let response = ui.interact(rect, Id::unique((text, rect.min.y as i32)), sense);
    response.widget_info(|| WidgetInfo::labeled(egui::Role::Button, enabled, text));
    let over = enabled && response.hovered();
    let p = ui.painter();
    let (fill, ink) = match (&look, enabled) {
        (Look::Main, true) => (if over { CAPE.lerp_to_gamma(WHITE, 0.14) } else { CAPE }, WHITE),
        (Look::Main, false) => (Color32::from_rgb(0x3C, 0x50, 0x8C), Color32::from_rgb(0xC3, 0xCD, 0xE8)),
        (Look::Plain, true) => (Color32::from_white_alpha(if over { 70 } else { 34 }), WHITE),
        (Look::Plain, false) => (Color32::from_white_alpha(14), SOFT),
        (Look::Link, _) => (Color32::from_white_alpha(if over { 34 } else { 0 }), if enabled { WHITE } else { SOFT }),
    };
    p.rect_filled(rect, 4.0, fill);
    let font = FontId::new(if look == Look::Main { 23.0 } else { 15.0 }, strong());
    if look == Look::Link {
        p.text(rect.left_center() + vec2(10.0, 0.0), Align2::LEFT_CENTER, text, font, ink);
    } else {
        p.text(rect.center(), Align2::CENTER_CENTER, text, font, ink);
    }
    focus_ring(p, rect, response.has_focus());
    if over {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    response.clicked()
}

/// A label and its alternatives side by side.
fn choice(ui: &mut Ui, y: f32, label: &str, names: &[&str], selected: &mut usize) {
    let p = ui.painter().clone();
    p.text(pos2(LEFT, y), Align2::LEFT_CENTER, label, FontId::proportional(16.0), SOFT);
    for (i, name) in names.iter().enumerate() {
        let rect = Rect::from_min_size(pos2(LEFT + 176.0 + i as f32 * 126.0, y - 17.0), vec2(126.0, 34.0));
        let response = ui.interact(rect, Id::unique((label, i)), Sense::click());
        let chosen = *selected == i;
        response.widget_info(|| {
            WidgetInfo::selected(egui::Role::RadioButton, true, chosen, format!("{label}: {name}"))
        });
        let corners = match i {
            0 => CornerRadius { nw: 4, sw: 4, ne: 0, se: 0 },
            _ => CornerRadius { nw: 0, sw: 0, ne: 4, se: 4 },
        };
        let fill = match (chosen, response.hovered()) {
            (true, _) => WHITE,
            (false, true) => Color32::from_white_alpha(70),
            (false, false) => Color32::from_white_alpha(34),
        };
        let ink = if chosen { Color32::from_rgb(0x12, 0x27, 0x5C) } else { WHITE };
        p.rect_filled(rect, corners, fill);
        p.text(rect.center(), Align2::CENTER_CENTER, name, FontId::new(15.0, strong()), ink);
        focus_ring(&p, rect, response.has_focus());
        if response.clicked() {
            *selected = i;
        }
    }
}

fn focus_ring(p: &Painter, rect: Rect, focused: bool) {
    if focused {
        p.rect_stroke(rect.expand(3.0), 6.0, Stroke::new(2.0, LIGHT), StrokeKind::Outside);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Runs one frame with these events and tells whether the button was clicked in it.
    fn frame(ctx: &egui::Context, events: Vec<egui::Event>) -> bool {
        let mut clicked = false;
        let input = egui::RawInput { events, ..Default::default() };
        let rect = Rect::from_min_size(pos2(10.0, 10.0), vec2(100.0, 40.0));
        let mut output = ctx.run_ui(input, |ui| clicked |= button(ui, rect, "Jogar", Look::Main, true));
        output.textures_delta.clear();
        clicked
    }

    #[test]
    fn a_button_answers_to_the_mouse_and_to_the_keyboard() {
        let ctx = egui::Context::default();
        set_fonts(&ctx);
        let at = |x| pos2(x, 20.0);
        let press = |x, pressed| egui::Event::PointerButton {
            pos: at(x),
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: Default::default(),
        };
        let key = |key| egui::Event::Key {
            key,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: Default::default(),
        };
        for (x, expected) in [(50.0, true), (300.0, false)] {
            frame(&ctx, vec![]);
            frame(&ctx, vec![egui::Event::PointerMoved(at(x))]);
            assert!(!frame(&ctx, vec![press(x, true)]));
            assert_eq!(frame(&ctx, vec![press(x, false)]), expected);
        }
        frame(&ctx, vec![key(egui::Key::Tab)]);
        assert!(frame(&ctx, vec![key(egui::Key::Enter)]));
    }

    #[test]
    fn shortens_the_middle_of_a_path() {
        assert_eq!(shorten("C:\\Jogos", 20), "C:\\Jogos");
        let short = shorten("C:\\Users\\alguém\\AppData\\Local\\SupermanReturns", 24);
        assert_eq!(short.chars().count(), 24);
        assert!(short.starts_with("C:\\Users") && short.ends_with("SupermanReturns"), "{short}");
    }
}
