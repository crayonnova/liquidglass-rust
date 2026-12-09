//! Switch (`.lg-switch`). Port of liquidglass-web `src/components/switch.ts` and its
//! `.lg-switch*` rules in `src/styles.css`.
//!
//! The thumb's lift (press) and position (drag, click) are springs with upstream's
//! `createSpring` constants. Lifted, the thumb is a glass lens over the track.
//!
//! ponytail: no first-lift rehearsal (`rehearse`/`liftAhead`), no vertical-drag cancel,
//! and the lens bends the track rather than upstream's slightly smaller inset copy of it.

use eframe::egui::{self, Color32, Rect, Response, Role, Sense, Shadow, Stroke, StrokeKind, Ui, Vec2, Widget, WidgetInfo, pos2, vec2};

use crate::glass::{self, Tune};
use crate::spring::Spring;
use crate::theme::Theme;

/// `.lg-switch` is drawn 160 by 67 at this scale (26px high, 62px wide).
const SCALE: f32 = 26.0 / 67.0;
const WIDTH: f32 = 160.0 * SCALE;
const HEIGHT: f32 = 26.0;
/// Thumb travel, `switch.ts` TRAVEL.
const TRAVEL: f32 = 57.9 * SCALE;
/// Thumb centre at rest, from the switch's left edge: `.lg-switch-thumb` left -21.95px + half its 146px width.
const REST_X: f32 = (146.0 / 2.0 - 21.95) * SCALE;
const DAMPING: f32 = 80.0;
/// `createSpring` stiffness for position and colour, and for lift.
const STIFFNESS: f32 = 1000.0;
const LIFT_STIFFNESS: f32 = 2000.0;

/// Maps a drag's value to the position target: clamped, and past the ends a little overshoot (`switch.ts` `move`).
fn slide(value: f32) -> f32 {
    let over = if value < 0.0 {
        value
    } else if value > 1.0 {
        value - 1.0
    } else {
        0.0
    };
    value.clamp(0.0, 1.0) + over / 22.0
}

fn spring(ui: &Ui, id: egui::Id, target: f32, stiffness: f32) -> f32 {
    Spring::animate(
        ui,
        id,
        target,
        || Spring::new(target, stiffness, DAMPING),
        |s| s.tune(stiffness, DAMPING),
    )
}

/// On/off switch. `ui.add(Switch::new(&mut on).label("Wi-Fi"))`.
pub struct Switch<'a> {
    on: &'a mut bool,
    label: String,
}

impl<'a> Switch<'a> {
    pub fn new(on: &'a mut bool) -> Self {
        Self {
            on,
            label: String::new(),
        }
    }

    /// Accessible name (upstream's `aria-label`).
    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = label.into();
        self
    }
}

impl Widget for Switch<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        let Self { on, label } = self;
        let (rect, mut response) = ui.allocate_exact_size(Vec2::new(WIDTH, HEIGHT), Sense::click_and_drag());
        let enabled = response.enabled();
        let id = response.id;
        let from = f32::from(u8::from(*on));
        let key = id.with("drag");

        // The drag's total so far, remembered: egui reports it only while dragging.
        if let Some(delta) = response.total_drag_delta() {
            ui.ctx().data_mut(|d| d.insert_temp(key, delta.x));
        }
        let dragging = response.dragged();
        let value = dragging.then(|| {
            let dx = ui.ctx().data(|d| d.get_temp::<f32>(key)).unwrap_or(0.0);
            from + dx / TRAVEL
        });
        let mut changed = false;
        if response.drag_stopped() {
            let dx = ui.ctx().data(|d| d.get_temp::<f32>(key)).unwrap_or(0.0);
            let next = from + dx / TRAVEL > 0.5;
            if next != *on {
                *on = next;
                changed = true;
            }
        } else if response.clicked() {
            *on = !*on;
            changed = true;
        }
        if changed {
            response.mark_changed();
        }
        response.widget_info(|| WidgetInfo::selected(Role::Switch, enabled, *on, label.as_str()));

        let lift_target = if enabled && response.is_pointer_button_down_on() { 1.0 } else { 0.0 };
        let position = spring(ui, id.with("position"), value.map_or(from, slide), STIFFNESS);
        let colour = spring(
            ui,
            id.with("colour"),
            value.map_or(from, |v| f32::from(u8::from(v > 0.5))),
            STIFFNESS,
        );
        let lift = spring(ui, id.with("lift"), lift_target, LIFT_STIFFNESS);

        let theme = Theme::of(ui);
        let painter = ui.painter();
        let alpha = if enabled { 1.0 } else { 0.35 };
        let fade = |c: Color32| c.gamma_multiply(alpha);

        // Track: off colour, with the on colour fading over it.
        // The track fills the switch: upstream insets it 6x12 from `.lg-switch-bed`, which is the switch grown by 6x12.
        let track = rect;
        let round = track.height() / 2.0;
        painter.rect_filled(track, round, fade(theme.track));
        if colour > 0.0 {
            painter.rect_filled(track, round, fade(theme.on).gamma_multiply(colour));
        }

        // Thumb: 146 by 92 at this scale, scaled 0.65 at rest and 0.9 fully lifted.
        let scale = 0.65 + 0.25 * lift;
        let centre = pos2(rect.left() + REST_X + position * TRAVEL, rect.center().y);
        let thumb = Rect::from_center_size(centre, vec2(146.0 * SCALE, 92.0 * SCALE) * scale);
        let thumb_round = thumb.height() / 2.0;
        painter.add(Shadow {
            offset: [0, 6],
            blur: 24,
            spread: 0,
            color: fade(Color32::from_black_alpha(51)),
        }
        .as_shape(thumb, thumb_round));
        // The white face fades as the thumb lifts, showing the glass through it.
        let face = 1.0 - 0.85 * lift;
        if lift < 1e-3 {
            painter.rect_filled(thumb, thumb_round, fade(Color32::WHITE));
        } else {
            glass::paint(painter, thumb, f32::INFINITY, Tune::SWITCH, Color32::from_white_alpha((face * 255.0) as u8));
        }
        painter.rect_stroke(
            thumb,
            thumb_round,
            Stroke::new(1.5, fade(Color32::from_white_alpha(128))),
            StrokeKind::Inside,
        );

        if crate::focus::visible(ui, &response) {
            painter.rect_stroke(
                rect.expand(3.0),
                HEIGHT / 2.0 + 3.0,
                Stroke::new(2.0, theme.ring),
                StrokeKind::Middle,
            );
        }
        response
    }
}

#[cfg(test)]
mod tests {
    use super::slide;

    #[test]
    fn drag_clamps_and_overshoots_ends() {
        assert_eq!(slide(0.5), 0.5);
        assert!((slide(1.22) - 1.01).abs() < 1e-6);
        assert!((slide(-0.22) + 0.01).abs() < 1e-6);
    }
}
