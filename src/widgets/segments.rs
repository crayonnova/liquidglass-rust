//! Segmented control and tab bar (`.lg-segmented`, `.lg-tab-bar`). Port of liquidglass-web
//! `src/components/segments.ts` and its `styles.css` rules.
//!
//! ponytail: no drag to slide the selection and no lens bending the labels (upstream's lens
//! engine). A held selection lifts into a plain glass lens drawn over unbent labels. Icons are
//! text glyphs (the caller's font must have them), and the selected segment isn't set in weight 500.

use eframe::egui::{
    self, Align2, Color32, CornerRadius, FontId, Key, Rect, Response, Role, Sense, Stroke,
    StrokeKind, Vec2, WidgetInfo, pos2,
};

use crate::glass::{self, Tune};
use crate::spring::Spring;
use crate::theme::Theme;

/// `REST` in segments.ts: the slide, then the lift, as (stiffness, damping).
const SLIDE: (f32, f32) = (1024.0, 58.9);
const LIFT: (f32, f32) = (676.0, 47.8);
/// The held selection's lens. Upstream bends with `LENS`/`SEGMENT_LENS` (see ponytail above).
// ponytail: switch thumb's tune stands in for upstream's lens options.
const LENS: Tune = Tune::SWITCH;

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

/// One choice: a label, and for a tab bar an icon glyph drawn above it.
#[derive(Clone, Copy, Debug)]
pub struct Tab<'a> {
    pub label: &'a str,
    pub icon: Option<&'a str>,
}

impl<'a> From<&'a str> for Tab<'a> {
    fn from(label: &'a str) -> Self {
        Self { label, icon: None }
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
            tab: Vec2::new(84.0, self.size.height()),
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
                tab: Vec2::new(72.0, 52.0),
                pad: 4.0,
                thumb: 0.0,
                grow: Vec2::new(24.0, 16.0),
                font: 10.0,
                icons,
                radio: false,
            }
        } else {
            Layout {
                tab: Vec2::new(84.0, 32.0),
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
    /// One tab's size; the selection is this less `2 * thumb` each way.
    tab: Vec2,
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

fn pill(height: f32) -> CornerRadius {
    CornerRadius::same((height / 2.0).round() as u8)
}

fn bar(ui: &mut egui::Ui, value: &mut usize, tabs: &[Tab], l: Layout) -> Response {
    let theme = Theme::of(ui);
    let n = tabs.len();
    let size = Vec2::new(n as f32 * l.tab.x + 2.0 * l.pad, l.tab.y + 2.0 * l.pad);
    let (rect, mut group) = ui.allocate_exact_size(size, Sense::hover());
    let id = group.id;
    let tab_rect = |i: usize| {
        Rect::from_min_size(
            rect.min + Vec2::splat(l.pad) + Vec2::new(i as f32 * l.tab.x, 0.0),
            l.tab,
        )
    };
    let responses: Vec<Response> = (0..n)
        .map(|i| ui.interact(tab_rect(i), id.with(i), Sense::click()))
        .collect();

    // A click picks its tab; an arrow, Home or End moves from the focused one.
    let focused = responses.iter().position(|r| r.has_focus());
    let key = ui.input(|i| {
        [Key::ArrowLeft, Key::ArrowRight, Key::Home, Key::End]
            .into_iter()
            .find(|&k| i.key_pressed(k))
    });
    let next = responses
        .iter()
        .position(|r| r.clicked())
        .or_else(|| focused.zip(key).and_then(|(f, k)| step(f, n, k)));
    let mut changed = false;
    if let Some(i) = next {
        changed = i != *value;
        *value = i;
        responses[i].request_focus();
    }

    let selected = (*value).min(n.saturating_sub(1));
    let lifted = responses.iter().any(|r| r.is_pointer_button_down_on());
    let slide = Spring::animate(
        ui,
        id.with("slide"),
        selected as f32 * l.tab.x,
        || Spring::new(selected as f32 * l.tab.x, SLIDE.0, SLIDE.1),
        |s| s.tune(SLIDE.0, SLIDE.1),
    );
    let lift = Spring::animate(
        ui,
        id.with("lift"),
        if lifted { 1.0 } else { 0.0 },
        || Spring::new(0.0, LIFT.0, LIFT.1),
        |s| s.tune(LIFT.0, LIFT.1),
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
        rect.min + Vec2::splat(l.pad + l.thumb) + Vec2::new(slide, 0.0),
        l.tab - Vec2::splat(2.0 * l.thumb),
    );
    if l.radio {
        // Held, the thumb fades into the lens.
        painter.rect_filled(
            thumb,
            pill(thumb.height()),
            theme.segment_thumb.gamma_multiply(1.0 - lift),
        );
    } else {
        for c in [theme.tab_well, theme.tab_selection] {
            painter.rect_filled(thumb, pill(thumb.height()), c);
        }
    }
    if lift > 0.01 {
        glass::paint(
            painter,
            thumb.expand2(l.grow * lift / 2.0),
            f32::INFINITY,
            LENS,
            Color32::TRANSPARENT,
        );
    }

    // The selected icon's label: the fill mixed toward `tab_vivid` by its alpha.
    let v = theme.tab_vivid;
    let accent = theme.fill.lerp_to_gamma(
        Color32::from_rgb(v.r(), v.g(), v.b()),
        f32::from(v.a()) / 255.0,
    );
    for (i, (tab, r)) in tabs.iter().zip(&responses).enumerate() {
        let on = i == selected;
        let rect = tab_rect(i);
        let color = if l.radio {
            theme.segment_label
        } else if on && l.icons {
            accent
        } else if on || r.hovered() || l.icons {
            theme.foreground
        } else {
            theme.muted
        };
        if let Some(icon) = tab.icon {
            // The icon and label stack centred, 26px icon over a 1px gap and a 12px line.
            let top = rect.top() + (l.tab.y - 39.0) / 2.0;
            painter.text(
                pos2(rect.center().x, top + 13.0),
                Align2::CENTER_CENTER,
                icon,
                FontId::proportional(24.0),
                color,
            );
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
        if r.has_focus() {
            painter.rect_stroke(
                rect.shrink(1.0),
                pill(rect.height()),
                Stroke::new(2.0, theme.ring),
                StrokeKind::Inside,
            );
        }
        let role = if l.radio {
            Role::RadioButton
        } else {
            Role::Tab
        };
        r.widget_info(|| WidgetInfo::selected(role, true, on, tab.label));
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
}
