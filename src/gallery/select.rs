//! Gallery page: Select (`.lg-select`) (task 2E in PLAN.md).

use eframe::egui;
use liquidglass::widgets::input::Size;
use liquidglass::widgets::select::Select;

const FRUIT: [&str; 3] = ["Apple", "Banana", "Cherry"];

#[derive(Default)]
pub struct State {
    default: usize,
    sm: usize,
    md: usize,
    lg: usize,
    disabled: usize,
}

pub fn show(ui: &mut egui::Ui, s: &mut State) {
    ui.vertical(|ui| {
        ui.add(Select::new(&mut s.default, &FRUIT));
        ui.add(Select::new(&mut s.sm, &FRUIT).size(Size::Sm));
        ui.add(Select::new(&mut s.md, &FRUIT).size(Size::Md));
        ui.add(Select::new(&mut s.lg, &FRUIT).size(Size::Lg));
        ui.add(Select::new(&mut s.disabled, &FRUIT).enabled(false));
    });
}
