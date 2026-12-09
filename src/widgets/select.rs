//! Select (`.lg-select`). Port of liquidglass-web `src/components/select.ts`, which wraps a native `<select>`.
//! Sizes, colours and states from `src/styles.css` (`.lg-select`, its chevron svg).
//!
//! ponytail: the option list is egui's plain popup menu, not glass; disabled dims the label and chevron, not the glass;
//! no arrow-key stepping, click or Enter/Space opens the list.

use eframe::egui::{self, Align2, FontId, Pos2, Response, Sense, Stroke, Vec2};

use super::input::{Size, field_frame, field_tune};
use crate::glass;
use crate::theme::Theme;

/// Pick one of `options` (by index) on glass.
pub struct Select<'a> {
    selected: &'a mut usize,
    options: &'a [&'a str],
    size: Size,
    enabled: bool,
}

impl<'a> Select<'a> {
    pub fn new(selected: &'a mut usize, options: &'a [&'a str]) -> Self {
        Self {
            selected,
            options,
            size: Size::Default,
            enabled: true,
        }
    }

    pub fn size(mut self, size: Size) -> Self {
        self.size = size;
        self
    }

    pub fn enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }
}

impl egui::Widget for Select<'_> {
    fn ui(self, ui: &mut egui::Ui) -> Response {
        let theme = Theme::of(ui);
        let (height, pad, font) = self.size.metrics(16.0);
        let font = FontId::proportional(font);
        // Native select: as wide as its longest option, with 36px for the chevron.
        let widest = self
            .options
            .iter()
            .map(|option| ui.painter().layout_no_wrap((*option).to_owned(), font.clone(), theme.foreground).size().x)
            .fold(0.0, f32::max);
        let sense = if self.enabled { Sense::click() } else { Sense::hover() };
        let (rect, mut response) = ui.allocate_exact_size(Vec2::new(pad + widest + 36.0, height), sense);
        let focused = crate::focus::visible(ui, &response);
        let selected = *self.selected;

        glass::paint(ui.painter(), rect, f32::INFINITY, field_tune(theme), theme.field_glass);
        field_frame(ui.painter(), theme, rect, height, focused);

        let (ink, chevron) = if self.enabled {
            (theme.foreground, theme.muted)
        } else {
            (theme.foreground.gamma_multiply(0.4), theme.muted.gamma_multiply(0.4))
        };
        let label = self.options.get(selected).copied().unwrap_or("");
        ui.painter().text(Pos2::new(rect.left() + pad, rect.center().y), Align2::LEFT_CENTER, label, font.clone(), ink);
        // 16px chevron, 12px in from the right edge.
        let at = |x: f32, y: f32| Pos2::new(rect.right() - 28.0 + x, rect.center().y - 8.0 + y);
        let stroke = Stroke::new(1.8, chevron);
        ui.painter().line(vec![at(5.0, 6.5), at(8.0, 3.5), at(11.0, 6.5)], stroke);
        ui.painter().line(vec![at(5.0, 9.5), at(8.0, 12.5), at(11.0, 9.5)], stroke);

        let mut picked = None;
        if self.enabled {
            egui::Popup::menu(&response).width(rect.width()).show(|ui| {
                for (i, option) in self.options.iter().enumerate() {
                    if ui.selectable_label(i == selected, *option).clicked() {
                        picked = Some(i);
                        egui::Popup::close_all(ui.ctx());
                    }
                }
            });
        }
        if let Some(i) = picked {
            *self.selected = i;
            response.mark_changed();
        }
        response
    }
}
