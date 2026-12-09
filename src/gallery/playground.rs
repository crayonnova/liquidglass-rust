//! Gallery page: free glass to tune by hand. Drag the shapes; press to see the press spring.

use eframe::egui::{self, Color32, Rect, Sense, Vec2};
use liquidglass::{Tune, glass, press};

pub struct State {
    tune: Tune,
    tint: f32,
    radius: f32,
    pill: Vec2,
    circle: Vec2,
}

impl Default for State {
    fn default() -> Self {
        Self {
            tune: Tune::GLASS,
            tint: 0.0,
            radius: 90.0,
            pill: Vec2::new(-180.0, 0.0),
            circle: Vec2::new(200.0, 0.0),
        }
    }
}

/// Tune sliders, shown in the side panel.
pub fn controls(ui: &mut egui::Ui, s: &mut State) {
    ui.horizontal_wrapped(|ui| {
        for (name, tune) in [("Glass", Tune::GLASS), ("Switch thumb", Tune::SWITCH), ("Slider thumb", Tune::SLIDER)] {
            if ui.button(name).clicked() {
                s.tune = tune;
            }
        }
    });
    let t = &mut s.tune;
    ui.add(egui::Slider::new(&mut s.radius, 20.0..=300.0).text("circle radius"));
    ui.add(egui::Slider::new(&mut t.depth, 0.0..=1.0).text("depth"));
    ui.add(egui::Slider::new(&mut t.max_depth, 4.0..=300.0).text("max depth"));
    ui.add(egui::Slider::new(&mut t.bend, 0.0..=4.0).text("bend"));
    ui.add(egui::Slider::new(&mut t.dispersion, -2.0..=2.0).text("dispersion"));
    ui.add(egui::Slider::new(&mut t.blur, 0.0..=20.0).text("blur"));
    ui.add(egui::Slider::new(&mut t.zoom, 0.25..=3.0).text("zoom"));
    ui.add(egui::Slider::new(&mut t.saturate, 0.0..=3.0).text("saturate"));
    ui.add(egui::Slider::new(&mut t.gain, 0.5..=2.0).text("gain"));
    ui.add(egui::Slider::new(&mut t.rim, 0.0..=1.0).text("rim"));
    ui.add(egui::Slider::new(&mut s.tint, 0.0..=1.0).text("white tint"));
}

pub fn show(ui: &mut egui::Ui, s: &mut State) {
    let centre = ui.max_rect().center();
    let (tune, tint) = (s.tune, Color32::from_white_alpha((s.tint * 255.0) as u8));
    let circle = Vec2::splat(2.0 * s.radius);
    for (name, offset, size) in [("pill", &mut s.pill, Vec2::new(280.0, 100.0)), ("circle", &mut s.circle, circle)] {
        let rect = Rect::from_center_size(centre + *offset, size);
        let response = ui.interact(rect, ui.scope_id().with(name), Sense::click_and_drag());
        *offset += response.drag_delta();
        let drawn = press::rect(ui, &response, true);
        glass::paint(ui.painter(), drawn, f32::INFINITY, tune, tint);
    }
}
