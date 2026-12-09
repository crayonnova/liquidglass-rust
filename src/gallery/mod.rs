//! The demo app's pages: one per component, over a busy backdrop so the bend shows.

mod button;
mod checkbox;
mod combobox;
mod dialog;
mod glass_frame;
mod input;
mod menu;
mod playground;
mod progress;
mod segments;
mod select;
mod sheet;
mod sidebar;
mod slider;
mod spinner;
mod stepper;
mod switch;
mod toolbar;

use eframe::egui::{self, Color32, FontId, Rect, pos2};

const PAGES: [&str; 18] = [
    "Glass playground",
    "Glass",
    "Button",
    "Spinner",
    "Progress",
    "Switch",
    "Checkbox & radio",
    "Slider",
    "Stepper",
    "Segmented & tab bar",
    "Input & search",
    "Select",
    "Dialog & modal",
    "Sheet",
    "Menu & context menu",
    "Combobox",
    "Toolbar & scroll area",
    "Sidebar",
];

#[derive(Default)]
pub struct Gallery {
    page: usize,
    backdrop: Option<egui::TextureHandle>,
    playground: playground::State,
    glass_frame: glass_frame::State,
    button: button::State,
    spinner: spinner::State,
    progress: progress::State,
    switch: switch::State,
    checkbox: checkbox::State,
    slider: slider::State,
    stepper: stepper::State,
    segments: segments::State,
    input: input::State,
    select: select::State,
    dialog: dialog::State,
    sheet: sheet::State,
    menu: menu::State,
    combobox: combobox::State,
    toolbar: toolbar::State,
    sidebar: sidebar::State,
}

impl Gallery {
    /// Page list, theme switch and the current page's controls.
    pub fn side(&mut self, ui: &mut egui::Ui) {
        // Text, not egui's icon buttons: default_fonts has no sun/moon glyphs.
        let mut pref = ui.ctx().options(|o| o.theme_preference);
        ui.horizontal(|ui| {
            for (p, name) in [(egui::ThemePreference::System, "System"), (egui::ThemePreference::Light, "Light"), (egui::ThemePreference::Dark, "Dark")] {
                ui.selectable_value(&mut pref, p, name);
            }
        });
        ui.ctx().set_theme(pref);
        ui.separator();
        for (i, title) in PAGES.iter().enumerate() {
            ui.selectable_value(&mut self.page, i, *title);
        }
        if self.page == 0 {
            ui.separator();
            playground::controls(ui, &mut self.playground);
        }
    }

    /// Backdrop, then the current page over it.
    pub fn show(&mut self, ui: &mut egui::Ui) {
        let area = ui.max_rect();
        let texture = self.backdrop.get_or_insert_with(|| {
            let [w, h] = BACKDROP;
            let image = egui::ColorImage::from_rgba_unmultiplied([w, h], &backdrop(w, h));
            ui.ctx().load_texture("backdrop", image, egui::TextureOptions::LINEAR)
        });
        let painter = ui.painter();
        painter.image(texture.id(), area, Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)), Color32::WHITE);
        // Text on the backdrop: glass must bend egui's own drawing, not just the image.
        for (i, line) in ["Liquid Glass", "egui · glow", "liquidglass-rust"].iter().enumerate() {
            let at = area.left_top() + egui::vec2(40.0, 60.0 + 150.0 * i as f32);
            painter.text(at, egui::Align2::LEFT_TOP, *line, FontId::proportional(84.0), Color32::from_black_alpha(200));
        }

        let inner = ui.max_rect().shrink(24.0);
        ui.scope_builder(egui::UiBuilder::new().max_rect(inner), |ui| match self.page {
            0 => playground::show(ui, &mut self.playground),
            1 => glass_frame::show(ui, &mut self.glass_frame),
            2 => button::show(ui, &mut self.button),
            3 => spinner::show(ui, &mut self.spinner),
            4 => progress::show(ui, &mut self.progress),
            5 => switch::show(ui, &mut self.switch),
            6 => checkbox::show(ui, &mut self.checkbox),
            7 => slider::show(ui, &mut self.slider),
            8 => stepper::show(ui, &mut self.stepper),
            9 => segments::show(ui, &mut self.segments),
            10 => input::show(ui, &mut self.input),
            11 => select::show(ui, &mut self.select),
            12 => dialog::show(ui, &mut self.dialog),
            13 => sheet::show(ui, &mut self.sheet),
            14 => menu::show(ui, &mut self.menu),
            15 => combobox::show(ui, &mut self.combobox),
            16 => toolbar::show(ui, &mut self.toolbar),
            _ => sidebar::show(ui, &mut self.sidebar),
        });
    }
}

const BACKDROP: [usize; 2] = [1600, 1000];

/// Busy procedural backdrop (gradient, checker, grid lines) so bending is visible.
/// ponytail: procedural only; load a photo via the `image` crate if real ones are wanted.
fn backdrop(w: usize, h: usize) -> Vec<u8> {
    let mut px = Vec::with_capacity(w * h * 4);
    for y in 0..h {
        for x in 0..w {
            let (u, v) = (x as f32 / w as f32, y as f32 / h as f32);
            let checker = if (x / 80 + y / 80) % 2 == 0 { 1.0 } else { 0.82 };
            let line = if x % 40 < 3 || y % 40 < 3 { 0.35 } else { 1.0 };
            let stripe = if (x + y) % 160 < 20 { 0.6 } else { 1.0 };
            let k = checker * line * stripe * 255.0;
            px.extend_from_slice(&[(u * k) as u8, ((1.0 - v) * 0.8 * k) as u8, ((0.4 + 0.6 * v) * k) as u8, 255]);
        }
    }
    px
}
