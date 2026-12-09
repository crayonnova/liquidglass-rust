//! Stepper (`.lg-stepper`). Port of liquidglass-web `src/components/stepper.ts` and its
//! `.lg-stepper` CSS: a minus and a plus on one piece of glass. It shows no number
//! itself; put the value beside it. Held, a button keeps stepping after 450ms, then
//! every 100ms. At its range's end a button is only marked off. Held, the whole glass
//! presses like a button (`press(el)` upstream).
//!
//! ponytail: the held button's highlight is drawn in the pressed glass, not on its own spring.

use std::ops::RangeInclusive;
use std::time::Duration;

use eframe::egui::{self, CornerRadius, Key, Pos2, Rect, Response, Role, Sense, Stroke, StrokeKind, WidgetInfo, pos2, vec2};

use crate::focus;
use crate::glass::{self, Tune};
use crate::press;
use crate::theme::Theme;

/// `data-size`: the control's height (`--lg-control-size`). Buttons are 12px wider than it.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Size {
    Sm,
    #[default]
    Md,
    Lg,
}

impl Size {
    fn height(self) -> f32 {
        match self {
            Self::Sm => 28.0,
            Self::Md => 32.0,
            Self::Lg => 40.0,
        }
    }
}

const HOLD_DELAY: f64 = 0.45;
const REPEAT: f64 = 0.1;
const ICON: f32 = 16.0;

pub struct Stepper<'a> {
    value: &'a mut f64,
    range: RangeInclusive<f64>,
    step: f64,
    size: Size,
}

impl<'a> Stepper<'a> {
    pub fn new(value: &'a mut f64) -> Self {
        Self {
            value,
            range: f64::NEG_INFINITY..=f64::INFINITY,
            step: 1.0,
            size: Size::default(),
        }
    }

    pub fn range(mut self, range: RangeInclusive<f64>) -> Self {
        self.range = range;
        self
    }

    pub fn step(mut self, step: f64) -> Self {
        self.step = step;
        self
    }

    pub fn size(mut self, size: Size) -> Self {
        self.size = size;
        self
    }
}

/// `value` one `step` in `dir`, clamped to `range`, rounded to the step's decimals
/// (0.1 three times is 0.3, not 0.30000000000000004).
fn stepped(value: f64, dir: f64, step: f64, range: &RangeInclusive<f64>) -> f64 {
    let places = format!("{step}").split('.').nth(1).map_or(0, str::len) as i32;
    let scale = 10f64.powi(places);
    let next = ((value + dir * step) * scale).round() / scale;
    next.clamp(*range.start(), *range.end())
}

/// Whether a held button steps now. True on the press itself, then every [`REPEAT`]
/// once [`HOLD_DELAY`] has passed. Its start and last step are kept in egui's temp memory under `id`.
fn hold_step(ui: &egui::Ui, id: egui::Id, down: bool, pressed: bool) -> bool {
    let now = ui.input(|i| i.time);
    if !down {
        ui.data_mut(|d| d.remove_temp::<(f64, f64)>(id));
        return false;
    }
    ui.ctx().request_repaint_after(Duration::from_secs_f64(REPEAT));
    if pressed {
        ui.data_mut(|d| d.insert_temp(id, (now, now)));
        return true;
    }
    let (start, last) = ui.data(|d| d.get_temp::<(f64, f64)>(id)).unwrap_or((now, now));
    if now - start >= HOLD_DELAY && now - last >= REPEAT {
        ui.data_mut(|d| d.insert_temp(id, (start, now)));
        return true;
    }
    false
}

impl egui::Widget for Stepper<'_> {
    fn ui(self, ui: &mut egui::Ui) -> egui::Response {
        let Self { value, range, step, size } = self;
        let theme = Theme::of(ui);
        let enabled = ui.is_enabled();
        let h = size.height();
        let button = vec2(h + 12.0, h);
        let (rect, mut response) = ui.allocate_exact_size(vec2(2.0 * button.x, h), Sense::hover());
        let buttons = [
            Rect::from_min_size(rect.left_top(), button),
            Rect::from_min_size(pos2(rect.left() + button.x, rect.top()), button),
        ];
        let (lo, hi) = (*range.start(), *range.end());

        // Minus, then plus. Each is inert at its end of the range and while disabled.
        let mut next = *value;
        let mut live = [false; 2];
        let mut down = [false; 2];
        let mut focused = [false; 2];
        let mut ring = [false; 2];
        let mut held: Option<Response> = None;
        for (i, dir) in [-1.0, 1.0].into_iter().enumerate() {
            let at_end = if dir < 0.0 { *value <= lo } else { *value >= hi };
            let button_response = ui.interact(buttons[i], response.id.with(i), Sense::click());
            live[i] = enabled && !at_end;
            down[i] = live[i] && button_response.is_pointer_button_down_on();
            focused[i] = button_response.has_focus();
            ring[i] = focus::visible(ui, &button_response);
            if down[i] {
                held = Some(button_response.clone());
            }
            let pressed = down[i] && ui.input(|inp| inp.pointer.primary_pressed());
            let key = live[i] && focused[i] && ui.input(|inp| inp.key_pressed(Key::Enter) || inp.key_pressed(Key::Space));
            let repeat = live[i] && hold_step(ui, response.id.with(("hold", i)), down[i], pressed);
            if pressed || key || repeat {
                next = stepped(next, dir, step, &range);
            }
            let label = if dir < 0.0 { "Decrease" } else { "Increase" };
            button_response.widget_info(|| WidgetInfo::labeled(Role::Button, live[i], label));
        }
        if next != *value {
            *value = next;
            response.mark_changed();
        }

        // The whole glass presses while either button is held: press::rect on the held
        // child's response, moved onto the outer rect and id.
        let mut pressing = held.unwrap_or_else(|| response.clone());
        pressing.rect = rect;
        pressing.id = response.id;
        let drawn = press::rect(ui, &pressing, true);
        // Resting point -> drawn point, per axis (the glass stretches, not just scales).
        let map = |p: Pos2| {
            pos2(
                drawn.left() + (p.x - rect.left()) / rect.width() * drawn.width(),
                drawn.top() + (p.y - rect.top()) / rect.height() * drawn.height(),
            )
        };
        let fit = |r: Rect| Rect::from_min_max(map(r.min), map(r.max));
        // Icons and divider keep their size, scaled as the button label does.
        let scale = (drawn.width() / rect.width() * drawn.height() / rect.height()).sqrt();

        let painter = ui.painter().clone();
        glass::paint(&painter, drawn, f32::INFINITY, Tune::GLASS, theme.glass);

        let r = (drawn.height() / 2.0) as u8;
        for i in 0..2 {
            if down[i] {
                let corners = if i == 0 {
                    CornerRadius { nw: r, sw: r, ne: 0, se: 0 }
                } else {
                    CornerRadius { ne: r, se: r, nw: 0, sw: 0 }
                };
                painter.rect_filled(fit(buttons[i]), corners, theme.highlight);
            }
        }
        let divider = map(pos2(rect.left() + button.x, rect.center().y));
        painter.rect_filled(
            Rect::from_center_size(divider, vec2(1.0, 16.0) * scale),
            0.0,
            theme.separator,
        );
        for i in 0..2 {
            if ring[i] {
                painter.rect_stroke(fit(buttons[i]).shrink(2.0), CornerRadius::ZERO, Stroke::new(2.0, theme.ring), StrokeKind::Inside);
            }
            let color = if live[i] { theme.foreground } else { theme.muted };
            let stroke = Stroke::new(1.8 * scale, color);
            let centre = map(buttons[i].center());
            let origin = centre - vec2(ICON / 2.0, ICON / 2.0) * scale;
            let at = |x: f32, y: f32| origin + vec2(x, y) * scale;
            painter.line_segment([at(3.5, 8.0), at(12.5, 8.0)], stroke);
            if i == 1 {
                painter.line_segment([at(8.0, 3.5), at(8.0, 12.5)], stroke);
            }
        }
        response
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn steps_by_decimals_and_clamps_to_range() {
        let r = 0.0..=1.0;
        assert_eq!((0..3).fold(0.0, |v, _| stepped(v, 1.0, 0.1, &r)), 0.3);
        assert_eq!(stepped(0.95, 1.0, 0.1, &r), 1.0);
        assert_eq!(stepped(0.0, -1.0, 1.0, &r), 0.0);
    }
}
