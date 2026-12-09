//! Spinner (`.lg-spinner`). Port of liquidglass-web `styles.css` `.lg-spinner` and
//! `src/components/simple.ts` (`spinner`): eight spokes, each lit in turn and fading
//! until its turn comes round again, a turn of the ring every 0.8 s.

use eframe::egui::{self, Color32, Painter, Rect, Role, Sense, Stroke, Vec2, WidgetInfo, vec2};

use crate::theme::Theme;

/// `data-size`: sm 16pt, md 20pt (default), lg 32pt.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Size {
    Small,
    #[default]
    Medium,
    Large,
}

impl Size {
    pub(crate) fn points(self) -> f32 {
        match self {
            Self::Small => 16.0,
            Self::Medium => 20.0,
            Self::Large => 32.0,
        }
    }
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Spinner {
    size: Size,
    color: Option<Color32>,
}

impl Spinner {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn size(mut self, size: Size) -> Self {
        self.size = size;
        self
    }

    /// CSS `color` of the spokes; default: the theme's foreground.
    pub fn color(mut self, color: Color32) -> Self {
        self.color = Some(color);
        self
    }
}

impl egui::Widget for Spinner {
    fn ui(self, ui: &mut egui::Ui) -> egui::Response {
        let side = self.size.points();
        let (rect, response) = ui.allocate_exact_size(Vec2::splat(side), Sense::hover());
        let color = self.color.unwrap_or(Theme::of(ui).foreground);
        paint(ui.painter(), rect, color, ui.input(|i| i.time));
        ui.ctx().request_repaint();
        response.widget_info(|| WidgetInfo::labeled(Role::ProgressIndicator, true, "Loading"));
        response
    }
}

/// Eight spokes filling `rect`, lit at `time` (seconds). Shared with `Button`'s loading state.
pub(crate) fn paint(painter: &Painter, rect: Rect, color: Color32, time: f64) {
    let side = rect.width();
    let width = side * 0.125;
    let centre = rect.center();
    for k in 0..8 {
        let phase = ((time - 0.1 * k as f64).rem_euclid(0.8) / 0.8) as f32;
        let angle = k as f32 * std::f32::consts::FRAC_PI_4;
        // Clockwise from the top, as the CSS rotations.
        let dir = vec2(angle.sin(), -angle.cos());
        // Spoke = a capsule from r 0.2..0.5 of the side; its round ends drawn as circles.
        let (outer, inner) = (centre + dir * side * 0.4375, centre + dir * side * 0.2625);
        let spoke = color.gamma_multiply(fade(phase));
        painter.line_segment([outer, inner], Stroke::new(width, spoke));
        painter.circle_filled(outer, width / 2.0, spoke);
        painter.circle_filled(inner, width / 2.0, spoke);
    }
}

/// Opacity at `phase` (0..1) of a spoke's cycle: 0.05 → 0.6 by 12.5%, then back to 0.05.
fn fade(phase: f32) -> f32 {
    if phase < 0.125 {
        0.05 + 0.55 * phase / 0.125
    } else {
        0.6 - 0.55 * (phase - 0.125) / 0.875
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn spoke_fades_from_its_peak() {
        assert!(
            (fade(0.0) - 0.05).abs() < 1e-6
                && (fade(0.125) - 0.6).abs() < 1e-6
                && (fade(1.0) - 0.05).abs() < 1e-6
        );
    }
}
