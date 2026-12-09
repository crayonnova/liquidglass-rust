//! Gallery page: Menu and context menu (task 4C in PLAN.md).

use eframe::egui::{self, Color32, Painter, Rect, Sense, Stroke, Ui, vec2};
use liquidglass::widgets::context_menu::ContextMenu;
use liquidglass::widgets::menu::{Align, Entry, Item, Menu};

#[derive(Default)]
pub struct State {
    menu: Option<usize>,
    menu_start: Option<usize>,
    context: Option<usize>,
}

/// A copy glyph: two offset squares.
fn copy(p: &Painter, r: Rect, c: Color32) {
    let s = r.width() * 0.62;
    let stroke = Stroke::new(1.6, c);
    p.rect_stroke(Rect::from_min_size(r.left_top(), vec2(s, s)), 3.0, stroke, egui::StrokeKind::Inside);
    let back = Rect::from_min_size(r.left_top() + vec2(r.width() - s, r.height() - s), vec2(s, s));
    p.rect_stroke(back, 3.0, stroke, egui::StrokeKind::Inside);
}

/// A bin glyph: a lid over a body.
fn bin(p: &Painter, r: Rect, c: Color32) {
    let stroke = Stroke::new(1.6, c);
    p.line_segment([r.left_top() + vec2(0.0, 2.0), r.right_top() + vec2(0.0, 2.0)], stroke);
    let body = Rect::from_min_max(r.left_top() + vec2(2.0, 5.0), r.right_bottom() - vec2(2.0, 0.0));
    p.rect_stroke(body, 2.0, stroke, egui::StrokeKind::Inside);
}

pub fn show(ui: &mut Ui, s: &mut State) {
    let entries = [
        Entry::Item(Item::new("Copy").icon(&copy)),
        Entry::Item(Item::new("Duplicate")),
        Entry::Item(Item::new("Paste").disabled()),
        Entry::Separator,
        Entry::Item(Item::new("Delete").icon(&bin).destructive()),
    ];
    let label = |chosen: Option<usize>| match chosen {
        Some(i) => format!("Chosen: {}", entries[i].name()),
        None => "Chosen: none".to_owned(),
    };

    ui.horizontal(|ui| {
        ui.add(Menu::new("More", &mut s.menu, &entries));
        ui.add_space(16.0);
        ui.add(Menu::new("Start-aligned", &mut s.menu_start, &entries).align(Align::Start));
    });
    ui.label(label(s.menu));
    ui.label(format!("Start-aligned {}", label(s.menu_start)));
    ui.add_space(12.0);

    ui.label("Right-click the card:");
    ContextMenu::new(&mut s.context, &entries).show(ui, |ui| {
        let (area, _) = ui.allocate_exact_size(vec2(300.0, 120.0), Sense::hover());
        ui.painter().rect_stroke(area, 16.0, Stroke::new(1.0, Color32::from_black_alpha(90)), egui::StrokeKind::Inside);
        ui.painter().text(
            area.center(),
            egui::Align2::CENTER_CENTER,
            "Right-click here",
            egui::FontId::proportional(16.0),
            Color32::from_black_alpha(200),
        );
    });
    ui.label(label(s.context));
}
