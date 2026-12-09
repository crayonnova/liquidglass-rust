//! Gallery demo for the `liquidglass` crate: every component over a busy backdrop.
//! Runs on Linux/Windows (glutin + OpenGL) and the web (WebGL2).

// No console window behind the app in Windows release builds.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod gallery;

use eframe::egui;

#[cfg(not(target_arch = "wasm32"))]
fn main() -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1100.0, 700.0])
            .with_title("liquidglass"),
        renderer: eframe::Renderer::Glow,
        ..Default::default()
    };
    eframe::run_native("liquidglass", options, Box::new(|cc| Ok(Box::new(App::new(cc)?))))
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
            .start(canvas, eframe::WebOptions::default(), Box::new(|cc| Ok(Box::new(App::new(cc)?))))
            .await;
        if let Err(e) = started {
            web_sys::console::error_1(&e);
        }
    });
}

struct App {
    gallery: gallery::Gallery,
}

impl App {
    fn new(cc: &eframe::CreationContext<'_>) -> Result<Self, String> {
        liquidglass::install(cc)?;
        Ok(Self {
            gallery: gallery::Gallery::default(),
        })
    }
}

impl eframe::App for App {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        egui::Panel::right("pages").show(ui, |ui| self.gallery.side(ui));
        egui::CentralPanel::default()
            .frame(egui::Frame::NONE)
            .show(ui, |ui| self.gallery.show(ui));
    }
}
