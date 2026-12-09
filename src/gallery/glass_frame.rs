//! Gallery page: Glass frame (`.lg-glass`) (task 2A in PLAN.md).

use eframe::egui::{self, Color32};
use liquidglass::widgets::glass_frame::{GlassFrame, Variant};

#[derive(Default)]
pub struct State;

pub fn show(ui: &mut egui::Ui, _state: &mut State) {
    ui.horizontal_wrapped(|ui| {
        card(ui, GlassFrame::new().corner(24.0), "Default");
        card(
            ui,
            GlassFrame::new().corner(24.0).variant(Variant::Regular),
            "Regular",
        );
        card(
            ui,
            GlassFrame::new().corner(24.0).variant(Variant::Clear),
            "Clear",
        );
        card(
            ui,
            GlassFrame::new()
                .corner(24.0)
                .tint(Color32::from_rgb(0x00, 0x88, 0xff)),
            "Tinted",
        );
        card(
            ui,
            GlassFrame::new()
                .corner(24.0)
                .variant(Variant::Clear)
                .tint(Color32::from_rgb(0xff, 0x37, 0x5f)),
            "Clear, tinted",
        );
        card(ui, GlassFrame::new().corner(f32::INFINITY), "Pill");
    });
}

fn card(ui: &mut egui::Ui, frame: GlassFrame, title: &str) {
    frame.show(ui, |ui| {
        egui::Frame::new().inner_margin(16.0).show(ui, |ui| {
            ui.set_width(150.0);
            ui.label(title);
        });
    });
}
