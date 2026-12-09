//! Gallery page: Stepper (`.lg-stepper`) (task 2C in PLAN.md).

use eframe::egui;
use liquidglass::widgets::stepper::{Size, Stepper};

pub struct State {
    count: f64,
    ratio: f64,
    sizes: [f64; 3],
    off: f64,
}

impl Default for State {
    fn default() -> Self {
        Self {
            count: 3.0,
            ratio: 0.5,
            sizes: [1.0, 2.0, 3.0],
            off: 4.0,
        }
    }
}

pub fn show(ui: &mut egui::Ui, s: &mut State) {
    ui.label("Range 0 to 10, step 1");
    ui.horizontal(|ui| {
        ui.add(Stepper::new(&mut s.count).range(0.0..=10.0));
        ui.label(format!("{:.0}", s.count));
    });
    ui.add_space(12.0);
    ui.label("Range 0 to 1, step 0.1");
    ui.horizontal(|ui| {
        ui.add(Stepper::new(&mut s.ratio).range(0.0..=1.0).step(0.1));
        ui.label(format!("{:.1}", s.ratio));
    });
    ui.add_space(12.0);
    ui.label("Sizes");
    for (i, (size, name)) in [(Size::Sm, "Small"), (Size::Md, "Medium"), (Size::Lg, "Large")].into_iter().enumerate() {
        ui.horizontal(|ui| {
            ui.add(Stepper::new(&mut s.sizes[i]).range(0.0..=9.0).size(size));
            ui.label(format!("{name}: {:.0}", s.sizes[i]));
        });
    }
    ui.add_space(12.0);
    ui.label("Disabled");
    ui.add_enabled_ui(false, |ui| {
        ui.add(Stepper::new(&mut s.off).range(0.0..=9.0));
    });
}
