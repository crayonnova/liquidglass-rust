//! Menu (`.lg-menu`): an icon button that grows into a card of rows. Port of liquidglass-web
//! `src/components/menu.ts` and the rows, plate and keys of `src/components/menu-rows.ts`.
//! [`context_menu`](super::context_menu) shares the card ([`card`]).
//!
//! Opened, the trigger's glass grows on a [`Spring`] (upstream's 600/46 open, 121/15.4 close) into a 200pt card.
//! Rows answer hover and the keys: arrows, Home/End move the plate, Enter/Space choose, Escape/Tab close.
//! Pressing outside closes it.
//!
//! ponytail: no drop/lean morph (menu.ts FALL/INSET/TILT) and no trigger glyph flying into the card: the glass
//! lerps from the trigger's rect. No press-drag-release to choose, no type-to-find, no first-open pre-draw.
//! ponytail: the state id is `auto_id_with`, unstable if widgets are added before it in the same `Ui`.

use eframe::egui::{
    self, Align2, Color32, CornerRadius, FontId, Key, Modifiers, Order, Painter, Rect, Response, Role, Sense, Stroke, StrokeKind,
    Ui, Vec2, WidgetInfo, pos2, vec2,
};

use crate::glass::{self, Tune};
use crate::spring::Spring;
use crate::theme::Theme;
use crate::widgets::button::Button;
use crate::widgets::segments::IconFn;

/// Card width (`.lg-menu-card` `width`), pt.
pub(crate) const CARD_W: f32 = 200.0;
/// Corner of the card's glass, pt (`border-radius: 20px`).
pub(crate) const CORNER: f32 = 20.0;
/// Padding inside the card (`.lg-menu-content`), pt.
const PAD: f32 = 6.0;
/// A row's height: min-height 32pt.
const ROW: f32 = 32.0;
/// A separator's height: 7pt margin, 0.5pt line, 7pt margin.
const SEP: f32 = 14.5;
/// Glass of the card: frosted further than generic glass (`--lg-blur: 12px`).
pub(crate) const CARD: Tune = Tune { blur: 12.0, ..Tune::GLASS };
/// `(stiffness, damping)` of the opening spring (menu.ts `createSpring`).
pub(crate) const OPEN: (f32, f32) = (600.0, 46.0);
/// Closing: back up more slowly than it came down, and through its start (menu.ts).
const CLOSE: (f32, f32) = (121.0, 15.4);
/// Space left on one side of the trigger before the card turns back, pt.
pub(crate) const EDGE: f32 = 8.0;
/// Trigger size: an icon-only large button.
const TRIGGER: f32 = 40.0;

/// A row of the card, or a line between rows. `Entry::Item`'s index in the slice is what `chosen` reports.
pub enum Entry<'a> {
    Item(Item<'a>),
    Separator,
}

impl Entry<'_> {
    /// The row's label, `""` for a separator.
    pub fn name(&self) -> &str {
        match self {
            Self::Item(item) => item.label,
            Self::Separator => "",
        }
    }
}

/// One row: a label, an optional icon (every row then gets the icons' column), a destructive or disabled look.
pub struct Item<'a> {
    label: &'a str,
    icon: Option<IconFn<'a>>,
    destructive: bool,
    disabled: bool,
}

impl<'a> Item<'a> {
    pub fn new(label: &'a str) -> Self {
        Self {
            label,
            icon: None,
            destructive: false,
            disabled: false,
        }
    }

    /// Painted at 18pt in a 20pt column, in the row's colour.
    pub fn icon(mut self, icon: IconFn<'a>) -> Self {
        self.icon = Some(icon);
        self
    }

    /// `data-destructive`: red label.
    pub fn destructive(mut self) -> Self {
        self.destructive = true;
        self
    }

    /// `disabled`: dimmed, skipped by the keys and the pointer.
    pub fn disabled(mut self) -> Self {
        self.disabled = true;
        self
    }
}

/// Which edge of the trigger the card lines up with (`data-align`).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Align {
    /// Right edges together (the default).
    #[default]
    End,
    Start,
}

/// Keyboard and hover position within the card: an entry's index, and whether the keys moved it.
#[derive(Clone, Copy, Default)]
pub(crate) struct Nav {
    pub highlight: usize,
    /// The plate shows for the keys; a pointer over a row shows it too.
    pub keys: bool,
}

impl Nav {
    /// Where a card lands when it opens: its first row.
    pub(crate) fn opened(entries: &[Entry]) -> Self {
        Self {
            highlight: first(entries).unwrap_or(0),
            keys: false,
        }
    }
}

/// What the card did this frame.
#[derive(Default)]
pub(crate) struct Out {
    pub chosen: Option<usize>,
    /// Escape or Tab.
    pub close: bool,
}

fn enabled(entries: &[Entry], i: usize) -> bool {
    matches!(entries.get(i), Some(Entry::Item(item)) if !item.disabled)
}

fn first(entries: &[Entry]) -> Option<usize> {
    (0..entries.len()).find(|&i| enabled(entries, i))
}

fn last(entries: &[Entry]) -> Option<usize> {
    (0..entries.len()).rev().find(|&i| enabled(entries, i))
}

/// The next enabled entry from `from`, forward or back, wrapping; `from` if none other is enabled.
pub(crate) fn step(entries: &[Entry], from: usize, forward: bool) -> usize {
    let n = entries.len();
    (1..=n)
        .map(|k| if forward { (from + k) % n } else { (from + n - k) % n })
        .find(|&i| enabled(entries, i))
        .unwrap_or(from)
}

/// Whether a card should open the other way: its side has `ahead` room and the other `behind`; it turns
/// only when it doesn't fit ahead and does behind.
pub(crate) fn turns(ahead: f32, behind: f32, len: f32) -> bool {
    ahead < len + EDGE && behind >= len + EDGE
}

/// The card's height: its padding and its rows.
pub(crate) fn height(entries: &[Entry]) -> f32 {
    2.0 * PAD
        + entries
            .iter()
            .map(|e| match e {
                Entry::Item(_) => ROW,
                Entry::Separator => SEP,
            })
            .sum::<f32>()
}

/// Each entry's rect inside the card laid out at `full`: a row, or a separator's band.
fn layout(entries: &[Entry], full: Rect) -> Vec<Rect> {
    let mut y = full.top() + PAD;
    entries
        .iter()
        .map(|e| {
            let (x0, x1, h) = match e {
                Entry::Item(_) => (full.left() + PAD, full.right() - PAD, ROW),
                // Margin 11pt on the sides.
                Entry::Separator => (full.left() + PAD + 11.0, full.right() - PAD - 11.0, SEP),
            };
            let rect = Rect::from_min_max(pos2(x0, y), pos2(x1, y + h));
            y += h;
            rect
        })
        .collect()
}

/// Where a card is drawn this frame.
pub(crate) struct Place {
    /// The glass as it is now: grown from the trigger or the pointer, so everything drawn is clipped to it.
    pub glass: Rect,
    /// The card at rest; its rows are laid out here.
    pub full: Rect,
    /// How far it has come, 0..1.
    pub shown: f32,
    /// Whether rows answer (it's open, not closing).
    pub live: bool,
}

/// The card, drawn over the page in a tooltip-order area, so the glass bends everything already painted.
pub(crate) fn card(ctx: &egui::Context, id: egui::Id, place: Place, entries: &[Entry], nav: &mut Nav) -> Out {
    let Place { glass, full, shown, live } = place;
    let mut out = Out::default();
    egui::Area::new(id.with("card"))
        .order(Order::Tooltip)
        .fixed_pos(glass.min)
        .interactable(live)
        .show(ctx, |ui| {
            let theme = Theme::of(ui);
            if live {
                let (down, up, home, end, enter, space, escape, tab) = ui.input_mut(|i| {
                    let mut key = |k: Key| i.consume_key(Modifiers::NONE, k);
                    (
                        key(Key::ArrowDown),
                        key(Key::ArrowUp),
                        key(Key::Home),
                        key(Key::End),
                        key(Key::Enter),
                        key(Key::Space),
                        key(Key::Escape),
                        key(Key::Tab),
                    )
                });
                out.close = escape || tab;
                if home || end || up || down {
                    nav.keys = true;
                    nav.highlight = if home {
                        first(entries)
                    } else if end {
                        last(entries)
                    } else {
                        Some(step(entries, nav.highlight, down))
                    }
                    .unwrap_or(nav.highlight);
                }
                if (enter || space) && enabled(entries, nav.highlight) {
                    out.chosen = Some(nav.highlight);
                }
            }

            let painter = ui.painter();
            let corner = CornerRadius::same(CORNER as u8);
            // Lifted off the page: a wide soft shadow under the glass (`--lg-shadow`, 0 12px 40px).
            painter.add(
                egui::epaint::Shadow {
                    offset: [0, 12],
                    blur: 40,
                    spread: 0,
                    color: theme.shadow,
                }
                .as_shape(glass, corner),
            );
            glass::paint(painter, glass, CORNER, CARD, theme.glass);
            painter.rect_stroke(glass, corner, Stroke::new(0.5, theme.edge), StrokeKind::Inside);

            // Rows fade in as the glass is mostly grown (menu.ts: content opacity from 0.3 to 0.7).
            let alpha = ((shown - 0.3) / 0.4).clamp(0.0, 1.0);
            let tint = |c: Color32| c.gamma_multiply(alpha);
            let rects = layout(entries, full);
            let icons = entries.iter().any(|e| matches!(e, Entry::Item(item) if item.icon.is_some()));

            // Hit-test first: a hovered row moves the plate, and the plate sits under the text.
            let mut hovered = false;
            let responses: Vec<Option<Response>> = entries
                .iter()
                .enumerate()
                .map(|(i, e)| match e {
                    Entry::Item(item) => {
                        let sense = if item.disabled { Sense::hover() } else { Sense::click() };
                        Some(ui.interact(rects[i], id.with(("row", i)), sense))
                    }
                    Entry::Separator => None,
                })
                .collect();
            for (i, r) in responses.iter().enumerate() {
                let Some(r) = r else { continue };
                if r.hovered() && enabled(entries, i) {
                    nav.highlight = i;
                    nav.keys = false;
                    hovered = true;
                }
                if r.clicked() && enabled(entries, i) {
                    out.chosen = Some(i);
                }
            }

            let clip = painter.with_clip_rect(glass);
            if live && (nav.keys || hovered) && enabled(entries, nav.highlight) {
                clip.rect_filled(rects[nav.highlight], 14.0, tint(theme.highlight));
            }
            for (i, e) in entries.iter().enumerate() {
                match e {
                    Entry::Separator => {
                        let y = rects[i].center().y;
                        clip.line_segment([pos2(rects[i].left(), y), pos2(rects[i].right(), y)], Stroke::new(0.5, tint(theme.separator)));
                    }
                    Entry::Item(item) => {
                        let row = rects[i];
                        let mut ink = if item.destructive { theme.destructive } else { theme.foreground };
                        if item.disabled {
                            ink = ink.gamma_multiply(0.38);
                        }
                        let ink = tint(ink);
                        // Left padding 12pt; the icons' column, 20pt and a 10pt gap, when any row has an icon.
                        let mut x = row.left() + 12.0;
                        if icons {
                            if let Some(icon) = item.icon {
                                let column = Rect::from_center_size(pos2(x + 10.0, row.center().y), vec2(18.0, 18.0));
                                icon(&clip, column, ink);
                            }
                            x += 30.0;
                        }
                        clip.text(pos2(x, row.center().y), Align2::LEFT_CENTER, item.label, FontId::proportional(14.0), ink);
                    }
                }
            }
        });
    out
}

/// Glass that comes out of the trigger: the trigger's rect and the card's, lerped by `shown`.
#[derive(Clone, Copy, Default)]
struct State {
    open: bool,
    /// Opens upward, decided when opened so it doesn't flip mid-animation.
    up: bool,
    nav: Nav,
    /// Whether the card was drawn last frame: the trigger's own glass is hidden while it's shown.
    visible: bool,
}

/// An icon button that opens a card of `entries`. Chosen row: `*chosen = Some(index)` and the response changes.
pub struct Menu<'a> {
    name: &'a str,
    chosen: &'a mut Option<usize>,
    entries: &'a [Entry<'a>],
    icon: Option<IconFn<'a>>,
    align: Align,
}

impl<'a> Menu<'a> {
    /// `name` is the trigger's name for screen readers and the key of its state: keep it unique on a page.
    pub fn new(name: &'a str, chosen: &'a mut Option<usize>, entries: &'a [Entry<'a>]) -> Self {
        Self {
            name,
            chosen,
            entries,
            icon: None,
            align: Align::default(),
        }
    }

    /// The trigger's glyph; default is an ellipsis.
    pub fn icon(mut self, icon: IconFn<'a>) -> Self {
        self.icon = Some(icon);
        self
    }

    pub fn align(mut self, align: Align) -> Self {
        self.align = align;
        self
    }
}

/// `…` as upstream's ellipsis svg: three dots on the middle line of a 16-unit box.
fn ellipsis(painter: &Painter, rect: Rect, color: Color32) {
    let scale = rect.width() / 16.0;
    for x in [3.0, 8.0, 13.0] {
        painter.circle_filled(rect.left_top() + vec2(x * scale, rect.height() / 2.0), 1.4 * scale, color);
    }
}

impl egui::Widget for Menu<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        let id = ui.auto_id_with("liquidglass::menu");
        let mut st: State = ui.data(|d| d.get_temp(id)).unwrap_or_default();
        let fallback: IconFn = &ellipsis;
        let icon = self.icon.unwrap_or(fallback);
        let mut response = if st.visible {
            // The trigger's glass steps aside for the card: same space, no paint, still clickable.
            let (_, r) = ui.allocate_exact_size(Vec2::splat(TRIGGER), Sense::click());
            r.widget_info(|| WidgetInfo::labeled(Role::Button, true, self.name));
            r
        } else {
            ui.add(Button::icon(self.name, icon))
        };
        let rest = response.rect;
        let screen = ui.ctx().content_rect();
        let h = height(self.entries);

        // While open, Enter/Space pick a row: the focused trigger must not take them as a click.
        let row_key = st.open && ui.input(|i| i.key_pressed(Key::Enter) || i.key_pressed(Key::Space));
        if response.clicked() && !row_key {
            st.open = !st.open;
            if st.open {
                st.up = turns(screen.bottom() - rest.top(), rest.bottom() - screen.top(), h);
                st.nav = Nav::opened(self.entries);
            }
        }
        let left = if self.align == Align::End { rest.right() - CARD_W } else { rest.left() };
        // Kept on screen: a trigger near an edge would push the card past it.
        let left = left.clamp(screen.left() + 8.0, (screen.right() - 8.0 - CARD_W).max(screen.left() + 8.0));
        let top = if st.up { rest.bottom() - h } else { rest.top() };
        let full = Rect::from_min_size(pos2(left, top), vec2(CARD_W, h));
        // A press outside both the trigger and the card closes it.
        if st.open && ui.input(|i| i.pointer.any_pressed()) {
            let at = ui.input(|i| i.pointer.interact_pos());
            if at.is_some_and(|p| !rest.contains(p) && !full.contains(p)) {
                st.open = false;
            }
        }

        let open = st.open;
        let t = Spring::animate(
            ui,
            id.with("morph"),
            if open { 1.0 } else { 0.0 },
            || Spring::new(0.0, OPEN.0, OPEN.1),
            |s| {
                let (k, d) = if open { OPEN } else { CLOSE };
                s.tune(k, d);
            },
        );
        let shown = t.clamp(0.0, 1.0);
        let showing = st.open || t > 0.01;
        if showing {
            let glass = rest.lerp_towards(&full, shown);
            let place = Place {
                glass,
                full,
                shown,
                live: st.open,
            };
            let out = card(ui.ctx(), id, place, self.entries, &mut st.nav);
            if let Some(i) = out.chosen {
                *self.chosen = Some(i);
                response.mark_changed();
            }
            if out.close || out.chosen.is_some() {
                st.open = false;
            }
        }
        st.visible = showing;
        ui.data_mut(|d| d.insert_temp(id, st));
        response
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rows() -> Vec<Entry<'static>> {
        vec![
            Entry::Item(Item::new("a")),
            Entry::Separator,
            Entry::Item(Item::new("b").disabled()),
            Entry::Item(Item::new("c")),
        ]
    }

    #[test]
    fn keys_skip_separators_and_disabled_rows_and_wrap() {
        let e = rows();
        assert_eq!(step(&e, 0, true), 3);
        assert_eq!(step(&e, 3, true), 0);
        assert_eq!(step(&e, 0, false), 3);
        assert_eq!(step(&e, 3, false), 0);
    }

    #[test]
    fn card_turns_only_when_it_fits_the_other_way() {
        assert!(turns(100.0, 300.0, 200.0));
        assert!(!turns(300.0, 100.0, 200.0));
        assert!(!turns(100.0, 100.0, 200.0));
    }
}
