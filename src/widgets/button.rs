//! Button (`.lg-button`). Port of liquidglass-web `src/components/simple.ts` (`button`)
//! with the sizes, variants and states of `styles.css` `.lg-button`.
//!
//! [`Button::icon`]: icon-only circle (`data-icon`), the icon a paint callback like `Tab::icon`.
//! ponytail: no icon + label together, no width morph while loading, no drop shadow
//! or inner rim light, and disabled dims the label and solid fills but not the glass.

use eframe::egui::{
    self, Color32, FontId, Response, Role, Sense, Stroke, StrokeKind, TextWrapMode, Ui, WidgetInfo,
    emath::TSTransform, pos2, vec2,
};

use crate::glass::{self, Tune};
use crate::press;
use crate::theme::Theme;
use crate::widgets::glass_frame::with_alpha;
use crate::widgets::segments::IconFn;
use crate::widgets::spinner::{self, Size as SpinnerSize};

/// `data-size`: sm 28pt, md 32pt, lg 40pt (default: none set = lg).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Size {
    Small,
    Medium,
    #[default]
    Large,
}

impl Size {
    /// Height, side padding, font size in points.
    fn metrics(self) -> (f32, f32, f32) {
        match self {
            Self::Small => (28.0, 12.0, 13.0),
            Self::Medium => (32.0, 14.0, 13.0),
            Self::Large => (40.0, 16.0, 14.0),
        }
    }
}

/// Gap between the loading spinner and the label (`.lg-button` `gap`).
const GAP: f32 = 8.0;

pub struct Button<'a> {
    text: egui::WidgetText,
    icon: Option<IconFn<'a>>,
    size: Size,
    tint: Option<Color32>,
    filled: bool,
    destructive: bool,
    loading: bool,
}

impl<'a> Button<'a> {
    pub fn new(text: impl Into<egui::WidgetText>) -> Self {
        Self {
            text: text.into(),
            icon: None,
            size: Size::default(),
            tint: None,
            filled: false,
            destructive: false,
            loading: false,
        }
    }

    /// Icon-only: a circle as tall as the size, `icon` painted at half that, in the label's
    /// colour. `name` is for screen readers.
    pub fn icon(name: &str, icon: IconFn<'a>) -> Self {
        Self {
            icon: Some(icon),
            ..Self::new(name)
        }
    }

    pub fn size(mut self, size: Size) -> Self {
        self.size = size;
        self
    }

    /// `data-variant="filled"`: solid fill, white label. With [`Self::tint`], the tint is the fill.
    pub fn filled(mut self) -> Self {
        self.filled = true;
        self
    }

    /// `data-destructive`: red glass with a white label; filled, a solid red.
    pub fn destructive(mut self) -> Self {
        self.destructive = true;
        self
    }

    /// `--lg-tint`: the label's colour on glass, or the fill when [`Self::filled`].
    pub fn tint(mut self, tint: Color32) -> Self {
        self.tint = Some(tint);
        self
    }

    /// `data-loading`: a small spinner before the label, and clicks are eaten.
    pub fn loading(mut self, loading: bool) -> Self {
        self.loading = loading;
        self
    }
}

impl egui::Widget for Button<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        let theme = Theme::of(ui);
        let (height, pad, font) = self.size.metrics();
        let enabled = ui.is_enabled();
        let text = self.text.text().to_owned();
        let galley = self.text.into_galley(
            ui,
            Some(TextWrapMode::Extend),
            f32::INFINITY,
            FontId::proportional(font),
        );
        let spin = if self.loading {
            SpinnerSize::Small.points() + GAP
        } else {
            0.0
        };
        let width = if self.icon.is_some() {
            height
        } else {
            galley.size().x + 2.0 * pad + spin
        };
        let sense = if enabled && !self.loading {
            Sense::click()
        } else {
            Sense::hover()
        };
        let (_, response) = ui.allocate_exact_size(vec2(width, height), sense);
        response.widget_info(|| WidgetInfo::labeled(Role::Button, enabled, text.clone()));

        let live = response.enabled() && !self.loading;
        let hovered = live && response.hovered();
        let pressed = live && response.is_pointer_button_down_on();
        let drawn = press::rect(ui, &response, true);

        // Accent: the tint, else red for destructive, else the theme's fill for filled.
        let accent = self.tint.or(self.destructive.then_some(theme.destructive));
        let (solid, glass_tint, label) = if self.filled {
            (
                Some(press_shade(accent.unwrap_or(theme.fill), pressed, hovered)),
                None,
                Color32::WHITE,
            )
        } else if self.destructive && self.tint.is_none() {
            (
                None,
                Some(press_shade(
                    with_alpha(theme.destructive, 0.86),
                    pressed,
                    hovered,
                )),
                Color32::WHITE,
            )
        } else {
            let bg = if hovered || pressed {
                theme.glass_active
            } else {
                theme.glass
            };
            (None, Some(bg), accent.unwrap_or(theme.foreground))
        };
        // `.lg-button:disabled` opacity .35 (on the glass too, in upstream).
        let dim = if enabled { 1.0 } else { 0.35 };

        let painter = ui.painter();
        let radius = drawn.height() / 2.0;
        if let Some(fill) = solid {
            painter.rect_filled(drawn, radius, fill.gamma_multiply(dim));
        }
        if let Some(tint) = glass_tint {
            glass::paint(painter, drawn, f32::INFINITY, Tune::GLASS, tint);
            painter.rect_stroke(
                drawn,
                radius,
                Stroke::new(0.5, theme.edge),
                StrokeKind::Inside,
            );
        }
        if crate::focus::visible(ui, &response) {
            // outline 2pt, offset 2pt
            painter.rect_stroke(
                response.rect.expand(4.0),
                height / 2.0 + 4.0,
                Stroke::new(2.0, theme.ring),
                StrokeKind::Inside,
            );
        }

        // Label group [spinner GAP text] is centred on the resting rect; it moves and
        // scales with the pressed glass (`scale` = sqrt of the area ratio).
        let label = label.gamma_multiply(dim);
        let rest = response.rect;
        let scale = (drawn.width() / rest.width() * drawn.height() / rest.height()).sqrt();
        let text_size = galley.size();
        let group_left = -(text_size.x + spin) / 2.0;
        let text_at = drawn.center().to_vec2() + vec2(group_left + spin + text_size.x / 2.0, 0.0) * scale;
        // Galley laid out centred on the origin, then scaled about the origin and moved.
        let mut text = egui::Shape::galley(pos2(-text_size.x / 2.0, -text_size.y / 2.0), galley, label);
        text.transform(TSTransform::new(text_at, scale));
        if self.loading {
            ui.ctx().request_repaint();
            let side = SpinnerSize::Small.points();
            let at = drawn.center().to_vec2() + vec2(group_left + side / 2.0, 0.0) * scale;
            // spinner::paint draws from its rect alone, so scaling the rect scales its shapes.
            let rect = egui::Rect::from_center_size(at.to_pos2(), vec2(side, side) * scale);
            spinner::paint(painter, rect, label, ui.input(|i| i.time));
        }
        if let Some(icon) = self.icon {
            let side = height * 0.5 * scale;
            icon(painter, egui::Rect::from_center_size(drawn.center(), vec2(side, side)), label);
        } else {
            painter.add(text);
        }
        response
    }
}

/// Filled/destructive colour under the pointer: darker pressed, lighter hovered (`styles.css`).
fn press_shade(c: Color32, pressed: bool, hovered: bool) -> Color32 {
    if pressed {
        shade(c, Color32::BLACK, 0.15)
    } else if hovered {
        shade(c, Color32::WHITE, 0.12)
    } else {
        c
    }
}

/// `c` mixed toward `toward` by `t`, alpha kept.
fn shade(c: Color32, toward: Color32, t: f32) -> Color32 {
    let [r, g, b, a] = c.to_srgba_unmultiplied();
    let [tr, tg, tb, _] = toward.to_srgba_unmultiplied();
    let mix =
        |from: u8, to: u8| (f32::from(from) + (f32::from(to) - f32::from(from)) * t).round() as u8;
    Color32::from_rgba_unmultiplied(mix(r, tr), mix(g, tg), mix(b, tb), a)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn filled_darkens_when_pressed_and_lightens_when_hovered() {
        let fill = Color32::from_rgb(0, 136, 255);
        let darker = press_shade(fill, true, false).to_srgba_unmultiplied();
        let lighter = press_shade(fill, false, true).to_srgba_unmultiplied();
        assert!(darker[2] < fill.b() && lighter[0] > fill.r());
    }
}
