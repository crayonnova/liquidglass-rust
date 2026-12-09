//! Gallery page: Checkbox and radio (`.lg-checkbox`, `.lg-radio`). Click to toggle or pick.

use eframe::egui;
use liquidglass::widgets::checkbox::{Checkbox, Radio};

pub struct State {
    checked: bool,
    indeterminate: bool,
    disabled: bool,
    disabled_checked: bool,
    choice: usize,
}

impl Default for State {
    fn default() -> Self {
        Self {
            checked: true,
            indeterminate: true,
            disabled: false,
            disabled_checked: true,
            choice: 0,
        }
    }
}

const CHOICES: [&str; 3] = ["Apple", "Banana", "Cherry"];

pub fn show(ui: &mut egui::Ui, s: &mut State) {
    ui.spacing_mut().item_spacing.y = 12.0;
    ui.add(Checkbox::new(&mut s.checked, "Checkbox"));
    ui.add(Checkbox::new(&mut s.indeterminate, "Indeterminate").indeterminate(true));
    ui.add_enabled(false, Checkbox::new(&mut s.disabled, "Disabled"));
    ui.add_enabled(false, Checkbox::new(&mut s.disabled_checked, "Disabled, checked"));
    ui.add_space(8.0);
    ui.horizontal(|ui| {
        for (i, name) in CHOICES.into_iter().enumerate() {
            if ui.add(Radio::new(s.choice == i, name)).clicked() {
                s.choice = i;
            }
        }
        ui.add_enabled(false, Radio::new(false, "Disabled"));
    });
}
