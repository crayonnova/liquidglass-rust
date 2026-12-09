//! Modal (`.lg-modal`). Port of liquidglass-web `src/components/modal.ts` (its bar, scroll and close button) and the
//! `.lg-modal-*` rules of `styles.css`. The scrim, spring and Escape are [`super::dialog`]'s `overlay`.
//!
//! ponytail: the body scrolls under the bar without upstream's edge fades; the title is regular weight (no bold face);
//! no footer pinned to the foot: put the buttons at the end of the content; the close button is always there.
//! ponytail: the body's height is last frame's content, as the card's is (see `dialog.rs`).

use eframe::egui::{self, Align2, Color32, FontId, Id, InnerResponse, Painter, Rect, ScrollArea, Stroke, Ui, UiBuilder, pos2, vec2};

use super::button::{Button, Size};
use super::dialog::{Card, MODAL_TUNE, overlay};
use crate::theme::Theme;

/// Bar height (`.lg-modal-bar` min-height 48).
const BAR: f32 = 48.0;
/// Body top: the bar, then 20 of padding.
const TOP: f32 = BAR + 20.0;
const PAD: f32 = 20.0;
/// Gap kept above and below the card (`max-height: calc(100% - 64px)`).
const MARGIN: f32 = 64.0;

/// A modal: a large glass card with a title bar, a close button and a body that scrolls.
/// Build it, then [`show`](Self::show) it every frame.
pub struct Modal<'a> {
    open: &'a mut bool,
    title: &'a str,
    dismissible: bool,
}

impl<'a> Modal<'a> {
    /// `open` is the modal's state, like `egui::Window::open`.
    pub fn new(open: &'a mut bool, title: &'a str) -> Self {
        Self {
            open,
            title,
            dismissible: true,
        }
    }

    /// Escape and a press outside close it (default). The close button always does.
    pub fn dismissible(mut self, dismissible: bool) -> Self {
        self.dismissible = dismissible;
        self
    }

    /// Shows it while `open`, and while it animates out. `add_contents` is the body, which scrolls.
    /// `None` while it's hidden.
    pub fn show<R>(self, ctx: &egui::Context, add_contents: impl FnOnce(&mut Ui) -> R) -> Option<InnerResponse<R>> {
        let Self { open, title, dismissible } = self;
        let card = Card {
            width: (ctx.content_rect().width() - 32.0).min(520.0),
            margin: MARGIN,
            corner: 16.0,
            tint: |t| t.surface,
            tune: MODAL_TUNE,
        };
        overlay(ctx, Id::unique(("liquidglass::modal", title)), open, dismissible, card, 96.0, |ui, card, open| {
            let theme = Theme::of(ui);
            // The body's room doesn't depend on the card's height, or it could never grow.
            let room = ui.ctx().content_rect().height() - MARGIN - TOP - PAD;
            let body = Rect::from_min_size(pos2(card.left() + PAD, card.top() + TOP), vec2(card.width() - 2.0 * PAD, room));
            let scrolled = ui.scope_builder(UiBuilder::new().max_rect(body), |ui| {
                ScrollArea::vertical().max_height(room).auto_shrink([false, true]).show(ui, add_contents)
            });
            let need = scrolled.inner.content_size.y.min(room) + TOP + PAD;

            // The bar lies over what scrolls under it, so it's drawn last.
            let bar = Rect::from_min_size(card.min, vec2(card.width(), BAR));
            ui.painter().text(pos2(bar.left() + PAD, bar.center().y), Align2::LEFT_CENTER, title, FontId::proportional(13.0), theme.foreground);
            let close = Rect::from_center_size(pos2(bar.right() - 24.0, bar.center().y), vec2(28.0, 28.0));
            if ui.put(close, Button::icon("Close", &cross).size(Size::Small)).clicked() {
                *open = false;
            }
            (need, scrolled.inner.inner)
        })
    }
}

/// The close cross, in the button's icon rect.
fn cross(painter: &Painter, rect: Rect, ink: Color32) {
    let (c, d) = (rect.center(), 4.5);
    let stroke = Stroke::new(1.75, ink);
    painter.line_segment([c + vec2(-d, -d), c + vec2(d, d)], stroke);
    painter.line_segment([c + vec2(d, -d), c + vec2(-d, d)], stroke);
}
