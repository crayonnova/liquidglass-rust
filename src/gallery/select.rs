//! Gallery page: Select (`.lg-select`) (task 2E in PLAN.md).

use eframe::egui;

#[derive(Default)]
pub struct State;

pub fn show(ui: &mut egui::Ui, _state: &mut State) {
    ui.label("todo: task 2E");
}
