//! Dialog (`.lg-dialog`). Port of liquidglass-web `src/components/dialog.ts` (the scrim and glass card, and its spring),
//! `src/engine/modal.ts` (Escape and a press outside close it) and the `.lg-dialog-*` rules of `styles.css`.
//! [`Modal`](super::modal::Modal) shares [`overlay`] below.
//!
//! The card is an `egui::Area` in `Order::Foreground`, so the page is already in the framebuffer when the glass copies it.
//!
//! ponytail: the card is as tall as last frame's content (the glass is painted before the content is laid out), so it lags a frame.
//! ponytail: the glass scales with the spring but the content only fades: egui can't scale laid-out widgets. The glass itself
//! doesn't fade either (the shader has no alpha), it just appears with its scale.
//! ponytail: no page scroll lock, no drawing ahead before the first opening, no surface when opened over another dialog,
//! no `[data-close]`: set `open` from the buttons' result. Actions aren't laid out in a row for you.
//! ponytail: titles are regular weight: default_fonts has no bold face.

use eframe::egui::{self, Color32, Id, InnerResponse, Key, Modifiers, Order, Rect, RichText, Sense, Stroke, StrokeKind, Ui, UiBuilder, vec2};

use crate::glass::{self, Tune};
use crate::spring::Spring;
use crate::theme::Theme;

/// Open and close springs: upstream's `card()` (`dialog.ts`). Closing is quicker.
const OPEN: (f32, f32) = (520.0, 42.0);
const CLOSE: (f32, f32) = (900.0, 60.0);
/// The scrim over the page (`--lg-scrim`).
const SCRIM: f32 = 0.2;

/// `.lg-dialog-card`: generic glass, frosted 16px.
const DIALOG_TUNE: Tune = Tune { blur: 16.0, ..Tune::GLASS };
/// `.lg-modal-card`: the surface, frosted 30px.
pub(crate) const MODAL_TUNE: Tune = Tune { blur: 30.0, ..Tune::GLASS };

/// How a card looks.
#[derive(Clone, Copy)]
pub(crate) struct Card {
    pub width: f32,
    /// Least gap kept above and below, as CSS `max-height: calc(100% - …)`.
    pub margin: f32,
    pub corner: f32,
    /// The glass's tint: generic glass or the surface.
    pub tint: fn(&Theme) -> Color32,
    pub tune: Tune,
}

/// Height the card takes: `height` kept between `min` and what the window allows.
pub(crate) fn fit(height: f32, min: f32, window: f32, margin: f32) -> f32 {
    height.clamp(min, (window - margin).max(min))
}

/// What Dialog and Modal share: the scrim, the spring, closing on Escape or a press outside, and the glass card.
/// `body` lays the contents out in the card (`rect`, as of this frame) and may close it through `open`. It returns the
/// height its contents need, which is the card's height next frame, and its own result.
/// Nothing is drawn once it's closed and the spring has come to rest.
pub(crate) fn overlay<R>(
    ctx: &egui::Context,
    id: Id,
    open: &mut bool,
    dismissible: bool,
    card: Card,
    min_height: f32,
    body: impl FnOnce(&mut Ui, Rect, &mut bool) -> (f32, R),
) -> Option<InnerResponse<R>> {
    let spring = id.with("spring");
    let height_key = id.with("height");
    let travel = ctx.data(|d| d.get_temp::<Spring>(spring)).map_or(0.0, |s| s.value);
    if !*open && travel <= 1e-3 {
        return None;
    }
    let screen = ctx.content_rect();
    let stored = ctx.data(|d| d.get_temp::<f32>(height_key)).unwrap_or(min_height);
    let height = fit(stored, min_height, screen.height(), card.margin);
    let rect = Rect::from_center_size(screen.center(), vec2(card.width, height));

    let area = egui::Area::new(id).order(Order::Foreground).fixed_pos(screen.min).show(ctx, |ui| {
        let theme = Theme::of(ui);
        let (target, (stiffness, damping)) = if *open { (1.0, OPEN) } else { (0.0, CLOSE) };
        let t = Spring::animate(ui, spring, target, || Spring::new(0.0, OPEN.0, OPEN.1), |s| s.tune(stiffness, damping));

        // Blocks the page under the scrim. Widgets drawn later in the card take their clicks first.
        ui.interact(screen, id.with("scrim"), Sense::click());
        ui.painter().rect_filled(screen, 0.0, Color32::from_black_alpha((255.0 * SCRIM * t.clamp(0.0, 1.0)) as u8));

        // `travel > 0`: shown last frame, so the click that opened it is not an outside click.
        if *open && dismissible && travel > 0.0 {
            let escape = ui.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Escape));
            let outside = ui.input(|i| i.pointer.primary_clicked() && i.pointer.latest_pos().is_some_and(|p| !rect.contains(p)));
            if escape || outside {
                *open = false;
            }
        }

        // dialog.ts: scale 0.92 → 1 with the spring, opacity min(1, t / 0.6).
        let glass_rect = Rect::from_center_size(rect.center(), rect.size() * (0.92 + 0.08 * t));
        let alpha = (t / 0.6).clamp(0.0, 1.0);
        let painter = ui.painter();
        painter.add(
            egui::Shadow {
                offset: [0, 16],
                blur: 48,
                spread: 0,
                color: theme.shadow,
            }
            .as_shape(glass_rect, card.corner),
        );
        glass::paint(painter, glass_rect, card.corner, card.tune, (card.tint)(theme));
        painter.rect_stroke(glass_rect, card.corner, Stroke::new(0.5, theme.edge), StrokeKind::Inside);

        let inner = ui.scope_builder(UiBuilder::new().max_rect(rect), |ui| {
            ui.multiply_opacity(alpha);
            body(ui, rect, open)
        });
        let (need, value) = inner.inner;
        ui.ctx().data_mut(|d| d.insert_temp(height_key, need));
        value
    });
    Some(area)
}

/// A dialog: a small glass card over a scrim. Build it, then [`show`](Self::show) it every frame.
pub struct Dialog<'a> {
    open: &'a mut bool,
    title: &'a str,
    description: Option<&'a str>,
    dismissible: bool,
}

impl<'a> Dialog<'a> {
    /// `open` is the dialog's state, like `egui::Window::open`.
    pub fn new(open: &'a mut bool, title: &'a str) -> Self {
        Self {
            open,
            title,
            description: None,
            dismissible: true,
        }
    }

    /// Text under the title.
    pub fn description(mut self, text: &'a str) -> Self {
        self.description = Some(text);
        self
    }

    /// Escape and a press outside close it (default). `false` for an alert: only its buttons close it.
    pub fn dismissible(mut self, dismissible: bool) -> Self {
        self.dismissible = dismissible;
        self
    }

    /// Shows it while `open`, and while it animates out. `add_contents` goes under the description and returns
    /// what its buttons decided. `None` while it's hidden.
    pub fn show<R>(self, ctx: &egui::Context, add_contents: impl FnOnce(&mut Ui) -> R) -> Option<InnerResponse<R>> {
        let Self {
            open,
            title,
            description,
            dismissible,
        } = self;
        let card = Card {
            width: (ctx.content_rect().width() - 32.0).min(300.0),
            margin: 32.0,
            corner: 26.0,
            tint: |t| t.glass,
            tune: DIALOG_TUNE,
        };
        overlay(ctx, Id::unique(("liquidglass::dialog", title)), open, dismissible, card, 96.0, |ui, card, _open| {
            // `.lg-dialog-card` padding: 20 top, 16 sides and bottom.
            let inner = Rect::from_min_max(card.min + vec2(16.0, 20.0), card.max - vec2(16.0, 16.0));
            let used = ui.scope_builder(UiBuilder::new().max_rect(inner), |ui| {
                ui.label(RichText::new(title).size(13.0).strong());
                if let Some(text) = description {
                    ui.add_space(8.0);
                    ui.label(RichText::new(text).size(13.0));
                }
                ui.add_space(16.0);
                add_contents(ui)
            });
            (used.response.rect.height() + 36.0, used.inner)
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn card_height_stays_between_min_and_window() {
        assert_eq!(fit(500.0, 96.0, 400.0, 32.0), 368.0);
        assert_eq!(fit(10.0, 96.0, 400.0, 32.0), 96.0);
        assert_eq!(fit(200.0, 96.0, 400.0, 32.0), 200.0);
    }
}
