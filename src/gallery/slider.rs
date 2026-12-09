//! Gallery page: Slider (`.lg-slider`) (task 2C in PLAN.md).

use eframe::egui;
use liquidglass::widgets::slider::Slider;

pub struct State {
    value: f64,
    off: f64,
}

impl Default for State {
    fn default() -> Self {
        Self { value: 40.0, off: 60.0 }
    }
}

pub fn show(ui: &mut egui::Ui, s: &mut State) {
    ui.label("Drag or use arrow keys (after clicking).");
    ui.add(Slider::new(&mut s.value, 0.0..=100.0));
    ui.label(format!("value {:.0}", s.value));
    ui.add_space(24.0);
    ui.label("Disabled");
    ui.add_enabled_ui(false, |ui| {
        ui.add(Slider::new(&mut s.off, 0.0..=100.0));
    });
}
