//! PoC: a liquid glass circle in egui, ported from liquidglass-web.
//! Runs on Linux/Windows (glutin + OpenGL) and the web (WebGL2).

// No console window behind the app in Windows release builds.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod glass;

use std::sync::Arc;

use eframe::egui;
use glass::{Glass, Tune, Uniforms};

const BACKDROP: [u32; 2] = [1600, 1000];

#[cfg(not(target_arch = "wasm32"))]
fn main() -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1000.0, 640.0])
            .with_title("liquidglass"),
        renderer: eframe::Renderer::Glow,
        ..Default::default()
    };
    eframe::run_native(
        "liquidglass",
        options,
        Box::new(|cc| Ok(Box::new(App::new(cc)?))),
    )
}

/// Web: draws into `<canvas id="canvas">` from `index.html`.
#[cfg(target_arch = "wasm32")]
fn main() {
    use eframe::wasm_bindgen::JsCast as _;
    use eframe::web_sys;

    wasm_bindgen_futures::spawn_local(async {
        let Some(canvas) = web_sys::window()
            .and_then(|w| w.document())
            .and_then(|d| d.get_element_by_id("canvas"))
            .and_then(|e| e.dyn_into::<web_sys::HtmlCanvasElement>().ok())
        else {
            web_sys::console::error_1(&"no <canvas id=\"canvas\"> in page".into());
            return;
        };
        let started = eframe::WebRunner::new()
            .start(
                canvas,
                eframe::WebOptions::default(),
                Box::new(|cc| Ok(Box::new(App::new(cc)?))),
            )
            .await;
        if let Err(e) = started {
            web_sys::console::error_1(&e);
        }
    });
}

struct App {
    glass: Arc<Glass>,
    tune: Tune,
    radius: f32,
    tint: f32,
    /// Circle centre relative to the canvas, in points; `None` until first frame centres it.
    centre: Option<egui::Vec2>,
}

impl App {
    fn new(cc: &eframe::CreationContext<'_>) -> Result<Self, String> {
        let gl = cc.gl.as_ref().ok_or("glow backend unavailable")?;
        let glass = Glass::new(gl, &glass::backdrop(BACKDROP[0], BACKDROP[1]), BACKDROP)?;
        Ok(Self {
            glass: Arc::new(glass),
            tune: Tune::SWITCH,
            radius: 120.0,
            tint: 0.0,
            centre: None,
        })
    }

    fn controls(&mut self, ui: &mut egui::Ui) {
        ui.heading("Glass");
        ui.horizontal(|ui| {
            if ui.button("Switch thumb").clicked() {
                self.tune = Tune::SWITCH;
            }
            if ui.button("Slider thumb").clicked() {
                self.tune = Tune::SLIDER;
            }
        });
        let t = &mut self.tune;
        ui.add(egui::Slider::new(&mut self.radius, 20.0..=300.0).text("radius"));
        ui.add(egui::Slider::new(&mut t.depth, 0.0..=1.0).text("depth"));
        ui.add(egui::Slider::new(&mut t.bend, 0.0..=4.0).text("bend"));
        ui.add(egui::Slider::new(&mut t.dispersion, -2.0..=2.0).text("dispersion"));
        ui.add(egui::Slider::new(&mut t.blur, 0.0..=20.0).text("blur"));
        ui.add(egui::Slider::new(&mut t.zoom, 0.25..=3.0).text("zoom"));
        ui.add(egui::Slider::new(&mut t.saturate, 0.0..=3.0).text("saturate"));
        ui.add(egui::Slider::new(&mut t.rim, 0.0..=1.0).text("rim"));
        ui.add(egui::Slider::new(&mut self.tint, 0.0..=1.0).text("white tint"));
        ui.label("Drag the canvas to move the glass.");
    }
}

impl eframe::App for App {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        egui::Panel::right("controls").show(ui, |ui| self.controls(ui));
        egui::CentralPanel::default()
            .frame(egui::Frame::NONE)
            .show(ui, |ui| {
                let (rect, response) =
                    ui.allocate_exact_size(ui.available_size(), egui::Sense::drag());
                let centre = self.centre.get_or_insert(rect.size() / 2.0);
                *centre += response.drag_delta();
                let (glass, tune, radius, tint, centre) = (
                    Arc::clone(&self.glass),
                    self.tune,
                    self.radius,
                    self.tint,
                    *centre,
                );
                let callback = eframe::egui_glow::CallbackFn::new(move |info, painter| {
                    let u = Uniforms::new(
                        &tune,
                        [info.viewport.width(), info.viewport.height()],
                        [centre.x, centre.y],
                        radius,
                        info.pixels_per_point,
                        glass.texels(),
                        [1.0, 1.0, 1.0, tint],
                    );
                    glass.paint(painter.gl(), &u);
                });
                ui.painter().add(egui::PaintCallback {
                    rect,
                    callback: Arc::new(callback),
                });
            });
    }

    fn on_exit(&mut self, gl: Option<&eframe::glow::Context>) {
        if let Some(gl) = gl {
            self.glass.destroy(gl);
        }
    }
}
