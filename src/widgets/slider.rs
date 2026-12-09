//! Slider (`.lg-slider`). Port of liquidglass-web `src/components/slider.ts` and its
//! `.lg-slider` CSS. Pointer drag and arrow keys set the value. The thumb lifts
//! (spring 2000/80) into glass that bends the track under it.
//!
//! ponytail: continuous value; upstream's native range step (1 by default) is not ported.
//! ponytail: disabled draws the thumb and track at 35% without the glass (glass ignores opacity).

use std::ops::RangeInclusive;

use eframe::egui::{self, Color32, CornerRadius, Key, Rect, Sense, Shadow, Stroke, StrokeKind, WidgetInfo, pos2, vec2};

use crate::glass::{self, Tune};
use crate::spring::Spring;
use crate::theme::Theme;

/// `.lg-slider` height. The track runs through its middle.
const HEIGHT: f32 = 40.0;
/// The thumb's centre travels this far in from each end (half its 36px resting width).
const INSET: f32 = 18.0;
const TRACK: f32 = 6.0;
/// Thumb box before its scale (60 x 40, `scale: 0.6` at rest).
const THUMB: [f32; 2] = [60.0, 40.0];

pub struct Slider<'a> {
    value: &'a mut f64,
    range: RangeInclusive<f64>,
}

impl<'a> Slider<'a> {
    pub fn new(value: &'a mut f64, range: RangeInclusive<f64>) -> Self {
        Self { value, range }
    }
}

/// Where a pointer at `x` sits along the travel: 0 at the left end, 1 at the right.
fn fraction(x: f32, rect: Rect) -> f32 {
    let travel = (rect.width() - 2.0 * INSET).max(1.0);
    ((x - rect.left() - INSET) / travel).clamp(0.0, 1.0)
}

impl egui::Widget for Slider<'_> {
    fn ui(self, ui: &mut egui::Ui) -> egui::Response {
        let Self { value, range } = self;
        let theme = Theme::of(ui);
        let enabled = ui.is_enabled();
        let (rect, mut response) = ui.allocate_exact_size(vec2(ui.available_width(), HEIGHT), Sense::click_and_drag());
        let (lo, hi) = (*range.start(), *range.end());
        let at = |f: f32| lo + f64::from(f) * (hi - lo);

        let before = *value;
        if let Some(p) = ui.input(|i| i.pointer.interact_pos()).filter(|_| enabled && response.is_pointer_button_down_on()) {
            *value = at(fraction(p.x, rect));
        }
        if enabled && crate::focus::visible(ui, &response) {
            let step = (hi - lo) / 100.0;
            ui.input(|i| {
                if i.key_pressed(Key::ArrowRight) || i.key_pressed(Key::ArrowUp) {
                    *value += step;
                }
                if i.key_pressed(Key::ArrowLeft) || i.key_pressed(Key::ArrowDown) {
                    *value -= step;
                }
                if i.key_pressed(Key::Home) {
                    *value = lo;
                }
                if i.key_pressed(Key::End) {
                    *value = hi;
                }
            });
        }
        *value = value.clamp(lo, hi);
        if *value != before {
            response.mark_changed();
        }

        let held = enabled && response.is_pointer_button_down_on();
        let lift = Spring::animate(
            ui,
            response.id.with("lift"),
            if held { 1.0 } else { 0.0 },
            || Spring::new(0.0, 2000.0, 80.0),
            |s| s.tune(2000.0, 80.0),
        );

        let frac = if hi > lo { ((*value - lo) / (hi - lo)).clamp(0.0, 1.0) as f32 } else { 0.0 };
        let centre_x = rect.left() + INSET + (rect.width() - 2.0 * INSET).max(0.0) * frac;
        let centre_y = rect.center().y;
        let opacity = if enabled { 1.0 } else { 0.35 };

        let painter = ui.painter().clone();
        let track = Rect::from_center_size(pos2(rect.center().x, centre_y), vec2(rect.width(), TRACK));
        painter.rect_filled(track, TRACK / 2.0, theme.rail.gamma_multiply(opacity));
        let fill = Rect::from_min_max(track.min, pos2(centre_x, track.max.y));
        painter.rect_filled(fill, TRACK / 2.0, theme.fill.gamma_multiply(opacity));

        // Thumb: 0.6 of its box at rest, full size lifted.
        let scale = 0.6 + 0.4 * lift;
        let thumb = Rect::from_center_size(pos2(centre_x, centre_y), vec2(THUMB[0], THUMB[1]) * scale);
        let radius = CornerRadius::same((thumb.height() / 2.0) as u8);
        if enabled {
            let shadow = Shadow {
                offset: [0, 6],
                blur: 24,
                spread: 0,
                color: Color32::from_black_alpha(51),
            };
            painter.add(shadow.as_shape(thumb, radius));
        }
        // The white face, fading as the glass lifts (`--lg-thumb-face` opacity).
        let face = Color32::WHITE.gamma_multiply((1.0 - 0.95 * lift) * opacity);
        painter.rect_filled(thumb, radius, face);
        if enabled {
            glass::paint(&painter, thumb, f32::INFINITY, Tune::SLIDER, Color32::TRANSPARENT);
        }
        if crate::focus::visible(ui, &response) {
            // Focus ring: 2px, 3px outside the thumb, scaled with it.
            painter.rect_stroke(
                thumb.expand(3.0 * scale),
                CornerRadius::same((thumb.height() / 2.0 + 3.0 * scale) as u8),
                Stroke::new(2.0 * scale, theme.ring),
                StrokeKind::Outside,
            );
        }

        response.widget_info(|| WidgetInfo::slider(enabled, *value, ""));
        response
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use eframe::egui::Rect;

    #[test]
    fn pointer_maps_to_thumb_travel_and_clamps() {
        let rect = Rect::from_min_size(pos2(0.0, 0.0), vec2(200.0, HEIGHT));
        assert_eq!(fraction(INSET, rect), 0.0);
        assert_eq!(fraction(200.0 - INSET, rect), 1.0);
        assert_eq!(fraction(-50.0, rect), 0.0);
        assert_eq!(fraction(500.0, rect), 1.0);
        assert!((fraction(100.0, rect) - 0.5).abs() < 1e-6);
    }
}
