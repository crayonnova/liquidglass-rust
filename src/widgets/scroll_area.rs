//! Scroll area with edges (`.lg-scroll-area`, `.lg-scroll-edge`). Port of liquidglass-web
//! `src/components/scroll-area.ts` and the edge logic of `src/engine/scroll.ts`.
//!
//! Content starts below a `bar` at the top (and above a `foot` at the bottom) and scrolls up
//! under it. What passes under the bar is blurred there, and only while there's something to scroll.
//! ponytail: one blur band per edge, hard at its lower end; upstream fades four layers out there
//! (no line where it ends). Add layers at blur 2/4/6/10 when that line shows.
//! ponytail: one blur strength (6pt), no per-layer softness, no WebKit backdrop path, no scroller
//! overlay (egui's own scrollbar stays where it is).

use eframe::egui::{self, Color32, Rect, pos2, vec2};

use crate::glass::{self, Tune};

/// Blur of the edge bands, in points: upstream's 2-10pt layers, one mid value.
const BLUR: f32 = 6.0;

/// Vertical scroll area whose top and bottom edges blur what scrolls under them.
#[derive(Clone, Copy, Debug, Default)]
pub struct ScrollArea {
    bar: f32,
    foot: f32,
}

impl ScrollArea {
    pub fn new() -> Self {
        Self::default()
    }

    /// Depth of what lies over the top, in points: content starts this far down and blurs under it.
    pub fn bar(mut self, px: f32) -> Self {
        self.bar = px;
        self
    }

    /// Depth of what lies over the bottom, in points.
    pub fn foot(mut self, px: f32) -> Self {
        self.foot = px;
        self
    }

    /// Shows the content; the edges are drawn over it once it's laid out.
    pub fn show<R>(
        self,
        ui: &mut egui::Ui,
        add: impl FnOnce(&mut egui::Ui) -> R,
    ) -> egui::scroll_area::ScrollAreaOutput<R> {
        let out = egui::ScrollArea::vertical()
            .auto_shrink([false, false])
            .show(ui, |ui| {
                ui.add_space(self.bar);
                let inner = add(ui);
                ui.add_space(self.foot);
                inner
            });
        // Nothing to scroll, nothing under the edges: no blur (upstream draws none either).
        if out.content_size.y > out.inner_rect.height() {
            let area = out.inner_rect;
            let blur = Tune {
                depth: 0.0,
                bend: 0.0,
                dispersion: 0.0,
                zoom: 1.0,
                saturate: 1.0,
                gain: 1.0,
                rim: 0.0,
                blur: BLUR,
                ..Tune::GLASS
            };
            let painter = ui.painter();
            if self.bar > 0.0 {
                let top = Rect::from_min_size(area.min, vec2(area.width(), self.bar.min(area.height())));
                glass::paint(painter, top, 0.0, blur, Color32::TRANSPARENT);
            }
            if self.foot > 0.0 {
                let depth = self.foot.min(area.height());
                let bottom = Rect::from_min_max(pos2(area.left(), area.bottom() - depth), area.right_bottom());
                glass::paint(painter, bottom, 0.0, blur, Color32::TRANSPARENT);
            }
        }
        out
    }
}
