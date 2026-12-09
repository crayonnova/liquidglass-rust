//! Select (`.lg-select`). Port of liquidglass-web `src/components/select.ts`, which wraps a native `<select>`.
//! Sizes, colours and states from `src/styles.css` (`.lg-select`, its chevron svg).
//!
//! Opened, the glass keeps its width and grows on a [`Spring`] (upstream's menu-spring `REST`, `segments.ts`)
//! to show every option as a row, drawn over what's beneath it. It opens upward when there's no room below.
//!
//! ponytail: no chevron while open; the open glass corner is capped at 20pt, not a per-size radius;
//! Enter/Space press shows no hold (upstream's 120ms); a select key doesn't close with the picked row's focus ring.

use eframe::egui::{
    self, Align2, Color32, CornerRadius, FontId, Key, Modifiers, Order, Pos2, Rect, Response, Sense, Stroke, StrokeKind, Vec2,
};

use super::input::{Size, field_frame, field_tune};
use crate::glass;
use crate::spring::Spring;
use crate::theme::Theme;

/// Spring for the open/close growth: upstream's `REST` (`segments.ts`).
const STIFFNESS: f32 = 1024.0;
const DAMPING: f32 = 58.9;
/// Corner of the open glass, pt. Collapsed it is a pill: the shader clamps to half the short side.
const OPEN_CORNER: f32 = 20.0;

/// Open state, in egui memory under the select's id.
#[derive(Clone, Copy, Default)]
struct Menu {
    open: bool,
    /// Grows upward. Decided when opened, so it doesn't flip mid-animation.
    up: bool,
    /// Keyboard highlight.
    highlight: usize,
}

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
        let id = response.id;
        let focused = crate::focus::visible(ui, &response);
        let n = self.options.len();
        let mut menu: Menu = ui.data(|d| d.get_temp(id)).unwrap_or_default();
        let mut picked = None;

        // Opens upward when the list doesn't fit below.
        let up = ui.ctx().content_rect().bottom() - rect.bottom() < height * n as f32;
        let full_top = if menu.up { rect.bottom() - height * n as f32 } else { rect.top() };
        let full = Rect::from_min_size(Pos2::new(rect.left(), full_top), Vec2::new(rect.width(), height * n as f32));

        if self.enabled && n > 0 {
            // A click that egui also reports for Enter/Space must not toggle twice.
            let by_pointer = response.clicked() && ui.input(|i| i.pointer.any_released());
            if by_pointer {
                if menu.open {
                    menu.open = false;
                } else {
                    menu.open = true;
                    menu.up = up;
                    menu.highlight = *self.selected;
                }
            }
            if response.has_focus() {
                let enter = ui.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Enter));
                let space = ui.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Space));
                let (down, upkey, escape) = ui.input_mut(|i| {
                    (
                        i.consume_key(Modifiers::NONE, Key::ArrowDown),
                        i.consume_key(Modifiers::NONE, Key::ArrowUp),
                        i.consume_key(Modifiers::NONE, Key::Escape),
                    )
                });
                let select_key = enter || space;
                if !menu.open {
                    if select_key {
                        menu.open = true;
                        menu.up = up;
                        menu.highlight = *self.selected;
                    }
                } else {
                    if upkey {
                        menu.highlight = menu.highlight.saturating_sub(1);
                    }
                    if down {
                        menu.highlight = (menu.highlight + 1).min(n - 1);
                    }
                    if select_key {
                        picked = Some(menu.highlight);
                    }
                    if escape || select_key {
                        menu.open = false;
                    }
                }
            }
            // Pressing anywhere outside the open glass closes it.
            if menu.open && ui.input(|i| i.pointer.any_pressed()) {
                let inside = ui.input(|i| i.pointer.interact_pos()).is_some_and(|p| full.contains(p));
                if !inside {
                    menu.open = false;
                }
            }
        }

        let t = Spring::animate(
            ui,
            id.with("menu"),
            if menu.open { 1.0 } else { 0.0 },
            || Spring::new(0.0, STIFFNESS, DAMPING),
            |s| s.tune(STIFFNESS, DAMPING),
        );
        let open_height = height + (n as f32 - 1.0) * height * t.max(0.0);
        let showing = menu.open || t > 1e-3;
        let selected = *self.selected;

        if showing {
            let top = if menu.up { rect.bottom() - open_height } else { rect.top() };
            let glass_rect = Rect::from_min_size(Pos2::new(rect.left(), top), Vec2::new(rect.width(), open_height));
            let corner = (open_height / 2.0).min(OPEN_CORNER);
            let ink = theme.foreground;
            egui::Area::new(id.with("menu")).order(Order::Foreground).fixed_pos(glass_rect.min).show(ui.ctx(), |ui| {
                glass::paint(ui.painter(), glass_rect, corner, field_tune(theme), theme.field_glass);
                let painter = ui.painter();
                painter.rect_stroke(
                    glass_rect.expand(0.25),
                    CornerRadius::same(corner as u8),
                    Stroke::new(0.5, theme.field_outline),
                    StrokeKind::Middle,
                );
                if focused {
                    painter.rect_stroke(
                        glass_rect.expand(3.0),
                        CornerRadius::same((corner + 3.0) as u8),
                        Stroke::new(2.0, theme.ring),
                        StrokeKind::Middle,
                    );
                }
                // Rows are clipped to the glass while it's still growing.
                let clip = painter.with_clip_rect(glass_rect);
                for (i, option) in self.options.iter().enumerate() {
                    let row = Rect::from_min_size(
                        Pos2::new(glass_rect.left(), glass_rect.top() + i as f32 * height),
                        Vec2::new(glass_rect.width(), height),
                    );
                    if row.top() >= glass_rect.bottom() {
                        break;
                    }
                    let r = ui.interact(row, id.with(("option", i)), Sense::click());
                    if i == menu.highlight {
                        clip.rect_filled(row.shrink(4.0), CornerRadius::same(10), theme.selection);
                    } else if r.hovered() {
                        clip.rect_filled(row.shrink(4.0), CornerRadius::same(10), theme.hover);
                    }
                    clip.text(
                        Pos2::new(row.left() + pad, row.center().y),
                        Align2::LEFT_CENTER,
                        *option,
                        font.clone(),
                        ink,
                    );
                    if i == selected {
                        let at = |x: f32, y: f32| Pos2::new(row.right() - 22.0 + x, row.center().y + y);
                        clip.line(vec![at(-5.0, 0.0), at(-1.5, 3.5), at(5.0, -4.0)], Stroke::new(1.8, ink));
                    }
                    if r.clicked() {
                        picked = Some(i);
                        menu.open = false;
                    }
                }
            });
        } else {
            let (ink, chevron) = if self.enabled {
                (theme.foreground, theme.muted)
            } else {
                (theme.foreground.gamma_multiply(0.4), theme.muted.gamma_multiply(0.4))
            };
            glass::paint(ui.painter(), rect, f32::INFINITY, field_tune(theme), theme.field_glass);
            field_frame(ui.painter(), theme, rect, height, focused);
            let label = self.options.get(selected).copied().unwrap_or("");
            ui.painter().text(Pos2::new(rect.left() + pad, rect.center().y), Align2::LEFT_CENTER, label, font.clone(), ink);
            chevron_at(ui.painter(), rect, chevron);
        }

        if let Some(i) = picked {
            *self.selected = i;
            response.mark_changed();
            response.request_focus();
        }
        ui.data_mut(|d| d.insert_temp(id, menu));
        response
    }
}

/// 16px chevron, 12px in from the right edge.
fn chevron_at(painter: &egui::Painter, rect: Rect, ink: Color32) {
    let at = |x: f32, y: f32| Pos2::new(rect.right() - 28.0 + x, rect.center().y - 8.0 + y);
    let stroke = Stroke::new(1.8, ink);
    painter.line(vec![at(5.0, 6.5), at(8.0, 3.5), at(11.0, 6.5)], stroke);
    painter.line(vec![at(5.0, 9.5), at(8.0, 12.5), at(11.0, 9.5)], stroke);
}
