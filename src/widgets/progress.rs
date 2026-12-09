//! Progress bar (`.lg-progress`). Port of liquidglass-web `styles.css` `.lg-progress`
//! and `src/components/simple.ts` (`progress`): a 6pt rail, filled to `value / max`,
//! or sliding back and forth when there's no value.
//!
//! ponytail: the fill jumps to its value (upstream eases it over 200 ms); the sliding
//! bar eases with a cosine, not CSS's bezier; reduced motion = `animation_time == 0`
//! (as `Spring`), not `prefers-reduced-motion`.

use std::f32::consts::PI;

use eframe::egui::{self, Rect, Role, Sense, Vec2, WidgetInfo, pos2, vec2};

use crate::theme::Theme;

/// Rail height and corner radius, points.
const HEIGHT: f32 = 6.0;
const CORNER: f32 = 3.0;
/// `max-width` of `.lg-progress`.
const MAX_WIDTH: f32 = 360.0;

pub struct Progress {
    value: Option<f32>,
    max: f32,
}

impl Progress {
    /// `aria-valuenow`, as a share of [`Self::max`].
    pub fn new(value: f32) -> Self {
        Self {
            value: Some(value),
            max: 1.0,
        }
    }

    /// No value (`aria-valuenow` unset): a bar sliding back and forth.
    pub fn indeterminate() -> Self {
        Self {
            value: None,
            max: 1.0,
        }
    }

    /// `aria-valuemax`, default 1.
    pub fn max(mut self, max: f32) -> Self {
        self.max = max;
        self
    }
}

impl egui::Widget for Progress {
    fn ui(self, ui: &mut egui::Ui) -> egui::Response {
        let theme = Theme::of(ui);
        let width = ui.available_width().min(MAX_WIDTH);
        let (rect, response) = ui.allocate_exact_size(Vec2::new(width, HEIGHT), Sense::hover());
        response.widget_info(|| WidgetInfo::labeled(Role::ProgressIndicator, true, "Progress"));
        let painter = ui.painter();
        painter.rect_filled(rect, CORNER, theme.rail);
        match self.value {
            Some(value) => {
                let share = fraction(value, self.max);
                let filled =
                    Rect::from_min_size(rect.min, vec2(rect.width() * share, rect.height()));
                painter.rect_filled(filled, CORNER, theme.fill);
            }
            None => {
                ui.ctx().request_repaint();
                let time = ui.input(|i| i.time) as f32;
                if ui.style().animation_time == 0.0 {
                    // Reduced motion: full width, pulsing opacity (2 s each way, alternate).
                    let phase = (time % 4.0) / 2.0;
                    let back_and_forth = if phase < 1.0 { phase } else { 2.0 - phase };
                    let opacity = 0.35 + 0.65 * ease(back_and_forth);
                    painter.rect_filled(rect, CORNER, theme.fill.gamma_multiply(opacity));
                } else {
                    // 40% wide, travelling from -100% to 250% of its own width, 1.4 s a trip.
                    let w = rect.width();
                    let t = ease((time % 1.4) / 1.4);
                    let x = rect.left() + (-0.4 * w) + (1.4 * w) * t;
                    let bar =
                        Rect::from_min_size(pos2(x, rect.top()), vec2(0.4 * w, rect.height()));
                    painter.rect_filled(bar.intersect(rect), CORNER, theme.fill);
                }
            }
        }
        response
    }
}

/// `value / max` clamped to 0..=1; a zero `max` counts as 1, as `simple.ts` does.
fn fraction(value: f32, max: f32) -> f32 {
    let max = if max == 0.0 { 1.0 } else { max };
    (value / max).clamp(0.0, 1.0)
}

/// Ease-in-out, 0..1 → 0..1 (cosine, close to CSS `ease-in-out`).
fn ease(t: f32) -> f32 {
    0.5 - 0.5 * (PI * t).cos()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fraction_clamps_and_treats_zero_max_as_one() {
        assert_eq!(
            (
                fraction(0.4, 1.0),
                fraction(3.0, 2.0),
                fraction(-1.0, 1.0),
                fraction(2.0, 0.0)
            ),
            (0.4, 1.0, 0.0, 1.0)
        );
    }
}
