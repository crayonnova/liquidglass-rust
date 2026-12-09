//! Gallery page: Text input and search (`.lg-input`, `.lg-search`) (task 2E in PLAN.md).

use eframe::egui;
use liquidglass::widgets::input::{Input, Size};

#[derive(Default)]
pub struct State {
    default: String,
    sm: String,
    md: String,
    lg: String,
    plain: String,
    search: String,
    trailing: String,
    disabled: String,
}

pub fn show(ui: &mut egui::Ui, s: &mut State) {
    ui.vertical(|ui| {
        ui.add(Input::new(&mut s.default).placeholder("Default"));
        ui.add(Input::new(&mut s.sm).size(Size::Sm).placeholder("Small"));
        ui.add(Input::new(&mut s.md).size(Size::Md).placeholder("Medium"));
        ui.add(Input::new(&mut s.lg).size(Size::Lg).placeholder("Large"));
        ui.add(Input::new(&mut s.plain).clearable(true).placeholder("Clearable"));
        ui.add(Input::new(&mut s.search).search());
        ui.add(Input::new(&mut s.trailing).search().trailing("/"));
        ui.add(Input::new(&mut s.disabled).enabled(false).placeholder("Disabled"));
    });
}
