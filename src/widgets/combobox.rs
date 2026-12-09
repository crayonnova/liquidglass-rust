//! Combobox (`.lg-combobox`): a text field with a chevron, over a list of options on glass. Port of liquidglass-web
//! `src/components/combobox.ts` (its keys, its filter-as-you-type, its list that grows out of the field).
//! Sizes and states from `src/styles.css` (`.lg-combobox*`); the field's glass and frame are `Input`'s.
//!
//! The list grows out of the field on a [`Spring`] (upstream's `SPRING`, 1296/72), opens upward when there's no room
//! below, and shows the chosen option lit with a check. Typing filters it by label (case-insensitive substring).
//!
//! ponytail: the list grows in height from half its size rather than scaling with a fade, and closes the same way;
//! the lit row's plate jumps instead of sliding; no first-open pre-draw; no `filter` option or async items.
//! ponytail: the field is drawn here, not by `Input`, so its ring follows `focus::visible` and it keeps the 40pt right padding.
//! ponytail: "No results" is fixed text (no `data-empty`).

use eframe::egui::{
    self, Align2, CornerRadius, FontId, Key, Modifiers, Order, Pos2, Rect, Response, ScrollArea, Sense, Stroke, StrokeKind, UiBuilder, Vec2,
};

use super::input::{Size, field_frame, field_tune};
use crate::focus;
use crate::glass::{self, Tune};
use crate::spring::Spring;
use crate::theme::Theme;

/// Spring for the list's open/close: upstream's `SPRING` (critically damped, so no overshoot).
const STIFFNESS: f32 = 1296.0;
const DAMPING: f32 = 72.0;
/// Gap between field and list, pt (`GAP`).
const GAP: f32 = 6.0;
/// Most the list shows at once, pt; past that it scrolls.
const MAX_HEIGHT: f32 = 264.0;
/// One option's row, pt (`.lg-combobox-option` min-height), and the "No results" row.
const ROW: f32 = 32.0;
const EMPTY: f32 = 36.0;
/// The list's padding, pt (`.lg-combobox-list`), and its corner (`.lg-combobox-card`).
const PAD: f32 = 6.0;
const CORNER: f32 = 20.0;
/// The field's right padding, pt: room for the chevron (`.lg-combobox-field.lg-input`).
const RESERVE: f32 = 40.0;

/// Open state, in egui memory under the combobox's id.
#[derive(Clone, Default)]
struct Menu {
    open: bool,
    /// Opens upward. Decided when opened, so it doesn't flip mid-animation.
    up: bool,
    /// The user has typed: the list is filtered by the field's text until it's left.
    typed: bool,
    /// The field's text: the chosen label, or what's typed.
    text: String,
    /// Keyboard or pointer highlight.
    active: Option<usize>,
    /// Where the list was drawn last frame, to tell a press on it from one outside.
    card: Option<Rect>,
}

/// Pick one of `options` by typing or from a list on glass. `None` is nothing chosen.
pub struct Combobox<'a> {
    selected: &'a mut Option<usize>,
    options: &'a [&'a str],
    disabled: &'a [usize],
    placeholder: &'a str,
    size: Size,
    enabled: bool,
    width: f32,
}

impl<'a> Combobox<'a> {
    pub fn new(selected: &'a mut Option<usize>, options: &'a [&'a str]) -> Self {
        Self {
            selected,
            options,
            disabled: &[],
            placeholder: "",
            size: Size::Default,
            enabled: true,
            width: 360.0,
        }
    }

    pub fn placeholder(mut self, text: &'a str) -> Self {
        self.placeholder = text;
        self
    }

    pub fn size(mut self, size: Size) -> Self {
        self.size = size;
        self
    }

    /// Options (by index) that show in the list but can't be picked.
    pub fn disabled(mut self, options: &'a [usize]) -> Self {
        self.disabled = options;
        self
    }

    pub fn enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }

    /// Widest it gets (default 360); narrower when the space is.
    pub fn width(mut self, width: f32) -> Self {
        self.width = width;
        self
    }
}

/// Whether `label` holds `query`: case-insensitive, query trimmed (`holds` in combobox.ts).
fn holds(label: &str, query: &str) -> bool {
    label.to_lowercase().contains(&query.trim().to_lowercase())
}

/// Indices of the options listed: all, or those the typed text holds (nothing typed, or only spaces, lists all).
fn listed(options: &[&str], query: Option<&str>) -> Vec<usize> {
    match query {
        Some(q) if !q.trim().is_empty() => (0..options.len()).filter(|&i| holds(options[i], q)).collect(),
        _ => (0..options.len()).collect(),
    }
}

/// The text the list is filtered by, once the user has typed.
fn query(menu: &Menu) -> Option<&str> {
    menu.typed.then_some(menu.text.as_str())
}

/// The next enabled option after `current` among `shown`, wrapping. With none current: the first going down, the last going up.
fn step(shown: &[usize], disabled: &[usize], current: Option<usize>, down: bool) -> Option<usize> {
    let here: Vec<usize> = shown.iter().copied().filter(|i| !disabled.contains(i)).collect();
    let n = here.len();
    if n == 0 {
        return None;
    }
    let at = current.and_then(|c| here.iter().position(|&i| i == c));
    let next = match (at, down) {
        (None, true) => 0,
        (None, false) => n - 1,
        (Some(p), true) => (p + 1) % n,
        (Some(p), false) => (p + n - 1) % n,
    };
    Some(here[next])
}

/// The chosen option, unless it's disabled: where the list starts lit.
fn rest(selected: Option<usize>, disabled: &[usize]) -> Option<usize> {
    selected.filter(|i| !disabled.contains(i))
}

/// Room below and above the field in the window, less the gap and a margin.
fn room(ui: &egui::Ui, field: Rect) -> (f32, f32) {
    let screen = ui.ctx().content_rect();
    (screen.bottom() - field.bottom() - GAP - 8.0, field.top() - screen.top() - GAP - 8.0)
}

/// The list's height with `rows` options (or its "No results" row), padding included.
fn content(rows: usize) -> f32 {
    let inner = if rows == 0 { EMPTY } else { ROW * rows as f32 };
    inner + 2.0 * PAD
}

/// Opens the list lit on `active`, upward when it doesn't fit below the field.
fn open(menu: &mut Menu, ui: &egui::Ui, field: Rect, rows: usize, active: Option<usize>) {
    let (below, above) = room(ui, field);
    menu.up = below < content(rows) && above > below;
    menu.open = true;
    menu.active = active;
}

/// Picks option `i`: its label goes in the field and the list closes. Returns whether the choice changed.
fn choose(menu: &mut Menu, selected: &mut Option<usize>, options: &[&str], i: usize) -> bool {
    menu.open = false;
    menu.typed = false;
    menu.active = None;
    menu.text = options[i].to_owned();
    let changed = *selected != Some(i);
    *selected = Some(i);
    changed
}

/// Closes the list without a choice. Left emptied, the field has none; otherwise it goes back to the chosen label.
fn leave(menu: &mut Menu, selected: &mut Option<usize>, options: &[&str]) -> bool {
    menu.open = false;
    menu.typed = false;
    menu.active = None;
    let emptied = menu.text.trim().is_empty() && selected.is_some();
    if emptied {
        *selected = None;
    }
    menu.text = selected.and_then(|i| options.get(i)).copied().unwrap_or("").to_owned();
    emptied
}

impl egui::Widget for Combobox<'_> {
    fn ui(self, ui: &mut egui::Ui) -> Response {
        let theme = Theme::of(ui);
        let (height, pad, size) = self.size.metrics(14.0);
        let font = FontId::proportional(size);
        let list_font = FontId::proportional(14.0);
        let width = ui.available_width().min(self.width);
        let (rect, mut base) = ui.allocate_exact_size(Vec2::new(width, height), Sense::hover());
        let id = base.id;
        let field = id.with("field");
        let (enabled, options, disabled, selected) = (self.enabled, self.options, self.disabled, self.selected);
        let mut menu: Menu = ui.data(|d| d.get_temp(id)).unwrap_or_default();
        let mut changed = false;

        // The field shows the chosen label until the user types.
        if !menu.typed {
            menu.text = (*selected).and_then(|i| options.get(i)).copied().unwrap_or("").to_owned();
        }

        // Keys, while the field has focus: move the lit row, pick it, close (`key` in combobox.ts).
        let mut moved = false;
        if enabled && ui.memory(|m| m.has_focus(field)) {
            let (down, up, enter, escape) = ui.input_mut(|i| {
                (
                    i.consume_key(Modifiers::NONE, Key::ArrowDown),
                    i.consume_key(Modifiers::NONE, Key::ArrowUp),
                    menu.open && i.consume_key(Modifiers::NONE, Key::Enter),
                    menu.open && i.consume_key(Modifiers::NONE, Key::Escape),
                )
            });
            if (down || up) && !menu.open {
                let all = listed(options, None);
                open(&mut menu, ui, rect, all.len(), rest(*selected, disabled).or_else(|| step(&all, disabled, None, down)));
            } else if down || up {
                let shown = listed(options, query(&menu));
                menu.active = step(&shown, disabled, menu.active, down);
                moved = true;
            }
            if let Some(i) = menu.active.filter(|_| enter) {
                changed |= choose(&mut menu, selected, options, i);
            }
            if escape {
                changed |= leave(&mut menu, selected, options);
            }
        }

        // The field: glass, the text, the hint. A click on it opens the list.
        glass::paint(ui.painter(), rect, f32::INFINITY, field_tune(theme), theme.field_glass);
        let surround = ui.interact(rect, id.with("surround"), Sense::click());
        let (ink, hint) = if enabled {
            (theme.foreground, theme.placeholder)
        } else {
            (theme.placeholder, theme.placeholder.gamma_multiply(0.5))
        };
        let text_rect = Rect::from_min_max(Pos2::new(rect.left() + pad, rect.top()), Pos2::new(rect.right() - RESERVE, rect.bottom()));
        let mut text = menu.text.clone();
        let edit = ui.put(
            text_rect,
            egui::TextEdit::singleline(&mut text)
                .id(field)
                .frame(egui::Frame::NONE)
                .margin(egui::Margin::ZERO)
                .font(font.clone())
                .text_color(ink)
                .hint_text(egui::RichText::new(self.placeholder).color(hint))
                .interactive(enabled)
                .align(Align2::LEFT_CENTER),
        );
        if text != menu.text {
            // Typing filters the list and lights its first enabled match (combobox.ts `typing`).
            menu.text = text;
            menu.typed = true;
            let shown = listed(options, query(&menu));
            if !menu.open {
                open(&mut menu, ui, rect, shown.len(), None);
            }
            menu.active = if menu.text.trim().is_empty() { None } else { step(&shown, disabled, None, true) };
        }
        if enabled && (edit.clicked() || surround.clicked()) {
            ui.memory_mut(|m| m.request_focus(field));
            if !menu.open {
                let all = listed(options, None);
                open(&mut menu, ui, rect, all.len(), rest(*selected, disabled));
            }
        }

        // The chevron: a 28pt button at the field's end, turned over as the list opens.
        let toggle = Rect::from_center_size(Pos2::new(rect.right() - 20.0, rect.center().y), Vec2::splat(28.0));
        if enabled && ui.interact(toggle, id.with("toggle"), Sense::click()).clicked() {
            ui.memory_mut(|m| m.request_focus(field));
            if menu.open {
                changed |= leave(&mut menu, selected, options);
            } else {
                let all = listed(options, None);
                open(&mut menu, ui, rect, all.len(), rest(*selected, disabled));
            }
        }

        // Pressing outside the field and the list, or the field losing focus elsewhere, closes it.
        // Focus lost to a press on the list is won back: the list is for picking from.
        if menu.open {
            let (pressed, at) = ui.input(|i| (i.pointer.any_pressed(), i.pointer.interact_pos()));
            let hit = |r: Rect| at.is_some_and(|p| r.contains(p));
            let on_card = menu.card.is_some_and(&hit);
            let focused = ui.memory(|m| m.has_focus(field));
            if (pressed && !hit(rect) && !on_card) || (!focused && !on_card) {
                changed |= leave(&mut menu, selected, options);
            } else if !focused && on_card {
                ui.memory_mut(|m| m.request_focus(field));
            }
        }

        let t = Spring::animate(
            ui,
            id.with("menu"),
            if menu.open { 1.0 } else { 0.0 },
            || Spring::new(0.0, STIFFNESS, DAMPING),
            |s| s.tune(STIFFNESS, DAMPING),
        )
        .clamp(0.0, 1.0);

        let focus = focus::visible(ui, &edit);
        field_frame(ui.painter(), theme, rect, height, focus);
        let ink = if enabled { theme.foreground.gamma_multiply(0.6) } else { theme.foreground.gamma_multiply(0.18) };
        let angle = std::f32::consts::PI * t;
        let (sin, cos) = angle.sin_cos();
        let at_chevron = |x: f32, y: f32| toggle.center() + Vec2::new(x * cos - y * sin, x * sin + y * cos);
        ui.painter()
            .line(vec![at_chevron(-3.5, -1.5), at_chevron(0.0, 2.0), at_chevron(3.5, -1.5)], Stroke::new(1.75, ink));

        // The list: a card of glass under the field (or over it), its rows in a scroll area.
        menu.card = None;
        if menu.open || t > 1e-3 {
            let shown = listed(options, query(&menu));
            let (below, above) = room(ui, rect);
            let space = if menu.up { above } else { below };
            let full = content(shown.len()).min(MAX_HEIGHT).min(space.max(80.0));
            // Grows from half its height, out of the field's side.
            let h = full * (0.5 + 0.5 * t);
            let card = if menu.up {
                Rect::from_min_size(Pos2::new(rect.left(), rect.top() - GAP - h), Vec2::new(rect.width(), h))
            } else {
                Rect::from_min_size(Pos2::new(rect.left(), rect.bottom() + GAP), Vec2::new(rect.width(), h))
            };
            menu.card = Some(card);

            let (active, chosen, interactive, scroll) = (menu.active, *selected, menu.open, moved);
            let moving = ui.input(|i| i.pointer.delta() != Vec2::ZERO);
            let (mut hover, mut click) = (None, None);
            egui::Area::new(id.with("popup"))
                .order(Order::Foreground)
                .fixed_pos(card.min)
                .constrain(false)
                .interactable(interactive)
                .show(ui.ctx(), |ui| {
                    let corner = CORNER.min(card.height() / 2.0);
                    // Frosted a little more than generic glass (`.lg-menu-surface` `--lg-blur: 12px`).
                    glass::paint(ui.painter(), card, corner, Tune { blur: 12.0, ..Tune::GLASS }, theme.glass);
                    ui.painter()
                        .rect_stroke(card.expand(0.25), CornerRadius::same(corner as u8), Stroke::new(0.5, theme.edge), StrokeKind::Middle);
                    ui.scope_builder(UiBuilder::new().max_rect(card.shrink(PAD)), |ui| {
                        ScrollArea::vertical()
                            .id_salt(id.with("list"))
                            .auto_shrink([false, false])
                            .show(ui, |ui| {
                                if shown.is_empty() {
                                    let (row, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), EMPTY), Sense::hover());
                                    ui.painter().text(
                                        Pos2::new(row.left() + 12.0, row.center().y),
                                        Align2::LEFT_CENTER,
                                        "No results",
                                        list_font.clone(),
                                        theme.foreground.gamma_multiply(0.6),
                                    );
                                }
                                for &i in &shown {
                                    let off = disabled.contains(&i);
                                    let (row, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), ROW), Sense::hover());
                                    let r = ui.interact(row, id.with(("option", i)), if off { Sense::hover() } else { Sense::click() });
                                    if !off && moving && r.hovered() {
                                        hover = Some(i);
                                    }
                                    if !off && r.clicked() {
                                        click = Some(i);
                                    }
                                    if scroll && active == Some(i) {
                                        r.scroll_to_me(None);
                                    }
                                    let ink = if off { theme.foreground.gamma_multiply(0.38) } else { theme.foreground };
                                    if active == Some(i) {
                                        ui.painter().rect_filled(row, CornerRadius::same(14), theme.highlight);
                                    }
                                    ui.painter().text(
                                        Pos2::new(row.left() + 12.0, row.center().y),
                                        Align2::LEFT_CENTER,
                                        options[i],
                                        list_font.clone(),
                                        ink,
                                    );
                                    if chosen == Some(i) {
                                        // The check, a 16pt svg at the row's end: `m3.5 8.5 3 3 6-7`.
                                        let at = |x: f32, y: f32| Pos2::new(row.right() - 28.0 + x, row.center().y - 8.0 + y);
                                        ui.painter().line(vec![at(3.5, 8.5), at(6.5, 11.5), at(12.5, 4.5)], Stroke::new(1.75, ink));
                                    }
                                }
                            });
                    });
                });

            if let Some(i) = click {
                changed |= choose(&mut menu, selected, options, i);
                ui.memory_mut(|m| m.request_focus(field));
            } else if let Some(i) = hover {
                menu.active = Some(i);
            }
        }

        ui.data_mut(|d| d.insert_temp(id, menu));
        if changed {
            base.mark_changed();
        }
        base
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn typing_filters_case_insensitively_and_blank_lists_all() {
        let options = ["Apple", "Banana", "Cherry"];
        assert_eq!(listed(&options, None), vec![0, 1, 2]);
        assert_eq!(listed(&options, Some("  AN ")), vec![1]);
        assert_eq!(listed(&options, Some("   ")), vec![0, 1, 2]);
        assert_eq!(listed(&options, Some("zzz")), Vec::<usize>::new());
    }

    #[test]
    fn keys_skip_disabled_and_wrap() {
        let shown = [0, 1, 2, 3];
        let disabled = [1];
        assert_eq!(step(&shown, &disabled, None, true), Some(0));
        assert_eq!(step(&shown, &disabled, None, false), Some(3));
        assert_eq!(step(&shown, &disabled, Some(0), true), Some(2));
        assert_eq!(step(&shown, &disabled, Some(3), true), Some(0));
        assert_eq!(step(&shown, &disabled, Some(0), false), Some(3));
        assert_eq!(step(&[1], &[1], None, true), None);
    }
}
