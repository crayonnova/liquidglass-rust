//! Checkbox and radio (`.lg-checkbox`, `.lg-radio`). Port of liquidglass-web's CSS in
//! `src/styles.css` (upstream's markup and `indeterminate` hook: `src/components/simple.ts`).
//!
//! Empty, the box frosts what's behind it as a field does (glass with no bend); checked,
//! it's a solid fill with a white mark.
//!
//! ponytail: the 120ms colour and press-scale CSS transitions are instant; the mark's
//! line ends are butt, not round (egui strokes have no caps).

use std::sync::Arc;

use eframe::egui::{Color32, FontId, Galley, Rect, Response, Role, Sense, Shape, Stroke, StrokeKind, Ui, Vec2, Widget, WidgetInfo, pos2, vec2};

use crate::glass::{self, Tune};
use crate::theme::Theme;

const BOX: f32 = 20.0;
const GAP: f32 = 8.0;
const LABEL_SIZE: f32 = 14.0;
/// Corner radius of a checkbox; a radio is a circle.
const CHECKBOX_ROUND: f32 = 6.0;
/// `.lg-checkbox:active` / `.lg-radio input:active`.
const PRESS_SCALE: f32 = 0.92;
const DISABLED_ALPHA: f32 = 0.4;

/// A field's frost (`backdrop-filter: blur(8px) saturate(--lg-field-saturate)`), no bend.
fn field(theme: &Theme) -> Tune {
    Tune {
        depth: 0.0,
        max_depth: 0.0,
        bend: 0.0,
        dispersion: 0.0,
        blur: 8.0,
        zoom: 1.0,
        saturate: theme.field_saturate,
        gain: theme.field_gain,
        rim: 0.0,
    }
}

/// Lays out the box, then the label after it. Returns the box's rect, the label, and the row's response.
fn row(ui: &mut Ui, label: &str) -> (Rect, Option<Arc<Galley>>, Response) {
    let galley = (!label.is_empty()).then(|| {
        ui.painter()
            .layout_no_wrap(label.to_owned(), FontId::proportional(LABEL_SIZE), Color32::WHITE)
    });
    let width = BOX + galley.as_ref().map_or(0.0, |g| GAP + g.size().x);
    let height = galley.as_ref().map_or(BOX, |g| g.size().y.max(BOX));
    let (rect, response) = ui.allocate_exact_size(vec2(width, height), Sense::click());
    let boxed = Rect::from_center_size(pos2(rect.left() + BOX / 2.0, rect.center().y), Vec2::splat(BOX));
    (boxed, galley, response)
}

/// The box: frost or fill, hairlines, focus ring. `corner` = 6px, or half the box for a radio.
fn paint_box(ui: &Ui, rect: Rect, corner: f32, on: bool, enabled: bool, focused: bool) {
    let theme = Theme::of(ui);
    let painter = ui.painter();
    let alpha = if enabled { 1.0 } else { DISABLED_ALPHA };
    if on {
        painter.rect_filled(rect, corner, theme.fill.gamma_multiply(alpha));
    } else if enabled {
        glass::paint(painter, rect, corner, field(theme), theme.rail);
        painter.rect_stroke(rect, corner, Stroke::new(0.5, theme.edge), StrokeKind::Inside);
        painter.rect_stroke(rect, corner, Stroke::new(0.5, theme.field_outline), StrokeKind::Outside);
    } else {
        // ponytail: disabled, the frost is dropped (glass can't fade with the rest of the box).
        painter.rect_filled(rect, corner, theme.rail.gamma_multiply(alpha));
        painter.rect_stroke(rect, corner, Stroke::new(0.5, theme.edge), StrokeKind::Inside);
    }
    if focused {
        painter.rect_stroke(rect.expand(3.0), corner + 3.0, Stroke::new(2.0, theme.ring), StrokeKind::Middle);
    }
}

fn label(ui: &Ui, text: Option<Arc<Galley>>, boxed: Rect, enabled: bool) {
    if let Some(galley) = text {
        let at = pos2(boxed.right() + GAP, boxed.center().y - galley.size().y / 2.0);
        let colour = Theme::of(ui).foreground.gamma_multiply(if enabled { 1.0 } else { DISABLED_ALPHA });
        ui.painter().galley_with_override_text_color(at, galley, colour);
    }
}

/// The box's press shrink, `.lg-checkbox:active`.
fn pressed_rect(rect: Rect, response: &Response) -> Rect {
    let scale = if response.enabled() && response.is_pointer_button_down_on() { PRESS_SCALE } else { 1.0 };
    Rect::from_center_size(rect.center(), rect.size() * scale)
}

/// Checkbox with a label. `ui.add(Checkbox::new(&mut on, "Shuffle"))`.
pub struct Checkbox<'a> {
    checked: &'a mut bool,
    label: String,
    indeterminate: bool,
}

impl<'a> Checkbox<'a> {
    pub fn new(checked: &'a mut bool, label: impl Into<String>) -> Self {
        Self {
            checked,
            label: label.into(),
            indeterminate: false,
        }
    }

    /// A dash instead of the tick (upstream's `indeterminate` attribute).
    pub fn indeterminate(mut self, indeterminate: bool) -> Self {
        self.indeterminate = indeterminate;
        self
    }
}

impl Widget for Checkbox<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        let Self { checked, label: text, indeterminate } = self;
        let (boxed, galley, mut response) = row(ui, &text);
        let enabled = response.enabled();
        if response.clicked() {
            *checked = !*checked;
            response.mark_changed();
        }
        response.widget_info(|| {
            if indeterminate {
                WidgetInfo::labeled(Role::CheckBox, enabled, text.as_str())
            } else {
                WidgetInfo::selected(Role::CheckBox, enabled, *checked, text.as_str())
            }
        });

        let on = *checked || indeterminate;
        let rect = pressed_rect(boxed, &response);
        paint_box(ui, rect, CHECKBOX_ROUND, on, enabled, crate::focus::visible(ui, &response));
        let alpha = if enabled { 1.0 } else { DISABLED_ALPHA };
        let mark = Stroke::new(2.2, Color32::WHITE.gamma_multiply(alpha));
        let at = |x: f32, y: f32| rect.min + vec2(x, y) * (rect.width() / BOX);
        if indeterminate {
            ui.painter().line_segment([at(5.5, 10.0), at(14.5, 10.0)], mark);
        } else if *checked {
            ui.painter().add(Shape::line(vec![at(5.5, 10.5), at(8.5, 13.5), at(14.5, 6.5)], mark));
        }
        label(ui, galley, boxed, enabled);
        response
    }
}

/// Radio button with a label. Controlled by the caller:
/// `if ui.add(Radio::new(choice == A, "A")).clicked() { choice = A }`.
pub struct Radio {
    checked: bool,
    label: String,
}

impl Radio {
    pub fn new(checked: bool, label: impl Into<String>) -> Self {
        Self {
            checked,
            label: label.into(),
        }
    }
}

impl Widget for Radio {
    fn ui(self, ui: &mut Ui) -> Response {
        let Self { checked, label: text } = self;
        let (boxed, galley, response) = row(ui, &text);
        let enabled = response.enabled();
        response.widget_info(|| WidgetInfo::selected(Role::RadioButton, enabled, checked, text.as_str()));

        let rect = pressed_rect(boxed, &response);
        paint_box(ui, rect, BOX / 2.0, checked, enabled, crate::focus::visible(ui, &response));
        if checked {
            let alpha = if enabled { 1.0 } else { DISABLED_ALPHA };
            ui.painter().circle_filled(rect.center(), 3.5, Color32::WHITE.gamma_multiply(alpha));
        }
        label(ui, galley, boxed, enabled);
        response
    }
}
