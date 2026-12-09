//! Toolbar, its groups, items and title (`.lg-toolbar`, `.lg-toolbar-group`,
//! `.lg-toolbar-item`, `.lg-toolbar-title`). Port of liquidglass-web `src/components/toolbar.ts`
//! and the matching `styles.css` rules.
//!
//! A group is one capsule of glass 36pt high. It's painted before its items, so the items sit on
//! it and it bends what's under it. Arrow keys, Home and End move focus along a group (upstream
//! moves along the whole toolbar).
//! ponytail: no flexible spacer (put trailing items in a right-to-left layout), no drop shadow,
//! item labels are regular weight (egui's default fonts have one weight), no right-to-left arrows.

use eframe::egui::{
    self, Align2, Color32, CornerRadius, FontId, InnerResponse, Key, Rect, Response, Role,
    RichText, Sense, Stroke, StrokeKind, TextWrapMode, Vec2, WidgetInfo, pos2, vec2,
};

use crate::focus;
use crate::glass::{self, Tune};
use crate::theme::Theme;
use crate::widgets::segments::IconFn;

/// `.lg-toolbar-group` height.
const GROUP_H: f32 = 36.0;
/// `.lg-toolbar-item` height inside a group of several items.
const ITEM_H: f32 = 28.0;
const ITEM_MIN_W: f32 = 36.0;
/// Each side of a text item (`padding: 0 8px`).
const ITEM_PAD: f32 = 8.0;
/// Between items, and at a group's ends (`gap: 4px; padding: 0 4px`).
const GAP: f32 = 4.0;
const ICON: f32 = 18.0;
const FONT: f32 = 13.0;

/// One button in a group: its label, or an icon with the label as its name.
#[derive(Clone, Copy)]
pub struct ToolbarItem<'a> {
    label: &'a str,
    icon: Option<IconFn<'a>>,
    selected: bool,
}

impl<'a> ToolbarItem<'a> {
    pub fn new(label: &'a str) -> Self {
        Self {
            label,
            icon: None,
            selected: false,
        }
    }

    /// Paints the icon instead of the label; the label stays the item's name (upstream's icon-only `aria-label`).
    pub fn icon(mut self, icon: IconFn<'a>) -> Self {
        self.icon = Some(icon);
        self
    }

    /// Held on (`aria-pressed`): a toggle that's on. Drawn darker, like the pressed item.
    pub fn selected(mut self, on: bool) -> Self {
        self.selected = on;
        self
    }

    fn width(&self, ui: &egui::Ui) -> f32 {
        if self.icon.is_some() {
            return ITEM_MIN_W;
        }
        let text = ui
            .painter()
            .layout_no_wrap(self.label.to_owned(), FontId::proportional(FONT), Color32::WHITE);
        (text.size().x + 2.0 * ITEM_PAD).max(ITEM_MIN_W)
    }
}

/// A capsule of glass holding its items. Alone, one item fills it.
pub struct ToolbarGroup<'a> {
    items: Vec<ToolbarItem<'a>>,
}

impl<'a> ToolbarGroup<'a> {
    pub fn new(items: impl IntoIterator<Item = ToolbarItem<'a>>) -> Self {
        Self {
            items: items.into_iter().collect(),
        }
    }

    /// Shows the group; returns the index of the item clicked this frame.
    pub fn show(self, ui: &mut egui::Ui) -> Option<usize> {
        let n = self.items.len();
        if n == 0 {
            return None;
        }
        let theme = Theme::of(ui);
        let (item_h, pad) = if n == 1 { (GROUP_H, 0.0) } else { (ITEM_H, GAP) };
        let widths: Vec<f32> = self.items.iter().map(|it| it.width(ui)).collect();
        let total = widths.iter().sum::<f32>() + GAP * (n - 1) as f32 + 2.0 * pad;
        let (rect, group) = ui.allocate_exact_size(vec2(total, GROUP_H), Sense::hover());

        // The field's finish, as `.lg-toolbar-group.lg-glass` takes `--lg-field-*`.
        let finish = Tune {
            saturate: theme.field_saturate,
            gain: theme.field_gain,
            rim: theme.field_shine,
            ..Tune::GLASS
        };
        glass::paint(ui.painter(), rect, f32::INFINITY, finish, theme.field_glass);

        let mut x = rect.left() + pad;
        let responses: Vec<Response> = widths
            .iter()
            .enumerate()
            .map(|(i, w)| {
                let r = Rect::from_min_size(pos2(x, rect.center().y - item_h / 2.0), vec2(*w, item_h));
                x += w + GAP;
                ui.interact(r, group.id.with(i), Sense::click())
            })
            .collect();

        let key = ui.input(|i| {
            [Key::ArrowLeft, Key::ArrowRight, Key::Home, Key::End]
                .into_iter()
                .find(|&k| i.key_pressed(k))
        });
        let from = responses.iter().position(|r| r.has_focus());
        if let Some(to) = from.zip(key).and_then(|(f, k)| step(f, n, k)) {
            responses[to].request_focus();
        }

        let radius = CornerRadius::same((item_h / 2.0) as u8);
        let painter = ui.painter();
        let mut clicked = None;
        for (i, (item, r)) in self.items.iter().zip(&responses).enumerate() {
            let fill = if item.selected || r.is_pointer_button_down_on() {
                theme.selection
            } else if r.hovered() {
                theme.hover
            } else {
                Color32::TRANSPARENT
            };
            painter.rect_filled(r.rect, radius, fill);
            match item.icon {
                Some(icon) => icon(painter, Rect::from_center_size(r.rect.center(), Vec2::splat(ICON)), theme.foreground),
                None => {
                    painter.text(
                        r.rect.center(),
                        Align2::CENTER_CENTER,
                        item.label,
                        FontId::proportional(FONT),
                        theme.foreground,
                    );
                }
            }
            r.widget_info(|| WidgetInfo::selected(Role::Button, true, item.selected, item.label));
            if focus::visible(ui, r) {
                painter.rect_stroke(r.rect, radius, Stroke::new(2.0, theme.ring), StrokeKind::Inside);
            }
            if r.clicked() {
                clicked = Some(i);
            }
        }
        clicked
    }
}

/// Row of groups and other items, 8pt apart and centred across (`.lg-toolbar`).
pub struct Toolbar;

impl Toolbar {
    pub fn show<R>(ui: &mut egui::Ui, add: impl FnOnce(&mut egui::Ui) -> R) -> InnerResponse<R> {
        ui.horizontal_centered(|ui| {
            ui.spacing_mut().item_spacing.x = 8.0;
            add(ui)
        })
    }
}

/// A window's title over a smaller, quieter line (`.lg-toolbar-title`): 15pt, and the subtitle at 11pt, muted.
/// ponytail: 15pt, not semibold (no weight in egui's default fonts).
pub struct ToolbarTitle<'a> {
    text: &'a str,
    subtitle: Option<&'a str>,
}

impl<'a> ToolbarTitle<'a> {
    pub fn new(text: &'a str) -> Self {
        Self { text, subtitle: None }
    }

    pub fn subtitle(mut self, text: &'a str) -> Self {
        self.subtitle = Some(text);
        self
    }
}

impl egui::Widget for ToolbarTitle<'_> {
    fn ui(self, ui: &mut egui::Ui) -> Response {
        let theme = Theme::of(ui);
        ui.horizontal(|ui| {
            ui.add_space(4.0);
            ui.vertical(|ui| {
                ui.spacing_mut().item_spacing.y = 0.0;
                let title = RichText::new(self.text).size(15.0).color(theme.foreground);
                ui.add(egui::Label::new(title).wrap_mode(TextWrapMode::Truncate));
                if let Some(sub) = self.subtitle {
                    let sub = RichText::new(sub).size(11.0).color(theme.muted);
                    ui.add(egui::Label::new(sub).wrap_mode(TextWrapMode::Truncate));
                }
            });
            ui.add_space(4.0);
        })
        .response
    }
}

/// Item to focus on an arrow, Home or End key, as segments.rs `step`: arrows wrap.
fn step(current: usize, len: usize, key: Key) -> Option<usize> {
    let last = len.checked_sub(1)?;
    Some(match key {
        Key::ArrowRight => (current + 1) % len,
        Key::ArrowLeft => (current + len - 1) % len,
        Key::Home => 0,
        Key::End => last,
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn arrows_wrap_within_group() {
        assert_eq!(step(2, 3, Key::ArrowRight), Some(0));
        assert_eq!(step(0, 3, Key::ArrowLeft), Some(2));
        assert_eq!(step(1, 3, Key::End), Some(2));
        assert_eq!(step(1, 3, Key::Space), None);
        assert_eq!(step(0, 0, Key::ArrowRight), None);
    }
}
