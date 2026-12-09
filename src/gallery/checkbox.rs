//! Gallery page: Checkbox and radio (`.lg-checkbox`, `.lg-radio`) (task 2B in PLAN.md).

use eframe::egui;

#[derive(Default)]
pub struct State;

pub fn show(ui: &mut egui::Ui, _state: &mut State) {
    ui.label("todo: task 2B");
}
