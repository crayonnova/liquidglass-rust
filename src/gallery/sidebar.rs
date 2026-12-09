//! Gallery page: Sidebar (`.lg-sidebar`) (task 4F in PLAN.md).

use eframe::egui::{self, Color32, Painter, Rect, Stroke, StrokeKind, pos2};
use liquidglass::widgets::button::{self, Button};
use liquidglass::widgets::sidebar::{Collapsible, GroupLabel, MenuButton, Side, Sidebar, Size};

pub struct State {
    open: bool,
    collapsible: Collapsible,
    side: Side,
    selected: usize,
}

impl Default for State {
    fn default() -> Self {
        Self {
            open: true,
            collapsible: Collapsible::default(),
            side: Side::default(),
            selected: 0,
        }
    }
}

fn glyph_panel(p: &Painter, r: Rect, c: Color32) {
    p.rect_stroke(r, 4.0, Stroke::new(1.5, c), StrokeKind::Inside);
    let x = r.left() + r.width() * 0.4;
    p.line_segment([pos2(x, r.top()), pos2(x, r.bottom())], Stroke::new(1.5, c));
}

fn glyph_dot(p: &Painter, r: Rect, c: Color32) {
    p.circle_stroke(r.center(), r.width() * 0.4, Stroke::new(1.5, c));
}

/// One row: selected when `selected == at`, a click selects it.
fn row(ui: &mut egui::Ui, selected: &mut usize, at: usize, item: MenuButton<'_>) {
    if ui.add(item.active(*selected == at)).clicked() {
        *selected = at;
    }
}

pub fn show(ui: &mut egui::Ui, s: &mut State) {
    ui.horizontal(|ui| {
        for (c, name) in [(Collapsible::Offcanvas, "Offcanvas"), (Collapsible::Icon, "Icon"), (Collapsible::None, "None")] {
            ui.selectable_value(&mut s.collapsible, c, name);
        }
        ui.separator();
        for (side, name) in [(Side::Start, "Start"), (Side::End, "End")] {
            ui.selectable_value(&mut s.side, side, name);
        }
        ui.separator();
        ui.toggle_value(&mut s.open, "Open");
    });
    ui.add_space(8.0);

    // The inset reads a copy: the panel closure holds `selected` mutably.
    let shown = s.selected;
    Sidebar::new(&mut s.open)
        .collapsible(s.collapsible)
        .side(s.side)
        .show(
            ui,
            |ui, open| {
                if ui.add(Button::icon("Toggle sidebar", &glyph_panel).size(button::Size::Medium)).clicked() {
                    *open = !*open;
                }
                ui.add(GroupLabel::new("Library"));
                row(ui, &mut s.selected, 0, MenuButton::new("Home").icon(&glyph_dot));
                row(ui, &mut s.selected, 1, MenuButton::new("Search").icon(&glyph_dot).size(Size::Large));
                row(ui, &mut s.selected, 2, MenuButton::new("Recently added"));
                ui.add(GroupLabel::new("Playlists"));
                row(ui, &mut s.selected, 3, MenuButton::new("Favourites").sub());
                row(ui, &mut s.selected, 4, MenuButton::new("Rated").sub());
            },
            |ui| {
                ui.label(format!("Selected row: {shown}"));
                ui.label("Content beside the sidebar. The glass bends what's painted before it.");
            },
        );
}
