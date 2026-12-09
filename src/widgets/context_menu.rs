//! Context menu (`.lg-context-menu`): an area whose right-click opens a card of `entries` at the pointer. Port of
//! liquidglass-web `src/components/context-menu.ts`. The card and its rows are [`menu::card`](super::menu).
//!
//! The card grows out of the point it was asked for, at upstream's open spring (600/46), and closes on a quicker one
//! (900/60). The area's children are drawn as they are: the right-click is read from the pointer, so it bubbles like
//! the DOM's `contextmenu`. Pressing outside, Escape or Tab closes it; the card turns back at the window's edges.
//!
//! ponytail: no touch hold to open (upstream's 500ms), no Menu key or Shift+F10, no close on scroll or resize,
//! no right-release to choose, no fade on close (it shrinks), no type-to-find.

use eframe::egui::{InnerResponse, PointerButton, Pos2, Rect, Ui, pos2, vec2};

use crate::spring::Spring;
use crate::widgets::menu::{self, CARD_W, CORNER, EDGE, Entry, Nav, OPEN, Place, height, turns};

/// Closing spring: upstream's `shape.tune(900, 60)`.
const CLOSE: (f32, f32) = (900.0, 60.0);

/// Open state, in egui memory under the area's id.
#[derive(Clone, Copy, Default)]
struct State {
    open: bool,
    /// Where it was asked for.
    at: Pos2,
    nav: Nav,
}

/// Wraps `add_contents`; right-click on it (anywhere inside, children included) opens the card.
pub struct ContextMenu<'a> {
    chosen: &'a mut Option<usize>,
    entries: &'a [Entry<'a>],
    enabled: bool,
}

impl<'a> ContextMenu<'a> {
    /// Chosen row: `*chosen = Some(index)`, and the response of [`show`](Self::show) changes.
    pub fn new(chosen: &'a mut Option<usize>, entries: &'a [Entry<'a>]) -> Self {
        Self {
            chosen,
            entries,
            enabled: true,
        }
    }

    /// `data-disabled`: no card; the area keeps the browser's own menu in upstream, and here it simply does nothing.
    pub fn enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }

    pub fn show<R>(self, ui: &mut Ui, add_contents: impl FnOnce(&mut Ui) -> R) -> InnerResponse<R> {
        // ponytail: an auto id, unstable if widgets are added before it in the same Ui (see menu.rs).
        let id = ui.auto_id_with("liquidglass::context_menu");
        let mut inner = ui.scope(|ui| add_contents(ui));
        let area = inner.response.rect;
        let mut st: State = ui.data(|d| d.get_temp(id)).unwrap_or_default();
        let (pointer, clicked, pressed) = ui.input(|i| {
            (
                i.pointer.interact_pos(),
                i.pointer.button_clicked(PointerButton::Secondary),
                i.pointer.any_pressed(),
            )
        });
        let screen = ui.ctx().content_rect();
        let h = height(self.entries);

        // Where the card lands: its corner on the point, turned back from the window's edges and kept on screen.
        let at = st.at;
        let end_x = turns(screen.right() - at.x, at.x - screen.left(), CARD_W);
        let end_y = turns(screen.bottom() - at.y, at.y - screen.top(), h);
        let x = if end_x { at.x - CARD_W } else { at.x };
        let y = if end_y { at.y - h } else { at.y };
        let x = x.clamp(screen.left() + EDGE, (screen.right() - EDGE - CARD_W).max(screen.left() + EDGE));
        let y = y.clamp(screen.top() + EDGE, (screen.bottom() - EDGE - h).max(screen.top() + EDGE));
        let full = Rect::from_min_size(pos2(x, y), vec2(CARD_W, h));

        if st.open && pressed && pointer.is_some_and(|p| !full.contains(p)) {
            st.open = false;
        }
        let asked = self.enabled && clicked;
        if let Some(p) = pointer.filter(|p| asked && area.contains(*p)) {
            st.open = true;
            st.at = p;
            st.nav = Nav::opened(self.entries);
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
        if st.open || t > 0.01 {
            // Grows from its corner on the point: the seed is a drop no smaller than its corners.
            let seed = (2.0 * CORNER).min(CARD_W).min(h);
            let g = shown.powf(1.45);
            let w = seed + (CARD_W - seed) * g;
            let hh = seed + (h - seed) * g;
            let left = if end_x { full.right() - w } else { full.left() };
            let top = if end_y { full.bottom() - hh } else { full.top() };
            let glass = Rect::from_min_size(pos2(left, top), vec2(w, hh));
            let place = Place {
                glass,
                full,
                shown,
                live: st.open,
            };
            let out = menu::card(ui.ctx(), id, place, self.entries, &mut st.nav);
            if let Some(i) = out.chosen {
                *self.chosen = Some(i);
                inner.response.mark_changed();
            }
            if out.close || out.chosen.is_some() {
                st.open = false;
            }
        }
        ui.data_mut(|d| d.insert_temp(id, st));
        inner
    }
}

#[cfg(test)]
mod tests {
    use crate::widgets::menu::{Entry, Item};

    #[test]
    fn opens_on_first_row() {
        let e = [Entry::Separator, Entry::Item(Item::new("x").disabled()), Entry::Item(Item::new("y"))];
        assert_eq!(super::Nav::opened(&e).highlight, 2);
    }
}
