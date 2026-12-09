//! Gallery page: Sheet (`.lg-sheet`) (task 4B in PLAN.md).

use eframe::egui;
use liquidglass::widgets::button::Button;
use liquidglass::widgets::sheet::{Sheet, Snap};

#[derive(Default)]
pub struct State {
    basic: bool,
    snaps: bool,
    full: bool,
    locked: bool,
}

pub fn show(ui: &mut egui::Ui, s: &mut State) {
    ui.horizontal_wrapped(|ui| {
        if ui.add(Button::new("Title & close")).clicked() {
            s.basic = true;
        }
        if ui.add(Button::new("Snap points")).clicked() {
            s.snaps = true;
        }
        if ui.add(Button::new("Full width")).clicked() {
            s.full = true;
        }
        if ui.add(Button::new("No handle, not dismissible")).clicked() {
            s.locked = true;
        }
    });
    Sheet::new("gallery-basic").title("Share").close_button(true).show(ui.ctx(), &mut s.basic, rows);
    Sheet::new("gallery-snaps")
        .snaps([Snap::Px(160.0), Snap::Fraction(0.5), Snap::Fraction(0.9)])
        .show(ui.ctx(), &mut s.snaps, rows);
    Sheet::new("gallery-full").title("Full width").full_width(true).show(ui.ctx(), &mut s.full, rows);
    let mut done = false;
    Sheet::new("gallery-locked").handle(false).dismissible(false).show(ui.ctx(), &mut s.locked, |ui| {
        ui.label("Escape and a press outside don't close it.");
        done = ui.add(Button::new("Done").filled()).clicked();
    });
    if done {
        s.locked = false;
    }
}

fn rows(ui: &mut egui::Ui) {
    for i in 1..=24 {
        ui.label(format!("Row {i}"));
    }
}
