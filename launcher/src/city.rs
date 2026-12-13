//! The background: Metropolis at dusk. Every stage of the installation owns a fifth of the city, and
//! its windows light up as the stage advances.
use crate::install::Stage;
use eframe::egui::{pos2, vec2, Align2, Color32, FontId, Mesh, Painter, Pos2, Rect, Shape, Stroke};

const SKY: [(f32, Color32); 4] = [
    (0.0, Color32::from_rgb(0x10, 0x27, 0x5E)),
    (0.5, Color32::from_rgb(0x26, 0x4A, 0x96)),
    (0.8, Color32::from_rgb(0x6C, 0x78, 0xB6)),
    (1.0, Color32::from_rgb(0xF2, 0xB5, 0x8C)),
];
const FAR: Color32 = Color32::from_rgb(0x2F, 0x41, 0x7C);
const NEAR: Color32 = Color32::from_rgb(0x0C, 0x17, 0x38);
const DARK_WINDOW: Color32 = Color32::from_rgb(0x1B, 0x29, 0x56);
pub const LIGHT: Color32 = Color32::from_rgb(0xFF, 0xD2, 0x7A);
pub const CAPE: Color32 = Color32::from_rgb(0xD4, 0x20, 0x2E);

/// The street at the bottom, where the stages have their names.
const STREET: f32 = 34.0;

struct Window {
    rect: Rect,
    stage: usize,
    /// The progress at which it lights up. Above 1 it stays dark.
    at: f32,
}

/// Coordinates grow to the right and up, from the left end of the street.
pub struct City {
    far: Vec<Rect>,
    near: Vec<Rect>,
    windows: Vec<Window>,
    width: f32,
}

/// The same city every time.
struct Dice(u32);
impl Dice {
    fn roll(&mut self, from: f32, to: f32) -> f32 {
        self.0 = self.0.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        from + (to - from) * (self.0 >> 8) as f32 / 0xFF_FFFF as f32
    }
}

impl City {
    pub fn new(width: f32) -> Self {
        let mut dice = Dice(1938);
        let mut row = |low: f32, high: f32, slim: f32, wide: f32| {
            let (mut x, mut row) = (-12.0, Vec::new());
            while x < width {
                let w = dice.roll(slim, wide).round();
                // Downtown, to the right of the middle, is where the towers are.
                let center = 1.0 - ((x + w / 2.0) / width - 0.62).abs() * 1.1;
                let h = (low + (high - low) * center * dice.roll(0.35, 1.0)).round();
                row.push(Rect::from_min_size(pos2(x, 0.0), vec2(w, h)));
                x += w + dice.roll(0.0, 5.0).round();
            }
            row
        };
        let far = row(50.0, 185.0, 26.0, 52.0);
        let near = row(28.0, 140.0, 34.0, 76.0);
        let mut windows = Vec::new();
        for house in &near {
            let columns = ((house.width() - 8.0) / 9.0).floor();
            let rows = ((house.height() - 8.0) / 12.0).floor();
            let left = house.left() + (house.width() - columns * 9.0 + 4.0) / 2.0;
            for i in 0..columns as i32 * rows as i32 {
                let (column, floor) = (i % columns as i32, i / columns as i32);
                let corner = pos2(left + column as f32 * 9.0, house.height() - 14.0 - floor as f32 * 12.0);
                let stage = (corner.x / width * 5.0).clamp(0.0, 4.0) as usize;
                let at = dice.roll(0.02, 1.35);
                windows.push(Window { rect: Rect::from_min_size(corner, vec2(5.0, 7.0)), stage, at });
            }
        }
        Self { far, near, windows, width }
    }

    pub fn sky(&self, painter: &Painter, area: Rect) {
        let mut mesh = Mesh::default();
        let horizon = area.bottom() - STREET - 60.0;
        for (i, (at, color)) in SKY.into_iter().enumerate() {
            let y = area.top() + at * (horizon - area.top());
            mesh.colored_vertex(pos2(area.left(), y), color);
            mesh.colored_vertex(pos2(area.right(), y), color);
            if i > 0 {
                let v = i as u32 * 2;
                mesh.add_triangle(v - 2, v - 1, v);
                mesh.add_triangle(v - 1, v, v + 1);
            }
        }
        mesh.add_colored_rect(Rect::from_min_max(pos2(area.left(), horizon), area.max), SKY[3].1);
        painter.add(Shape::mesh(mesh));
    }

    /// `lit` is the progress of every stage. `current` gets its name on the street.
    pub fn draw(&self, painter: &Painter, area: Rect, lit: [f32; 5], current: Option<Stage>) {
        let ground = area.bottom() - STREET;
        let place = |r: &Rect| {
            Rect::from_min_max(pos2(area.left() + r.left(), ground - r.bottom()),
                               pos2(area.left() + r.right(), ground - r.top()))
        };
        let mut mesh = Mesh::default();
        for house in &self.far {
            mesh.add_colored_rect(place(house), FAR);
        }
        for house in &self.near {
            mesh.add_colored_rect(place(house), NEAR);
        }
        for window in &self.windows {
            // Each one takes a moment to reach full brightness.
            let glow = ((lit[window.stage] * 1.04 - window.at) * 25.0).clamp(0.0, 1.0);
            mesh.add_colored_rect(place(&window.rect), DARK_WINDOW.lerp_to_gamma(LIGHT, glow));
        }
        mesh.add_colored_rect(Rect::from_min_max(pos2(area.left(), ground), area.max), NEAR);
        painter.add(Shape::mesh(mesh));

        let Some(current) = current else { return };
        for stage in Stage::ALL {
            let x = area.left() + self.width * (stage as usize as f32 + 0.5) / 5.0;
            let color = match (stage as usize).cmp(&(current as usize)) {
                std::cmp::Ordering::Less => LIGHT,
                std::cmp::Ordering::Equal => Color32::WHITE,
                std::cmp::Ordering::Greater => Color32::from_rgb(0x8F, 0x9C, 0xC8),
            };
            let at = pos2(x, ground + STREET / 2.0);
            painter.text(at, Align2::CENTER_CENTER, stage.label(), FontId::proportional(14.0), color);
        }
    }

    /// The flight over the city, up to where the installation is. `progress` goes from 0 to 5.
    pub fn flight(&self, painter: &Painter, area: Rect, progress: f32) {
        let x = area.left() + (self.width * progress / 5.0).clamp(36.0, self.width - 36.0);
        let y = area.bottom() - STREET - 214.0;
        let tail = Color32::from_rgba_unmultiplied(0xFF, 0xFF, 0xFF, 70);
        let mut trail = Mesh::default();
        for (at, color) in [((x - 260.0).max(area.left()), Color32::TRANSPARENT), (x - 22.0, tail)] {
            trail.colored_vertex(pos2(at, y + 2.0), color);
            trail.colored_vertex(pos2(at, y + 4.0), color);
        }
        trail.add_triangle(0, 1, 2);
        trail.add_triangle(1, 2, 3);
        painter.add(Shape::mesh(trail));

        let part = |points: &[(f32, f32)], color| {
            let points: Vec<Pos2> = points.iter().map(|p| pos2(x + p.0, y + p.1)).collect();
            painter.add(Shape::convex_polygon(points, color, Stroke::NONE));
        };
        let suit = Color32::from_rgb(0x1E, 0x4F, 0xB8);
        let skin = Color32::from_rgb(0xF0, 0xBD, 0x94);
        part(&[(-20.0, 2.0), (-6.0, 1.0), (-6.0, 5.0), (-20.0, 5.0)], suit);
        part(&[(-25.0, 1.5), (-18.0, 1.5), (-18.0, 5.0), (-25.0, 5.0)], CAPE);
        part(&[(-7.0, 0.0), (9.0, -2.0), (10.0, 3.0), (-6.0, 6.0)], suit);
        part(&[(9.0, -1.0), (21.0, -3.0), (21.5, -0.5), (9.0, 2.0)], suit);
        part(&[(8.0, -4.0), (-8.0, -5.0), (-23.0, -9.0), (-15.0, -1.0), (7.0, 0.0)], CAPE);
        painter.circle_filled(pos2(x + 22.5, y - 2.0), 1.9, skin);
        painter.circle_filled(pos2(x + 11.5, y - 4.0), 3.2, skin);
        painter.circle_filled(pos2(x + 10.4, y - 5.6), 2.4, Color32::from_rgb(0x16, 0x16, 0x2A));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_stage_has_windows_to_light() {
        let city = City::new(960.0);
        for stage in 0..5 {
            let of_stage = city.windows.iter().filter(|w| w.stage == stage && w.at < 1.0).count();
            assert!(of_stage > 20, "stage {stage} has {of_stage}");
        }
    }
}
