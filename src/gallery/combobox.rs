//! Gallery page: Combobox (`.lg-combobox`) (task 4D in PLAN.md).

use eframe::egui;
use liquidglass::widgets::combobox::Combobox;
use liquidglass::widgets::input::Size;

const FRUIT: [&str; 6] = ["Apple", "Banana", "Cherry", "Dragonfruit", "Elderberry", "Fig"];

pub struct State {
    default: Option<usize>,
    chosen: Option<usize>,
    sm: Option<usize>,
    md: Option<usize>,
    lg: Option<usize>,
    disabled_option: Option<usize>,
    disabled: Option<usize>,
}

impl Default for State {
    fn default() -> Self {
        Self {
            default: None,
            chosen: Some(1),
            sm: None,
            md: None,
            lg: None,
            disabled_option: None,
            disabled: Some(0),
        }
    }
}

pub fn show(ui: &mut egui::Ui, s: &mut State) {
    ui.vertical(|ui| {
        ui.add(Combobox::new(&mut s.default, &FRUIT).placeholder("Choose a fruit"));
        ui.add(Combobox::new(&mut s.chosen, &FRUIT));
        ui.add(Combobox::new(&mut s.sm, &FRUIT).size(Size::Sm).placeholder("Small"));
        ui.add(Combobox::new(&mut s.md, &FRUIT).size(Size::Md).placeholder("Medium"));
        ui.add(Combobox::new(&mut s.lg, &FRUIT).size(Size::Lg).placeholder("Large"));
        ui.add(Combobox::new(&mut s.disabled_option, &FRUIT).disabled(&[2, 4]).placeholder("Cherry and elderberry are off"));
        ui.add(Combobox::new(&mut s.disabled, &FRUIT).enabled(false));
    });
}
