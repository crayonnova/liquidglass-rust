//! Sidebar (`.lg-sidebar`): a column of glass beside the content that slides away
//! (`Collapsible::Offcanvas`) or narrows to its icons (`Collapsible::Icon`). Port of
//! liquidglass-web `src/components/sidebar.ts` and the `.lg-sidebar*` rules of `styles.css`.
//!
//! [`Sidebar::show`] lays the panel beside the inset (the page). Panel content: [`MenuButton`]
//! rows (`.lg-sidebar-menu-button`, `.sub()` for sub-buttons) and [`GroupLabel`] headings.
//! The header trigger is a [`crate::widgets::Button::icon`] that flips the `open` flag.
//!
//! ponytail: no overlay on narrow windows (scrim, Escape, focus trap) and no content running
//! under the panel: it takes its room and the inset moves. No collapsible groups or rows, badges,
//! actions, tooltips, or arrow-key moves. No font weights: egui has one weight, so 500/600 draw as regular.
//! ponytail: the CSS open (450ms) and close (330ms) curves are one critically damped spring.
//! ponytail: the glass isn't clipped to the column while sliding; nested sidebars share the icons flag.

use eframe::egui::{
    self, FontId, Rect, Response, Role, Sense, Stroke, StrokeKind, TextWrapMode, Ui, UiBuilder,
    Vec2, WidgetInfo, pos2, vec2,
};

use crate::focus;
use crate::glass::{self, Tune};
use crate::spring::Spring;
use crate::theme::Theme;
use crate::widgets::segments::IconFn;

/// `--lg-sidebar-width`.
const WIDTH: f32 = 240.0;
/// `--lg-sidebar-width-icon`.
const WIDTH_ICON: f32 = 50.0;
/// `--lg-sidebar-inset`: the gap round the panel.
const INSET: f32 = 8.0;
/// `--lg-sidebar-radius`.
const RADIUS: f32 = 16.0;
/// Header/content/footer padding (`.lg-sidebar-content`).
const PAD: f32 = 10.0;
/// Row padding inline (`.lg-sidebar-menu-button`), and the icon's side.
const PAD_X: f32 = 8.0;
const ICON: f32 = 18.0;
const GAP: f32 = 8.0;
/// Sub-buttons sit under their row, indented (`.lg-sidebar-menu-sub` padding).
const SUB_INDENT: f32 = 26.0;
/// Critically damped `(stiffness, damping)` for open and close.
const SPRING: (f32, f32) = (250.0, 31.6);

/// `data-collapsible`.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Collapsible {
    /// Slides away to nothing when closed.
    #[default]
    Offcanvas,
    /// Narrows to its icons when closed.
    Icon,
    /// Always open.
    None,
}

/// `data-side`.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Side {
    #[default]
    Start,
    End,
}

/// (panel width, room it takes beside the inset) at `t`: 0 closed, 1 open.
fn metrics(collapsible: Collapsible, t: f32) -> (f32, f32) {
    match collapsible {
        Collapsible::None => (WIDTH, WIDTH + INSET),
        Collapsible::Offcanvas => (WIDTH, (WIDTH + INSET) * t),
        Collapsible::Icon => {
            let w = WIDTH_ICON + (WIDTH - WIDTH_ICON) * t;
            (w, w + INSET)
        }
    }
}

/// Set by [`Sidebar::show`] while its panel is laid out: rows read it to show icons only.
fn icons_key() -> egui::Id {
    egui::Id::unique("liquidglass::sidebar::icons")
}

pub struct Sidebar<'a> {
    open: &'a mut bool,
    collapsible: Collapsible,
    side: Side,
}

impl<'a> Sidebar<'a> {
    /// `open`: whether it's out (`data-state="expanded"`); the caller owns it.
    pub fn new(open: &'a mut bool) -> Self {
        Self {
            open,
            collapsible: Collapsible::default(),
            side: Side::default(),
        }
    }

    pub fn collapsible(mut self, collapsible: Collapsible) -> Self {
        self.collapsible = collapsible;
        self
    }

    pub fn side(mut self, side: Side) -> Self {
        self.side = side;
        self
    }

    /// Lays the panel beside `inset`, which fills the rest. `panel` gets the panel's content and
    /// `open` (for the header trigger to flip). `inset` is drawn first, so the glass bends it.
    pub fn show<R>(
        self,
        ui: &mut Ui,
        panel: impl FnOnce(&mut Ui, &mut bool),
        inset: impl FnOnce(&mut Ui) -> R,
    ) -> R {
        let theme = Theme::of(ui);
        let (collapsible, side, open) = (self.collapsible, self.side, self.open);
        let target = if *open || collapsible == Collapsible::None { 1.0 } else { 0.0 };
        let t = match collapsible {
            Collapsible::None => 1.0,
            _ => Spring::animate(
                ui,
                ui.scope_id().with("liquidglass::Sidebar"),
                target,
                || Spring::new(target, SPRING.0, SPRING.1),
                |s| s.tune(SPRING.0, SPRING.1),
            ),
        };
        let icons = !*open && collapsible == Collapsible::Icon;
        let (panel_w, room) = metrics(collapsible, t);

        let avail = ui.available_rect_before_wrap();
        let (col, inset_rect) = match side {
            Side::Start => (
                Rect::from_min_size(avail.min, vec2(room, avail.height())),
                Rect::from_min_max(pos2(avail.left() + room, avail.top()), avail.max),
            ),
            Side::End => (
                Rect::from_min_size(pos2(avail.right() - room, avail.top()), vec2(room, avail.height())),
                Rect::from_min_max(avail.min, pos2(avail.right() - room, avail.bottom())),
            ),
        };
        let out = ui.scope_builder(UiBuilder::new().max_rect(inset_rect), inset).inner;

        // Closed off the edge: nothing to draw, nothing to click.
        if room >= 0.5 {
            let slide = if collapsible == Collapsible::Offcanvas { (1.0 - t) * (WIDTH + INSET) } else { 0.0 };
            let left = match side {
                Side::Start => col.left() + INSET - slide,
                Side::End => col.right() - INSET - panel_w + slide,
            };
            let rect = Rect::from_min_max(
                pos2(left, avail.top() + INSET),
                pos2(left + panel_w, avail.bottom() - INSET),
            );
            let painter = ui.painter().with_clip_rect(col);
            glass::paint(&painter, rect, RADIUS, Tune { blur: 16.0, ..Tune::GLASS }, theme.sidebar_glass);
            painter.rect_stroke(rect, RADIUS, Stroke::new(0.5, theme.edge), StrokeKind::Inside);

            ui.data_mut(|d| d.insert_temp(icons_key(), icons));
            ui.scope_builder(UiBuilder::new().max_rect(rect.shrink(PAD)), |ui| {
                ui.set_clip_rect(col.intersect(ui.clip_rect()));
                ui.spacing_mut().item_spacing.y = 2.0;
                panel(ui, open);
            });
            ui.data_mut(|d| d.remove_temp::<bool>(icons_key()));
        }
        out
    }
}

/// `data-size` of a menu button: 30pt rows by default, 24pt `Small`, 46pt `Large`.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Size {
    #[default]
    Medium,
    Small,
    Large,
}

impl Size {
    /// Row height, font size, corner radius.
    fn metrics(self) -> (f32, f32, f32) {
        match self {
            Self::Medium => (30.0, 13.0, 8.0),
            Self::Small => (24.0, 12.0, 8.0),
            Self::Large => (46.0, 13.0, 10.0),
        }
    }
}

/// A row in the panel (`.lg-sidebar-menu-button`): text, optional icon, a fill when active or hovered.
pub struct MenuButton<'a> {
    text: egui::WidgetText,
    icon: Option<IconFn<'a>>,
    size: Size,
    active: bool,
    sub: bool,
}

impl<'a> MenuButton<'a> {
    pub fn new(text: impl Into<egui::WidgetText>) -> Self {
        Self {
            text: text.into(),
            icon: None,
            size: Size::default(),
            active: false,
            sub: false,
        }
    }

    /// The icon, drawn in the accent colour. Down to icons, only it shows.
    pub fn icon(mut self, icon: IconFn<'a>) -> Self {
        self.icon = Some(icon);
        self
    }

    pub fn size(mut self, size: Size) -> Self {
        self.size = size;
        self
    }

    /// `data-active`: the open row, on the selection fill.
    pub fn active(mut self, active: bool) -> Self {
        self.active = active;
        self
    }

    /// `.lg-sidebar-menu-sub-button`: indented under its row, 24pt, hidden down to icons.
    /// ponytail: the indent is part of the click area too.
    pub fn sub(mut self) -> Self {
        self.sub = true;
        self
    }
}

impl egui::Widget for MenuButton<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        let icons = ui.data(|d| d.get_temp::<bool>(icons_key())).unwrap_or(false);
        if self.sub && icons {
            return ui.allocate_exact_size(Vec2::ZERO, Sense::hover()).1;
        }
        let theme = Theme::of(ui);
        let (height, font, radius) = if self.sub { Size::Small.metrics() } else { self.size.metrics() };
        let indent = if self.sub { SUB_INDENT } else { 0.0 };
        // Down to icons the row is as wide as its icon: the label is cut off, not taken away.
        let width = if icons { WIDTH_ICON - 16.0 } else { ui.available_width() };
        let (outer, response) = ui.allocate_exact_size(vec2(width, height), Sense::click());
        let rect = Rect::from_min_max(pos2(outer.left() + indent, outer.top()), outer.max);
        response.widget_info(|| WidgetInfo::selected(Role::Button, true, self.active, self.text.text()));

        let text_x = rect.left() + PAD_X + if self.icon.is_some() { ICON + GAP } else { 0.0 };
        let label = (!icons).then(|| {
            let max = (rect.right() - PAD_X - text_x).max(0.0);
            self.text.into_galley(ui, Some(TextWrapMode::Truncate), max, FontId::proportional(font))
        });

        let fill = if self.active {
            Some(theme.selection)
        } else if response.hovered() {
            Some(theme.highlight)
        } else {
            None
        };
        let painter = ui.painter();
        if let Some(fill) = fill {
            painter.rect_filled(rect, radius, fill);
        }
        if focus::visible(ui, &response) {
            painter.rect_stroke(rect.shrink(1.0), radius, Stroke::new(2.0, theme.ring), StrokeKind::Inside);
        }
        let mid = rect.center().y;
        if let Some(icon) = self.icon {
            let at = if icons {
                Rect::from_center_size(outer.center(), Vec2::splat(ICON))
            } else {
                Rect::from_min_size(pos2(rect.left() + PAD_X, mid - ICON / 2.0), Vec2::splat(ICON))
            };
            icon(painter, at, theme.fill);
        }
        if let Some(galley) = label {
            let y = mid - galley.size().y / 2.0;
            painter.galley(pos2(text_x, y), galley, theme.foreground);
        }
        response
    }
}

/// A heading over a group of rows (`.lg-sidebar-group-label`): small and muted, 24pt high.
/// Down to icons it's blank, and keeps its line so the icons don't move.
pub struct GroupLabel {
    text: egui::WidgetText,
}

impl GroupLabel {
    pub fn new(text: impl Into<egui::WidgetText>) -> Self {
        Self { text: text.into() }
    }
}

impl egui::Widget for GroupLabel {
    fn ui(self, ui: &mut Ui) -> Response {
        let icons = ui.data(|d| d.get_temp::<bool>(icons_key())).unwrap_or(false);
        let theme = Theme::of(ui);
        let (rect, response) = ui.allocate_exact_size(vec2(ui.available_width(), 24.0), Sense::hover());
        response.widget_info(|| WidgetInfo::labeled(Role::Label, true, self.text.text()));
        if !icons {
            let max = (rect.width() - 2.0 * PAD_X).max(0.0);
            let galley = self.text.into_galley(ui, Some(TextWrapMode::Truncate), max, FontId::proportional(11.0));
            let y = rect.center().y - galley.size().y / 2.0;
            ui.painter().galley(pos2(rect.left() + PAD_X, y), galley, theme.muted);
        }
        response
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn closed_offcanvas_takes_no_room_and_icon_mode_keeps_its_strip() {
        assert_eq!(metrics(Collapsible::Offcanvas, 0.0).1, 0.0);
        assert_eq!(metrics(Collapsible::Offcanvas, 1.0).1, WIDTH + INSET);
        assert_eq!(metrics(Collapsible::Icon, 0.0), (WIDTH_ICON, WIDTH_ICON + INSET));
        assert_eq!(metrics(Collapsible::Icon, 1.0), (WIDTH, WIDTH + INSET));
    }
}
