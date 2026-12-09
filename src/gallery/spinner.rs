//! Gallery page: Spinner (`.lg-spinner`) (task 2A in PLAN.md).

use eframe::egui;
use liquidglass::widgets::spinner::{Size, Spinner};

#[derive(Default)]
pub struct State;

pub fn show(ui: &mut egui::Ui, _state: &mut State) {
    ui.horizontal(|ui| {
        ui.add(Spinner::new().size(Size::Small));
        ui.add(Spinner::new());
        ui.add(Spinner::new().size(Size::Large));
    });
}
