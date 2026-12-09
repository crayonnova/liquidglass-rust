//! Generic glass surface (`.lg-glass`). Port of liquidglass-web `src/components/simple.ts`
//! (`glass`, which bends with `refraction.ts` `GLASS`) and its `styles.css` variants.
//!
//! ponytail: no `data-interactive` (press/hover on a card): use `Button` for that. The
//! frame is drawn before its content, so it's sized from last frame's content rect:
//! one frame late when the content changes size.

use eframe::egui::{self, Color32, Painter, Rect, Stroke, StrokeKind};

use crate::glass::{self, Tune};
use crate::theme::Theme;

/// `data-variant`: `Default` is `.lg-glass` alone (3pt frost).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Variant {
    #[default]
    Default,
    /// `data-variant="regular"`: 16pt frost, so anything behind it reads.
    Regular,
    /// `data-variant="clear"`: barely frosted, clear glass fill.
    Clear,
}

/// A pane of glass behind its content. `show` takes the content like `egui::Frame` does.
#[derive(Clone, Copy, Debug, Default)]
pub struct GlassFrame {
    variant: Variant,
    tint: Option<Color32>,
    corner: f32,
}

impl GlassFrame {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn variant(mut self, variant: Variant) -> Self {
        self.variant = variant;
        self
    }

    /// `--lg-tint`: the glass takes this colour and still shows what's behind it
    /// (86% of it on regular glass, 70% on clear).
    pub fn tint(mut self, tint: Color32) -> Self {
        self.tint = Some(tint);
        self
    }

    /// `border-radius` in points; `f32::INFINITY` = pill.
    pub fn corner(mut self, corner: f32) -> Self {
        self.corner = corner;
        self
    }

    /// Glass behind, then `add`'s content on top. Glass drawn from last frame's content rect.
    pub fn show<R>(
        self,
        ui: &mut egui::Ui,
        add: impl FnOnce(&mut egui::Ui) -> R,
    ) -> egui::InnerResponse<R> {
        let id = ui.scope_id().with("liquidglass::GlassFrame");
        let before: Option<Rect> = ui.data(|d| d.get_temp(id));
        if let Some(rect) = before {
            self.paint(ui.painter(), rect, Theme::of(ui));
        }
        let out = ui.scope(add);
        let rect = out.response.rect;
        ui.data_mut(|d| d.insert_temp(id, rect));
        if before != Some(rect) {
            ui.ctx().request_repaint();
        }
        out
    }

    fn paint(self, painter: &Painter, rect: Rect, theme: &Theme) {
        let (tune, base, tint_alpha) = match self.variant {
            Variant::Default => (Tune::GLASS, theme.glass, 0.86),
            Variant::Regular => (
                Tune {
                    blur: 16.0,
                    ..Tune::GLASS
                },
                theme.glass,
                0.86,
            ),
            Variant::Clear => (
                Tune {
                    blur: 0.5,
                    ..Tune::GLASS
                },
                theme.glass_clear,
                0.70,
            ),
        };
        let tint = self.tint.map_or(base, |c| with_alpha(c, tint_alpha));
        glass::paint(painter, rect, self.corner, tune, tint);
        let radius = self.corner.min(rect.height() / 2.0);
        painter.rect_stroke(
            rect,
            radius,
            Stroke::new(0.5, theme.edge),
            StrokeKind::Inside,
        );
    }
}

/// `c` at alpha `a` (0..1), colour kept.
pub(crate) fn with_alpha(c: Color32, a: f32) -> Color32 {
    let [r, g, b, _] = c.to_srgba_unmultiplied();
    Color32::from_rgba_unmultiplied(r, g, b, (a * 255.0).round() as u8)
}
