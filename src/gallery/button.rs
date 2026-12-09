//! Gallery page: Button (`.lg-button`) (task 2A in PLAN.md).

use eframe::egui::{self, Color32};
use liquidglass::widgets::button::{Button, Size};

#[derive(Default)]
pub struct State {
    loading: bool,
}

pub fn show(ui: &mut egui::Ui, s: &mut State) {
    let orange = Color32::from_rgb(0xff, 0x95, 0x00);
    let blue = Color32::from_rgb(0x00, 0x88, 0xff);
    ui.checkbox(&mut s.loading, "Loading");
    ui.add_space(12.0);
    ui.horizontal_wrapped(|ui| {
        for (name, size) in [
            ("Small", Size::Small),
            ("Medium", Size::Medium),
            ("Large", Size::Large),
        ] {
            ui.add(Button::new(name).size(size));
        }
    });
    ui.add_space(12.0);
    ui.horizontal_wrapped(|ui| {
        ui.add(Button::new("Cancel"));
        ui.add(Button::new("Continue").filled());
        ui.add(Button::new("Delete").destructive());
        ui.add(Button::new("Tinted").tint(blue));
        ui.add(Button::new("Remind me").filled().tint(orange));
    });
    ui.add_space(12.0);
    ui.horizontal_wrapped(|ui| {
        ui.add_enabled(false, Button::new("Disabled"));
        ui.add_enabled(false, Button::new("Disabled").filled());
    });
    ui.add_space(12.0);
    ui.horizontal_wrapped(|ui| {
        ui.add(Button::new("Save").filled().loading(s.loading));
        ui.add(Button::new("Refresh").loading(s.loading));
    });
}
