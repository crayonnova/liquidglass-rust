//! Gallery page: segmented control in its three sizes, and tab bars with and without icons.

use eframe::egui::{self, Color32, CornerRadius, Painter, Rect, Stroke, StrokeKind, Vec2, pos2};
use liquidglass::widgets::segments::{Segmented, Size, Tab, TabBar};

#[derive(Default)]
pub struct State {
    sizes: [usize; 3],
    tabs: usize,
    icons: usize,
}

/// Vector icons from painter lines and circles: no font glyphs needed.
fn house(p: &Painter, r: Rect, c: Color32) {
    let s = Stroke::new(1.6, c);
    let (l, rt, t, b) = (r.left(), r.right(), r.top(), r.bottom());
    let roof = t + r.height() * 0.45;
    let mid = r.center().x;
    p.line_segment([pos2(l, roof), pos2(mid, t)], s);
    p.line_segment([pos2(mid, t), pos2(rt, roof)], s);
    p.line_segment([pos2(l + 4.0, roof), pos2(l + 4.0, b)], s);
    p.line_segment([pos2(rt - 4.0, roof), pos2(rt - 4.0, b)], s);
    p.line_segment([pos2(l + 4.0, b), pos2(rt - 4.0, b)], s);
}

fn search(p: &Painter, r: Rect, c: Color32) {
    let s = Stroke::new(1.6, c);
    let radius = r.width() * 0.32;
    let centre = r.left_top() + Vec2::splat(radius + 1.0);
    p.circle_stroke(centre, radius, s);
    let edge = centre + Vec2::splat(radius * 0.72);
    p.line_segment([edge, r.right_bottom() - Vec2::splat(1.0)], s);
}

fn books(p: &Painter, r: Rect, c: Color32) {
    let s = Stroke::new(1.6, c);
    let (w, h) = (r.width(), r.height());
    for (a, b, top) in [(0.0, 0.28, 0.0), (0.32, 0.6, 0.12), (0.64, 1.0, 0.0)] {
        let spine = Rect::from_min_max(
            pos2(r.left() + a * w, r.top() + top * h),
            pos2(r.left() + b * w, r.bottom()),
        );
        p.rect_stroke(spine, CornerRadius::same(1), s, StrokeKind::Inside);
    }
}

pub fn show(ui: &mut egui::Ui, s: &mut State) {
    ui.vertical(|ui| {
        for (i, (name, size)) in [
            ("Segmented, small", Size::Sm),
            ("Segmented, medium", Size::Md),
            ("Segmented, large", Size::Lg),
        ]
        .into_iter()
        .enumerate()
        {
            ui.label(name);
            ui.add(Segmented::new(&mut s.sizes[i], ["Day", "Week", "Month"]).size(size));
            ui.add_space(12.0);
        }
        ui.label("Tab bar");
        ui.add(TabBar::new(&mut s.tabs, ["Home", "Search", "Library"]));
        ui.add_space(12.0);
        ui.label("Tab bar with icons");
        ui.add(TabBar::new(
            &mut s.icons,
            [
                Tab::new("Home").icon(&house),
                Tab::new("Search").icon(&search),
                Tab::new("Library").icon(&books),
            ],
        ));
    });
}
