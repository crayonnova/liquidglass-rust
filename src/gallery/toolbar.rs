//! Gallery page: toolbar groups (icon-only, labelled, toggles, a lone item), a title, and scroll areas with and without edges.

use eframe::egui::{self, Color32, Painter, Rect, Stroke, StrokeKind, CornerRadius, Vec2, pos2, vec2};
use liquidglass::widgets::scroll_area::ScrollArea;
use liquidglass::widgets::toolbar::{Toolbar, ToolbarGroup, ToolbarItem, ToolbarTitle};

#[derive(Default)]
pub struct State {
    view: usize,
    sort: usize,
    last: &'static str,
}

fn chevron(p: &Painter, r: Rect, c: Color32, left: bool) {
    let s = Stroke::new(1.8, c);
    let x = |f: f32| if left { r.left() + r.width() * f } else { r.right() - r.width() * f };
    let (top, mid, bottom) = (r.top() + r.height() * 0.2, r.center().y, r.bottom() - r.height() * 0.2);
    p.line_segment([pos2(x(0.7), top), pos2(x(0.3), mid)], s);
    p.line_segment([pos2(x(0.3), mid), pos2(x(0.7), bottom)], s);
}

fn back(p: &Painter, r: Rect, c: Color32) {
    chevron(p, r, c, true);
}

fn forward(p: &Painter, r: Rect, c: Color32) {
    chevron(p, r, c, false);
}

fn list(p: &Painter, r: Rect, c: Color32) {
    let s = Stroke::new(1.6, c);
    for k in [0.2, 0.5, 0.8] {
        let y = r.top() + r.height() * k;
        p.line_segment([pos2(r.left() + 4.0, y), pos2(r.right(), y)], s);
        p.circle_filled(pos2(r.left() + 1.0, y), 1.2, c);
    }
}

fn grid(p: &Painter, r: Rect, c: Color32) {
    let s = Stroke::new(1.6, c);
    let half = Vec2::splat(r.width() / 2.0 - 1.0);
    for (dx, dy) in [(0.0, 0.0), (1.0, 0.0), (0.0, 1.0), (1.0, 1.0)] {
        let min = r.min + vec2(dx * (r.width() / 2.0 + 1.0), dy * (r.height() / 2.0 + 1.0));
        p.rect_stroke(Rect::from_min_size(min, half), CornerRadius::same(2), s, StrokeKind::Inside);
    }
}

fn search(p: &Painter, r: Rect, c: Color32) {
    let s = Stroke::new(1.6, c);
    let radius = r.width() * 0.32;
    let centre = r.left_top() + Vec2::splat(radius + 1.0);
    p.circle_stroke(centre, radius, s);
    let edge = centre + Vec2::splat(radius * 0.72);
    p.line_segment([edge, r.right_bottom() - Vec2::splat(1.0)], s);
}

pub fn show(ui: &mut egui::Ui, s: &mut State) {
    ui.vertical(|ui| {
        ui.label("Toolbar: icon-only group, a title, view toggles");
        Toolbar::show(ui, |ui| {
            if let Some(i) = ToolbarGroup::new([ToolbarItem::new("Back").icon(&back), ToolbarItem::new("Forward").icon(&forward)]).show(ui) {
                s.last = ["Back", "Forward"][i];
            }
            ui.add(ToolbarTitle::new("Library").subtitle("24 albums"));
            let views = ToolbarGroup::new([
                ToolbarItem::new("List").icon(&list).selected(s.view == 0),
                ToolbarItem::new("Grid").icon(&grid).selected(s.view == 1),
            ])
            .show(ui);
            if let Some(i) = views {
                s.view = i;
                s.last = ["List", "Grid"][i];
            }
        });
        ui.add_space(8.0);
        ui.label("Labelled group, a lone item, and a title on its own");
        Toolbar::show(ui, |ui| {
            let sorts = ToolbarGroup::new([
                ToolbarItem::new("Recent").selected(s.sort == 0),
                ToolbarItem::new("Name").selected(s.sort == 1),
                ToolbarItem::new("Artist").selected(s.sort == 2),
            ])
            .show(ui);
            if let Some(i) = sorts {
                s.sort = i;
                s.last = ["Recent", "Name", "Artist"][i];
            }
            if ToolbarGroup::new([ToolbarItem::new("Search").icon(&search)]).show(ui).is_some() {
                s.last = "Search";
            }
            ui.add(ToolbarTitle::new("Title only"));
        });
        ui.label(format!("Last click: {}", if s.last.is_empty() { "none" } else { s.last }));
        ui.add_space(12.0);

        ui.label("Scroll area, edges 48 top and 40 bottom");
        ui.allocate_ui(vec2(ui.available_width().min(360.0), 240.0), |ui| {
            ScrollArea::new().bar(48.0).foot(40.0).show(ui, |ui| {
                for i in 0..40 {
                    ui.label(format!("Row {i}"));
                }
            });
        });
        ui.add_space(12.0);
        ui.label("Scroll area, no edges");
        ui.allocate_ui(vec2(ui.available_width().min(360.0), 240.0), |ui| {
            ScrollArea::new().show(ui, |ui| {
                for i in 0..40 {
                    ui.label(format!("Row {i}"));
                }
            });
        });
    });
}
