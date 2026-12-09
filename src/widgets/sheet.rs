//! Sheet (`.lg-sheet`): a panel rising from the bottom of the window over a dimmed page, dragged between
//! snap heights. Port of liquidglass-web `src/components/sheet.ts` (the drag, snap and settle logic as there)
//! and `src/styles.css` `.lg-sheet*`; the modal part (`engine/modal.ts` `overlay`: Escape and a press on the
//! scrim close it) is inline.
//!
//! The panel is frosted, not bent (`sheet.ts` `bendsBackdrop: false`): [`PANEL`] has no bevel, 16pt frost.
//!
//! ponytail: no page scroll lock; no blurred edges on the content (`scrollEdges`), a plain ScrollArea; a drag starts
//! on the handle or bar only, never on the content, so scrolling never fights it; the active snap is internal
//! (starts at the first, no `data-snap`); without snap points it's half the window, not sized to its content;
//! no open/close events; the first opening isn't drawn ahead; no focus trap.

use eframe::egui::{
    self, Align2, Color32, CornerRadius, FontId, Key, Margin, Order, Pos2, Rect, Response, Role, Sense, Shadow, Stroke,
    StrokeKind, UiBuilder, WidgetInfo, pos2, vec2,
};

use crate::glass::{self, Tune};
use crate::spring::Spring;
use crate::theme::Theme;
use crate::widgets::button::{Button, Size};

/// A height the sheet rests at: a fraction of the window's height, or points.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Snap {
    Fraction(f32),
    Px(f32),
}

impl Snap {
    fn points(self, window: f32) -> f32 {
        match self {
            Self::Fraction(f) => f * window,
            Self::Px(px) => px,
        }
    }
}

// Settling of its own accord it doesn't overshoot; let go of, it has the drag's force to spend (`SETTLE`, `THROWN`).
const SETTLE: (f32, f32) = (380.0, 39.0);
const THROWN: (f32, f32) = (380.0, 31.0);
// Past the lowest stop, a share of the way to closed a slow drag must go to close it; a flick is this many px/s.
const CLOSE: f32 = 0.25;
const FLICK: f32 = 400.0;
// Full width: the panel hangs this far below the window's bottom edge, so springing past its rest shows no gap.
const TAIL: f32 = 96.0;
const BAR: f32 = 46.0;
/// Frosted, not bent: no bevel (depth 0), 16pt frost (`--lg-blur`).
const PANEL: Tune = Tune {
    depth: 0.0,
    max_depth: 0.0,
    bend: 0.0,
    blur: 16.0,
    ..Tune::GLASS
};

/// Sheet state in egui memory under its id.
#[derive(Clone, Copy)]
struct State {
    /// Vertical offset of the panel from its top with no translation, px.
    spring: Spring,
    /// Index of the stop it rests at.
    at: usize,
    /// Closed and out of sight: nothing drawn until it's opened again.
    gone: bool,
    /// Where the spring was when the drag began, while dragging.
    drag: Option<f32>,
    /// Speed of the last drag frame, px/s.
    speed: f32,
}

impl Default for State {
    fn default() -> Self {
        Self {
            spring: Spring::new(0.0, SETTLE.0, SETTLE.1),
            at: 0,
            gone: true,
            drag: None,
            speed: 0.0,
        }
    }
}

/// Builder for a sheet. Call [`Sheet::show`] each frame while it may be open.
pub struct Sheet<'a> {
    id: egui::Id,
    title: Option<&'a str>,
    snaps: Vec<Snap>,
    handle: bool,
    close_button: bool,
    dismissible: bool,
    full_width: bool,
}

impl<'a> Sheet<'a> {
    /// `id` tells sheets apart; keep it the same from frame to frame.
    pub fn new(id: impl std::hash::Hash + std::fmt::Debug) -> Self {
        Self {
            id: egui::Id::unique(id),
            title: None,
            snaps: vec![Snap::Fraction(0.5)],
            handle: true,
            close_button: false,
            dismissible: true,
            full_width: false,
        }
    }

    /// A bar along the top with the title in its middle.
    pub fn title(mut self, title: &'a str) -> Self {
        self.title = Some(title);
        self
    }

    /// Heights it rests at, lowest first. With more than one, the handle is a button that cycles them.
    pub fn snaps(mut self, snaps: impl Into<Vec<Snap>>) -> Self {
        self.snaps = snaps.into();
        self
    }

    /// The grabber at the top (default on).
    pub fn handle(mut self, handle: bool) -> Self {
        self.handle = handle;
        self
    }

    /// A close button in the bar's corner (default off).
    pub fn close_button(mut self, close_button: bool) -> Self {
        self.close_button = close_button;
        self
    }

    /// Escape and a press on the scrim close it (default on). The close button always does.
    pub fn dismissible(mut self, dismissible: bool) -> Self {
        self.dismissible = dismissible;
        self
    }

    /// Spans the window's bottom edge instead of floating in from it (default off).
    pub fn full_width(mut self, full_width: bool) -> Self {
        self.full_width = full_width;
        self
    }

    /// Draws the sheet over `ctx` while open or still on its way out. `open` goes false when it's closed by
    /// the user. Returns `None` while closed and out of sight.
    pub fn show<R>(self, ctx: &egui::Context, open: &mut bool, add_contents: impl FnOnce(&mut egui::Ui) -> R) -> Option<egui::InnerResponse<R>> {
        let id = self.id;
        let screen = ctx.content_rect();
        let (w, h) = (screen.width(), screen.height());
        let gap = if w >= 700.0 { 20.0 } else { 8.0 };
        let tail = if self.full_width { TAIL } else { 0.0 };
        let stops: Vec<f32> = if self.snaps.is_empty() {
            vec![h / 2.0]
        } else {
            self.snaps.iter().map(|s| s.points(h)).collect()
        };
        let n = stops.len();
        let tallest = stops.iter().copied().fold(0.0, f32::max);
        let body_h = if self.full_width { tallest } else { tallest.min(h - 2.0 * gap - 18.0) };
        let height = body_h + tail;
        let bottom = if self.full_width { h + TAIL } else { h - gap };
        let top = bottom - height;
        // Translation of each stop: the panel's top moves down by this much to show exactly that stop's height.
        let rests: Vec<f32> = stops.iter().map(|v| body_h - v.min(body_h)).collect();
        let closed = h - top + 48.0;
        let (x, width) = if self.full_width {
            (0.0, w)
        } else {
            let width = (w - 2.0 * gap).min(580.0);
            ((w - width) / 2.0, width)
        };
        let corner = if self.full_width { 28.0 } else { 36.0 };
        let panel_at = |y: f32| Rect::from_min_size(pos2(x, top + y), vec2(width, height));
        let has_bar = self.title.is_some() || self.close_button;
        let over = match (self.handle, has_bar) {
            (true, true) => 58.0,
            (false, true) => 52.0,
            (true, false) => 11.0,
            _ => 0.0,
        };
        // Grabber, bar and body within the panel, at its current offset.
        let parts = |panel: Rect| {
            let pill = Rect::from_center_size(pos2(panel.center().x, panel.top() + 8.5), vec2(36.0, 5.0));
            let bar = Rect::from_min_size(pos2(panel.left(), panel.top() + 6.0), vec2(panel.width(), BAR));
            let body = Rect::from_min_max(pos2(panel.left(), panel.top() + over), pos2(panel.right(), panel.bottom() - tail));
            (pill, bar, body)
        };

        let mut st: State = ctx.data(|d| d.get_temp(id)).unwrap_or_default();
        if self.dismissible && *open && ctx.input(|i| i.key_pressed(Key::Escape)) {
            *open = false;
        }
        if *open && st.gone {
            st = State {
                spring: Spring::new(closed, SETTLE.0, SETTLE.1),
                gone: false,
                ..st
            };
        }
        if !*open && st.drag.is_none() && (st.gone || st.spring.value >= closed - 8.0) {
            st.gone = true;
            ctx.data_mut(|d| d.insert_temp(id, st));
            return None;
        }
        st.at = st.at.min(n - 1);
        let dt = ctx.input(|i| i.stable_dt).max(1e-3);
        let reduced = ctx.global_style().animation_time == 0.0;

        let area = egui::Area::new(id.with("area"))
            .order(Order::Foreground)
            .fixed_pos(Pos2::ZERO)
            .constrain(false)
            .show(ctx, |ui| {
                let theme = Theme::of(ui);
                // Hit areas first, so the page under them takes nothing. The scrim, then the panel, then the parts.
                let scrim = ui.interact(screen, id.with("scrim"), Sense::click());
                let panel = panel_at(st.spring.value);
                let _ = ui.interact(panel, id.with("panel"), Sense::click());
                let (pill, bar_rect, _) = parts(panel);
                let grab = self.handle.then(|| {
                    let hit = Rect::from_min_max(pill.min - vec2(40.0, 8.0), pill.max + vec2(40.0, 10.0));
                    let grab = ui.interact(hit, id.with("grab"), Sense::click_and_drag());
                    grab.widget_info(|| WidgetInfo::labeled(Role::Button, true, "Resize"));
                    grab
                });
                let bar = has_bar.then(|| ui.interact(bar_rect, id.with("bar"), Sense::drag()));
                let parts_drag: Vec<&Response> = grab.iter().chain(bar.iter()).collect();

                // A drag of the handle or bar moves the sheet with the pointer, past its ends with rubber band.
                if parts_drag.iter().any(|r| r.drag_started()) {
                    st.drag = Some(st.spring.value);
                }
                let frame_dy: f32 = parts_drag.iter().map(|r| r.drag_delta().y).sum();
                let total = parts_drag.iter().find_map(|r| r.total_drag_delta()).map(|v| v.y);
                if let (Some(from), Some(dy)) = (st.drag, total) {
                    let top_stop = rests[n - 1];
                    let low = rests[0];
                    let room = height.max(1.0);
                    let mut next = from + dy;
                    if next < top_stop {
                        next = top_stop - band(top_stop - next, room);
                    } else if !self.dismissible && next > low {
                        next = low + band(next - low, room);
                    }
                    st.spring.set(next, true, None);
                    st.speed = frame_dy / dt;
                }
                if parts_drag.iter().any(|r| r.drag_stopped()) && st.drag.take().is_some() {
                    let (y, speed) = (st.spring.value, st.speed);
                    let (stiffness, damping) = if speed.abs() > FLICK { THROWN } else { SETTLE };
                    st.spring.tune(stiffness, damping);
                    match stop(&rests, closed, y, speed, self.dismissible) {
                        Some(i) => {
                            st.at = i;
                            st.spring.set(rests[i], false, Some(speed));
                        }
                        None => {
                            *open = false;
                            st.spring.set(closed, false, Some(speed));
                        }
                    }
                }
                // Moved by the snap, or by being opened or closed: go there, unless a drag has it.
                let target = if *open { rests[st.at] } else { closed };
                if st.drag.is_none() && st.spring.target != target {
                    st.spring.tune(SETTLE.0, SETTLE.1);
                    st.spring.set(target, reduced, None);
                }
                st.spring.step(dt);
                let y = st.spring.value;

                // The page dims as far as the sheet has come: from the last stop up, or from the lowest when there's one.
                let (clear, dim) = if n > 1 { (rests[n - 2], rests[n - 1]) } else { (closed, rests[0]) };
                let opacity = ((clear - y) / (clear - dim).max(1.0)).clamp(0.0, 1.0);
                let painter = ui.painter().clone();
                painter.rect_filled(screen, 0.0, Color32::from_black_alpha((51.0 * opacity) as u8));

                // The panel: a shadow, the frost, then its edge hairline. Everything after this is on top of the glass.
                let panel = panel_at(y);
                let (pill, bar_rect, body) = parts(panel);
                painter.add(
                    Shadow {
                        offset: [0, 12],
                        blur: 40,
                        spread: 0,
                        color: theme.shadow,
                    }
                    .as_shape(panel, corner),
                );
                glass::paint(&painter, panel, corner, PANEL, theme.glass);
                painter.rect_stroke(panel, CornerRadius::same(corner as u8), Stroke::new(0.5, theme.edge), StrokeKind::Inside);
                if self.handle {
                    painter.rect_filled(pill, CornerRadius::same(3), theme.track);
                }
                let mut close_clicked = false;
                if let Some(title) = self.title {
                    painter.text(bar_rect.center(), Align2::CENTER_CENTER, title, FontId::proportional(17.0), theme.foreground);
                }
                if self.close_button {
                    let at = Rect::from_center_size(pos2(bar_rect.right() - 24.0, bar_rect.center().y), vec2(28.0, 28.0));
                    let cross = |p: &egui::Painter, r: Rect, c: Color32| {
                        let (m, d) = (r.center(), 5.0);
                        let stroke = Stroke::new(1.8, c);
                        p.line_segment([m + vec2(-d, -d), m + vec2(d, d)], stroke);
                        p.line_segment([m + vec2(d, -d), m + vec2(-d, d)], stroke);
                    };
                    close_clicked = ui.put(at, Button::icon("Close", &cross).size(Size::Small)).clicked();
                }
                let out = ui
                    .scope_builder(UiBuilder::new().max_rect(body), |ui| {
                        egui::ScrollArea::vertical()
                            .auto_shrink([false, false])
                            .show(ui, |ui| egui::Frame::new().inner_margin(Margin::symmetric(20, 16)).show(ui, add_contents).inner)
                            .inner
                    })
                    .inner;

                // Presses and clicks are taken after the frame is drawn: the sheet moves from the next frame.
                let grab_clicked = grab.as_ref().is_some_and(|g| g.clicked());
                let scrim_clicked = scrim.clicked() && self.dismissible;
                if close_clicked || scrim_clicked {
                    *open = false;
                }
                if grab_clicked && n > 1 {
                    st.at = (st.at + 1) % n;
                }
                if st.spring.moving() || st.drag.is_some() || close_clicked || grab_clicked || scrim_clicked {
                    ui.ctx().request_repaint();
                }
                out
            });

        ctx.data_mut(|d| d.insert_temp(id, st));
        Some(egui::InnerResponse {
            inner: area.inner,
            response: area.response,
        })
    }
}

/// Rubber band past a stop: follows at a falling share of the drag, as a scroll view past its end (`band`).
fn band(past: f32, room: f32) -> f32 {
    (1.0 - 1.0 / ((past * 0.55) / room + 1.0)) * room
}

/// Where a drag let go at `y` settles, as an index into `rests` (lowest stop first, so decreasing), or `None` to
/// close. A flick goes to the next stop the way it was thrown; a slow drag to the nearest, or closes if it went past
/// `CLOSE` of the way to closed.
fn stop(rests: &[f32], closed: f32, y: f32, speed: f32, dismissible: bool) -> Option<usize> {
    let n = rests.len();
    if speed.abs() > FLICK {
        let next = if speed > 0.0 {
            (0..n).rev().find(|&i| rests[i] > y + 1.0)
        } else {
            (0..n).find(|&i| rests[i] < y - 1.0)
        };
        return match next {
            Some(i) => Some(i),
            None if speed < 0.0 => Some(n - 1),
            None if dismissible => None,
            None => Some(0),
        };
    }
    let low = rests[0];
    if dismissible && y - low > CLOSE * (closed - low) {
        return None;
    }
    (0..n).min_by(|&a, &b| (rests[a] - y).abs().total_cmp(&(rests[b] - y).abs()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stop_flick_slow_drag_and_close() {
        // Stops at 300 (lowest), 100 and 0 px above the rest, as rests: closed at 400.
        let rests = [300.0, 100.0, 0.0];
        assert_eq!(stop(&rests, 400.0, 100.0, 500.0, true), Some(0), "flick down: next lower stop");
        assert_eq!(stop(&rests, 400.0, 100.0, -500.0, true), Some(2), "flick up: next higher stop");
        assert_eq!(stop(&rests, 400.0, 280.0, 0.0, true), Some(0), "slow: nearest stop");
        assert_eq!(stop(&rests, 400.0, 330.0, 0.0, true), None, "slow past the close share: closes");
        assert_eq!(stop(&rests, 400.0, 330.0, 0.0, false), Some(0), "not dismissible: never closes");
    }

    #[test]
    fn rubber_band_stays_under_its_room() {
        assert!(band(1e6, 300.0) < 300.0);
        assert_eq!(band(0.0, 300.0), 0.0);
    }
}
