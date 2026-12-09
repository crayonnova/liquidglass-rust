//! Gallery page: Switch (`.lg-switch`). Click or drag the thumbs; press one to see it lift.

use eframe::egui;
use liquidglass::widgets::switch::Switch;

pub struct State {
    on: bool,
    off: bool,
    disabled_on: bool,
    disabled_off: bool,
}

impl Default for State {
    fn default() -> Self {
        Self {
            on: true,
            off: false,
            disabled_on: true,
            disabled_off: false,
        }
    }
}

pub fn show(ui: &mut egui::Ui, s: &mut State) {
    ui.spacing_mut().item_spacing.y = 16.0;
    ui.horizontal(|ui| {
        ui.add(Switch::new(&mut s.on).label("On"));
        ui.add(Switch::new(&mut s.off).label("Off"));
    });
    ui.horizontal(|ui| {
        ui.add_enabled(false, Switch::new(&mut s.disabled_on).label("Disabled, on"));
        ui.add_enabled(false, Switch::new(&mut s.disabled_off).label("Disabled, off"));
    });
}
