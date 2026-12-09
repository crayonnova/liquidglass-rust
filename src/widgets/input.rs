//! Text input and search (`.lg-input`, `.lg-search`). Port of liquidglass-web `src/components/simple.ts` (`input`).
//! Sizes, colours and states from `src/styles.css` (`.lg-input`, `.lg-input-icon`, `.lg-input-clear`, `.lg-input-trailing`).
//!
//! ponytail: no vibrant blend of placeholder and icon over a picture (`data-drawn`); the field's edge is a hairline only
//! (no inner shadow, no side shading); the clear disc's cross is `theme.glass`, not a cut-out showing the field.

use eframe::egui::{self, Align2, CornerRadius, FontId, Pos2, Rect, Sense, Stroke, StrokeKind, Vec2};

use crate::glass::{self, Tune};
use crate::theme::Theme;

/// `data-size`. `Default` is the unsized control.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Size {
    #[default]
    Default,
    Sm,
    Md,
    Lg,
}

impl Size {
    /// (height, horizontal padding, text size) in points. `pad` is the field's unsized padding.
    pub(crate) fn metrics(self, pad: f32) -> (f32, f32, f32) {
        match self {
            Self::Default => (40.0, pad, 14.0),
            Self::Sm => (28.0, 12.0, 13.0),
            Self::Md => (32.0, 14.0, 13.0),
            Self::Lg => (40.0, 16.0, 14.0),
        }
    }
}

/// `.lg-input` / `.lg-select` glass: generic glass with the field's own finish (`--lg-field-*`).
pub(crate) fn field_tune(theme: &Theme) -> Tune {
    Tune {
        saturate: theme.field_saturate,
        gain: theme.field_gain,
        rim: theme.field_shine,
        ..Tune::GLASS
    }
}

/// Pill corners for a field `height` tall, grown by `grow` points.
pub(crate) fn pill(height: f32, grow: f32) -> CornerRadius {
    CornerRadius::same((height / 2.0 + grow) as u8)
}

/// Hairline edge (`box-shadow: 0 0 0 0.5px`) and, focused, the 2px ring 2px out (`outline`).
pub(crate) fn field_frame(painter: &egui::Painter, theme: &Theme, rect: Rect, height: f32, focused: bool) {
    painter.rect_stroke(rect.expand(0.25), pill(height, 0.25), Stroke::new(0.5, theme.field_outline), StrokeKind::Middle);
    if focused {
        painter.rect_stroke(rect.expand(3.0), pill(height, 3.0), Stroke::new(2.0, theme.ring), StrokeKind::Middle);
    }
}

/// Clear shows while the field can be typed in and has text (`simple.ts` `sync`).
fn clear_visible(clearable: bool, text: &str, enabled: bool) -> bool {
    clearable && enabled && !text.is_empty()
}

/// A text field over glass. `search()` adds the magnifier, "Search" and a clear button.
pub struct Input<'a> {
    text: &'a mut String,
    size: Size,
    placeholder: &'a str,
    search: bool,
    clearable: Option<bool>,
    trailing: Option<&'a str>,
    enabled: bool,
    width: f32,
}

impl<'a> Input<'a> {
    pub fn new(text: &'a mut String) -> Self {
        Self {
            text,
            size: Size::Default,
            placeholder: "",
            search: false,
            clearable: None,
            trailing: None,
            enabled: true,
            width: 360.0,
        }
    }

    pub fn size(mut self, size: Size) -> Self {
        self.size = size;
        self
    }

    pub fn placeholder(mut self, text: &'a str) -> Self {
        self.placeholder = text;
        self
    }

    /// Search field: magnifier, "Search" placeholder, clear button.
    pub fn search(mut self) -> Self {
        self.search = true;
        self
    }

    /// Clear button while there's text. Default: on for search, off otherwise.
    pub fn clearable(mut self, clearable: bool) -> Self {
        self.clearable = Some(clearable);
        self
    }

    /// A key hint at the far end (`.lg-input-trailing kbd`).
    pub fn trailing(mut self, key: &'a str) -> Self {
        self.trailing = Some(key);
        self
    }

    /// Widest it gets (default 360); narrower when the space is.
    pub fn width(mut self, width: f32) -> Self {
        self.width = width;
        self
    }

    pub fn enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }
}

impl egui::Widget for Input<'_> {
    fn ui(self, ui: &mut egui::Ui) -> egui::Response {
        let theme = Theme::of(ui);
        let (height, pad, font) = self.size.metrics(14.0);
        let font = FontId::proportional(font);
        let width = ui.available_width().min(self.width);
        let (rect, surround) = ui.allocate_exact_size(Vec2::new(width, height), Sense::click());
        let field = surround.id.with("field");
        let focused = ui.memory(|m| m.has_focus(field));
        let (ink, hint_ink) = if self.enabled {
            (theme.foreground, theme.placeholder)
        } else {
            (theme.placeholder, theme.placeholder.gamma_multiply(0.5))
        };

        glass::paint(ui.painter(), rect, f32::INFINITY, field_tune(theme), theme.field_glass);
        field_frame(ui.painter(), theme, rect, height, focused);

        // Content, right to left from the padding: keycap, clear button; the field takes the rest.
        let left = rect.left() + pad;
        let mut text_left = left;
        let mut right = rect.right() - pad;
        if self.search {
            let icon = Rect::from_min_size(Pos2::new(left, rect.center().y - 8.0), Vec2::splat(16.0));
            let at = |x: f32, y: f32| icon.min + Vec2::new(x, y);
            let stroke = Stroke::new(1.2, hint_ink);
            ui.painter().circle_stroke(at(7.0, 7.25), 4.6, stroke);
            ui.painter().line_segment([at(10.4, 10.65), at(13.5, 13.75)], stroke);
            text_left += 16.0 + 10.0;
        }
        if let Some(key) = self.trailing {
            let text = ui.painter().layout_no_wrap(key.to_owned(), FontId::monospace(12.0), theme.muted);
            let keycap = Rect::from_min_max(
                Pos2::new(right - (text.size().x + 10.0).max(20.0), rect.center().y - 10.0),
                Pos2::new(right, rect.center().y + 10.0),
            );
            ui.painter().rect_filled(keycap, CornerRadius::same(6), theme.within);
            ui.painter().text(keycap.center(), Align2::CENTER_CENTER, key, FontId::monospace(12.0), theme.muted);
            right = keycap.left() - 6.0;
        }
        let clearable = self.clearable.unwrap_or(self.search);
        let clear = clear_visible(clearable, self.text, self.enabled).then(|| {
            // margin-inline-end: -10px; the 32px box's disc is 14px.
            Rect::from_min_max(Pos2::new(right + 10.0 - 32.0, rect.top()), Pos2::new(right + 10.0, rect.bottom()))
        });
        let text_right = clear.map_or(right, |c| c.left());

        let hint = if self.placeholder.is_empty() && self.search { "Search" } else { self.placeholder };
        let text_rect = Rect::from_min_max(Pos2::new(text_left, rect.top()), Pos2::new(text_right, rect.bottom()));
        let mut response = ui.put(
            text_rect,
            egui::TextEdit::singleline(&mut *self.text)
                .id(field)
                .frame(egui::Frame::NONE)
                .margin(egui::Margin::ZERO)
                .font(font)
                .text_color(ink)
                .hint_text(egui::RichText::new(hint).color(hint_ink))
                .interactive(self.enabled)
                .align(Align2::LEFT_CENTER),
        );
        if surround.clicked() {
            ui.memory_mut(|m| m.request_focus(field));
        }

        if let Some(clear) = clear {
            let disc = clear.center();
            let clicked = ui.interact(clear, surround.id.with("clear"), Sense::click()).clicked();
            ui.painter().circle_filled(disc, 7.0, theme.input_clear);
            let cross = Stroke::new(1.8, theme.glass);
            let arm = Vec2::splat(2.8);
            ui.painter().line_segment([disc - arm, disc + arm], cross);
            ui.painter().line_segment([disc + Vec2::new(arm.x, -arm.y), disc + Vec2::new(-arm.x, arm.y)], cross);
            if clicked {
                self.text.clear();
                response.mark_changed();
                ui.memory_mut(|m| m.request_focus(field));
            }
        }
        response
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clear_only_for_filled_enabled_clearable_fields() {
        assert!(clear_visible(true, "a", true));
        assert!(!clear_visible(true, "", true));
        assert!(!clear_visible(true, "a", false));
        assert!(!clear_visible(false, "a", true));
    }
}
