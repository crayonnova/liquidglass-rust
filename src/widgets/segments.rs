//! Segmented control and tab bar (`.lg-segmented`, `.lg-tab-bar`). Port of liquidglass-web
//! `src/components/segments.ts` and its `styles.css` rules.
//!
//! Held, the selection lifts into a clear glass lens painted after the labels, so it bends them.
//! No focus ring (tester: none on segments). ponytail: segments fit their label (upstream: equal slots) so
//! the selection's width has something to morph between. No 6px drag threshold: the pill follows
//! the pointer from the press, and release selects the segment under it.

use std::sync::Arc;

use eframe::egui::{
    self, Align2, Color32, CornerRadius, FontId, Galley, Key, Rect, Response, Role, Sense,
    Vec2, WidgetInfo, pos2,
};

use crate::glass::{self, Tune};
use crate::press;
use crate::spring::Spring;
use crate::theme::Theme;

/// `REST` in segments.ts: the slide and the lift, as (stiffness, damping).
const SLIDE: (f32, f32) = (1024.0, 58.9);
const LIFT: (f32, f32) = (676.0, 47.8);
/// `DRAG` in segments.ts: the same two while the pointer holds the selection.
const SLIDE_DRAG: (f32, f32) = (2500.0, 94.0);
const LIFT_DRAG: (f32, f32) = (576.0, 44.2);
/// The held selection's lens, tab bar and segmented alike: the slider thumb's
/// bend (tester's pick over upstream's `LENS`/`SEGMENT_LENS`), without its zoom.
const LENS: Tune = Tune {
    zoom: 1.0,
    ..Tune::SLIDER
};

/// `--lg-control-size` on a segmented control (styles.css).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Size {
    Sm,
    #[default]
    Md,
    Lg,
}

impl Size {
    fn height(self) -> f32 {
        match self {
            Self::Sm => 28.0,
            Self::Md => 32.0,
            Self::Lg => 40.0,
        }
    }
}

/// Paints an icon into the given rect (about 26px square) in the given colour.
pub type IconFn<'a> = &'a dyn Fn(&egui::Painter, Rect, Color32);

/// One choice: a label, and for a tab bar an optional icon painted above it.
#[derive(Clone, Copy)]
pub struct Tab<'a> {
    label: &'a str,
    icon: Option<IconFn<'a>>,
}

impl<'a> Tab<'a> {
    pub fn new(label: &'a str) -> Self {
        Self { label, icon: None }
    }

    /// Paints the icon with the painter (textures, SVG, lines); the widget picks the colour.
    pub fn icon(mut self, icon: IconFn<'a>) -> Self {
        self.icon = Some(icon);
        self
    }
}

impl<'a> From<&'a str> for Tab<'a> {
    fn from(label: &'a str) -> Self {
        Self::new(label)
    }
}

/// Segmented control: one pill of labels, the selected one under a thumb.
pub struct Segmented<'a> {
    value: &'a mut usize,
    tabs: Vec<Tab<'a>>,
    size: Size,
}

impl<'a> Segmented<'a> {
    pub fn new(value: &'a mut usize, items: impl IntoIterator<Item = &'a str>) -> Self {
        Self {
            value,
            tabs: items.into_iter().map(Tab::from).collect(),
            size: Size::default(),
        }
    }

    pub fn size(mut self, size: Size) -> Self {
        self.size = size;
        self
    }
}

impl egui::Widget for Segmented<'_> {
    fn ui(self, ui: &mut egui::Ui) -> Response {
        let l = Layout {
            h: self.size.height(),
            min_w: 56.0,
            pad_x: 16.0,
            pad: 0.0,
            thumb: 2.0,
            grow: Vec2::new(24.0, 16.0),
            font: 13.0,
            icons: false,
            radio: true,
        };
        bar(ui, self.value, &self.tabs, l)
    }
}

/// Tab bar: a pill of tabs, the selected one under a glass selection. Any tab with an icon makes them all icon tabs.
pub struct TabBar<'a> {
    value: &'a mut usize,
    tabs: Vec<Tab<'a>>,
}

impl<'a> TabBar<'a> {
    pub fn new(value: &'a mut usize, items: impl IntoIterator<Item = impl Into<Tab<'a>>>) -> Self {
        Self {
            value,
            tabs: items.into_iter().map(Into::into).collect(),
        }
    }
}

impl egui::Widget for TabBar<'_> {
    fn ui(self, ui: &mut egui::Ui) -> Response {
        let icons = self.tabs.iter().any(|t| t.icon.is_some());
        let l = if icons {
            Layout {
                h: 52.0,
                min_w: 72.0,
                pad_x: 8.0,
                pad: 4.0,
                thumb: 0.0,
                grow: Vec2::new(24.0, 16.0),
                font: 10.0,
                icons,
                radio: false,
            }
        } else {
            Layout {
                h: 32.0,
                min_w: 84.0,
                pad_x: 12.0,
                pad: 4.0,
                thumb: 0.0,
                grow: Vec2::new(27.0, 20.0),
                font: 14.0,
                icons,
                radio: false,
            }
        };
        bar(ui, self.value, &self.tabs, l)
    }
}

/// The metrics of one kind of bar, from styles.css.
struct Layout {
    /// A tab's height; the selection's is this less `2 * thumb`.
    h: f32,
    /// Narrowest tab. A tab is its label plus `2 * pad_x`, at least this wide.
    min_w: f32,
    pad_x: f32,
    /// The bar's padding (`--lg-tab-inset`).
    pad: f32,
    /// The gap between the selection and its tab (`--lg-thumb-inset`).
    thumb: f32,
    /// How much the lifted lens grows the selection (`--lg-lens-grow-*`).
    grow: Vec2,
    font: f32,
    icons: bool,
    /// Segmented control (radio buttons) rather than a tab bar.
    radio: bool,
}

/// A press on the bar: where the pill was (`anchor`, content x) and where the pointer was (`press_x`).
#[derive(Clone, Copy)]
struct Drag {
    anchor: f32,
    press_x: f32,
}

/// Where the selection goes on a key press from `current`, as segments.ts `onKeyDown`: arrows wrap.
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

/// The pill's left edge and width when dragged to content x `p` (0..=last segment's start).
/// Its width blends the two segments the edge sits between.
fn pill_at(xs: &[f32], ws: &[f32], p: f32) -> (f32, f32) {
    let last = xs.len() - 1;
    let i = xs.partition_point(|&x| x <= p).saturating_sub(1).min(last);
    if i == last {
        return (p, ws[last]);
    }
    let t = (p - xs[i]) / (xs[i + 1] - xs[i]);
    (p, ws[i] + (ws[i + 1] - ws[i]) * t)
}

/// The segment whose centre is nearest the pill's centre: where a released drag settles.
fn segment_under(xs: &[f32], ws: &[f32], x: f32, w: f32) -> usize {
    let c = x + w / 2.0;
    (0..xs.len())
        .min_by(|&a, &b| {
            let da = (xs[a] + ws[a] / 2.0 - c).abs();
            let db = (xs[b] + ws[b] / 2.0 - c).abs();
            da.total_cmp(&db)
        })
        .unwrap_or(0)
}

/// Pill position for a drag: the pressed segment's start, moved by the pointer, clamped to the bar.
fn drag_x(g: Drag, pointer: Option<f32>, last: f32) -> f32 {
    (g.anchor + pointer.unwrap_or(g.press_x) - g.press_x).clamp(0.0, last)
}

fn pill(height: f32) -> CornerRadius {
    CornerRadius::same((height / 2.0).round() as u8)
}

fn bar(ui: &mut egui::Ui, value: &mut usize, tabs: &[Tab], l: Layout) -> Response {
    let theme = Theme::of(ui);
    let n = tabs.len();
    if n == 0 {
        return ui.allocate_response(Vec2::ZERO, Sense::hover());
    }
    let widths: Vec<f32> = tabs
        .iter()
        .map(|t| {
            let text: Arc<Galley> =
                ui.painter()
                    .layout_no_wrap(t.label.to_owned(), FontId::proportional(l.font), Color32::WHITE);
            (text.size().x + 2.0 * l.pad_x).max(l.min_w)
        })
        .collect();
    let mut xs = Vec::with_capacity(n);
    let mut total = 0.0;
    for w in &widths {
        xs.push(total);
        total += w;
    }
    let last = xs[n - 1];

    let (rect, mut group) = ui.allocate_exact_size(
        Vec2::new(total + 2.0 * l.pad, l.h + 2.0 * l.pad),
        Sense::hover(),
    );
    let id = group.id;
    let origin = rect.min + Vec2::splat(l.pad);
    let tab_rect = |i: usize| {
        Rect::from_min_size(origin + Vec2::new(xs[i], 0.0), Vec2::new(widths[i], l.h))
    };
    let responses: Vec<Response> = (0..n)
        .map(|i| ui.interact(tab_rect(i), id.with(i), Sense::click_and_drag()))
        .collect();

    // An arrow, Home or End moves from the focused tab.
    let focused = responses.iter().position(|r| r.has_focus());
    let key = ui.input(|i| {
        [Key::ArrowLeft, Key::ArrowRight, Key::Home, Key::End]
            .into_iter()
            .find(|&k| i.key_pressed(k))
    });
    let mut picked = focused.zip(key).and_then(|(f, k)| step(f, n, k));

    // A press on any tab starts a drag from that tab; release selects the segment under the pill.
    let drag_id = id.with("drag");
    let held = responses.iter().any(Response::is_pointer_button_down_on);
    let pointer_x = ui.input(|i| i.pointer.interact_pos()).map(|p| p.x);
    let mut drag = ui.data(|d| d.get_temp::<Drag>(drag_id));
    let press = if held && drag.is_none() {
        responses.iter().position(Response::is_pointer_button_down_on).zip(pointer_x)
    } else {
        None
    };
    if let Some((i, px)) = press {
        let g = Drag {
            anchor: xs[i],
            press_x: px,
        };
        ui.data_mut(|d| d.insert_temp(drag_id, g));
        drag = Some(g);
    }
    if let Some(g) = drag.filter(|_| !held) {
        ui.data_mut(|d| d.remove::<Drag>(drag_id));
        drag = None;
        let (x, w) = pill_at(&xs, &widths, drag_x(g, pointer_x, last));
        picked = Some(segment_under(&xs, &widths, x, w));
    }

    let mut changed = false;
    if let Some(i) = picked {
        changed = i != *value;
        *value = i;
        responses[i].request_focus();
    }
    let sel = (*value).min(n - 1);

    let (tx, tw) = match drag {
        Some(g) => pill_at(&xs, &widths, drag_x(g, pointer_x, last)),
        None => (xs[sel], widths[sel]),
    };
    let (sk, sd) = if drag.is_some() { SLIDE_DRAG } else { SLIDE };
    let (lk, ld) = if drag.is_some() { LIFT_DRAG } else { LIFT };
    let px = Spring::animate(
        ui,
        id.with("x"),
        tx,
        || Spring::new(xs[sel], sk, sd),
        |s| s.tune(sk, sd),
    );
    let pw = Spring::animate(
        ui,
        id.with("w"),
        tw,
        || Spring::new(widths[sel], sk, sd),
        |s| s.tune(sk, sd),
    );
    let lift = Spring::animate(
        ui,
        id.with("lift"),
        if drag.is_some() { 1.0 } else { 0.0 },
        || Spring::new(0.0, lk, ld),
        |s| s.tune(lk, ld),
    );

    let painter = ui.painter();
    // The track is the bar's glass in the field's finish (`.lg-tab-bar-glass`).
    let finish = Tune {
        saturate: theme.field_saturate,
        gain: theme.field_gain,
        rim: theme.field_shine,
        ..Tune::GLASS
    };
    glass::paint(painter, rect, f32::INFINITY, finish, theme.field_glass);
    if l.radio {
        painter.rect_filled(rect, pill(rect.height()), theme.segment_track);
    }

    let thumb = Rect::from_min_size(
        origin + Vec2::new(px + l.thumb, l.thumb),
        Vec2::new(pw - 2.0 * l.thumb, l.h - 2.0 * l.thumb),
    );
    // Held, the selection's fill fades out: the lens is clear glass.
    let fills: &[Color32] = if l.radio {
        &[theme.segment_thumb]
    } else {
        &[theme.tab_well, theme.tab_selection]
    };
    for c in fills {
        painter.rect_filled(thumb, pill(thumb.height()), c.gamma_multiply(1.0 - lift));
    }

    // The selected icon's label: the fill mixed toward `tab_vivid` by its alpha.
    let v = theme.tab_vivid;
    let accent = theme.fill.lerp_to_gamma(
        Color32::from_rgb(v.r(), v.g(), v.b()),
        f32::from(v.a()) / 255.0,
    );
    for (i, (tab, r)) in tabs.iter().zip(&responses).enumerate() {
        let on = i == sel;
        let rect = tab_rect(i);
        let color = if l.radio {
            theme.segment_label
        } else if on && l.icons {
            accent
        } else if on || l.icons {
            theme.foreground
        } else {
            theme.muted
        };
        if let Some(icon) = tab.icon {
            // The icon and label stack centred, 26px icon over a 1px gap and a 12px line.
            let top = rect.top() + (l.h - 39.0) / 2.0;
            let icon_rect = Rect::from_center_size(pos2(rect.center().x, top + 13.0), Vec2::splat(26.0));
            icon(painter, icon_rect, color);
            painter.text(
                pos2(rect.center().x, top + 33.0),
                Align2::CENTER_CENTER,
                tab.label,
                FontId::proportional(l.font),
                color,
            );
        } else {
            painter.text(
                rect.center(),
                Align2::CENTER_CENTER,
                tab.label,
                FontId::proportional(l.font),
                color,
            );
        }
        let role = if l.radio { Role::RadioButton } else { Role::Tab };
        r.widget_info(|| WidgetInfo::selected(role, true, on, tab.label));
    }

    // The lens goes on last, so it bends the labels and icons under it. Its rim
    // light lifts with it. Held, it stretches and pulls toward the pointer as
    // pressed glass does (press.rs), springing back on release.
    let pressed = responses
        .iter()
        .map(|r| {
            let d = press::rect(ui, r, true);
            (d.size() / r.rect.size(), d.center() - r.rect.center())
        })
        .max_by(|a, b| (a.0 - Vec2::splat(1.0)).length().total_cmp(&(b.0 - Vec2::splat(1.0)).length()));
    let (stretch, pull) = pressed.unwrap_or((Vec2::splat(1.0), Vec2::ZERO));
    if lift > 0.01 {
        let base = thumb.expand2(l.grow * lift / 2.0);
        let lens = Rect::from_center_size(base.center() + pull, base.size() * stretch);
        glass::paint(painter, lens, f32::INFINITY, Tune { rim: LENS.rim * lift, ..LENS }, Color32::TRANSPARENT);
    }

    if changed {
        group.mark_changed();
    }
    group
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keys_step_and_wrap() {
        assert_eq!(step(2, 3, Key::ArrowRight), Some(0));
        assert_eq!(step(0, 3, Key::ArrowLeft), Some(2));
        assert_eq!(step(1, 3, Key::Home), Some(0));
        assert_eq!(step(1, 3, Key::End), Some(2));
        assert_eq!(step(1, 3, Key::Space), None);
        assert_eq!(step(0, 0, Key::ArrowRight), None);
    }

    #[test]
    fn pill_width_blends_between_neighbours() {
        let (xs, ws) = ([0.0, 60.0, 130.0], [60.0, 70.0, 50.0]);
        assert_eq!(pill_at(&xs, &ws, 0.0), (0.0, 60.0));
        assert_eq!(pill_at(&xs, &ws, 30.0), (30.0, 65.0));
        assert_eq!(pill_at(&xs, &ws, 60.0), (60.0, 70.0));
        assert_eq!(pill_at(&xs, &ws, 130.0), (130.0, 50.0));
    }

    #[test]
    fn release_selects_segment_under_pill_centre() {
        let (xs, ws) = ([0.0, 60.0, 130.0], [60.0, 70.0, 50.0]);
        assert_eq!(segment_under(&xs, &ws, 0.0, 60.0), 0);
        assert_eq!(segment_under(&xs, &ws, 58.0, 60.0), 1);
        assert_eq!(segment_under(&xs, &ws, 130.0, 50.0), 2);
    }
}
