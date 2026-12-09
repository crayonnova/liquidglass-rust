//! Gallery page: Progress (`.lg-progress`) (task 2A in PLAN.md).

use eframe::egui;
use liquidglass::widgets::progress::Progress;

pub struct State {
    value: f32,
}

impl Default for State {
    fn default() -> Self {
        Self { value: 0.4 }
    }
}

pub fn show(ui: &mut egui::Ui, s: &mut State) {
    ui.add(egui::Slider::new(&mut s.value, 0.0..=1.0).text("value"));
    ui.add_space(12.0);
    ui.add(Progress::new(s.value));
    ui.add_space(12.0);
    ui.add(Progress::new(3.0).max(4.0));
    ui.add_space(12.0);
    ui.add(Progress::indeterminate());
}
