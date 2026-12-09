//! Gallery page: Dialog and Modal (`.lg-dialog`, `.lg-modal`) (task 4A in PLAN.md).

use eframe::egui;
use liquidglass::widgets::button::Button;
use liquidglass::widgets::dialog::Dialog;
use liquidglass::widgets::modal::Modal;

#[derive(Default)]
pub struct State {
    dialog: bool,
    alert: bool,
    modal: bool,
    long: bool,
    last: &'static str,
}

pub fn show(ui: &mut egui::Ui, s: &mut State) {
    let ctx = ui.ctx().clone();
    ui.horizontal_wrapped(|ui| {
        if ui.add(Button::new("Dialog")).clicked() {
            s.dialog = true;
        }
        if ui.add(Button::new("Alert")).clicked() {
            s.alert = true;
        }
        if ui.add(Button::new("Modal")).clicked() {
            s.modal = true;
        }
        if ui.add(Button::new("Long modal")).clicked() {
            s.long = true;
        }
    });
    ui.add_space(12.0);
    ui.label(format!("Last choice: {}", if s.last.is_empty() { "none" } else { s.last }));

    let choice = Dialog::new(&mut s.dialog, "Discard changes?")
        .description("Your edits to this project will be lost.")
        .show(&ctx, |ui| {
            let mut pick = None;
            ui.horizontal(|ui| {
                if ui.add(Button::new("Cancel")).clicked() {
                    pick = Some("Cancel");
                }
                if ui.add(Button::new("Discard").destructive()).clicked() {
                    pick = Some("Discard");
                }
            });
            pick
        });
    if let Some(pick) = choice.and_then(|r| r.inner) {
        s.last = pick;
        s.dialog = false;
    }

    let choice = Dialog::new(&mut s.alert, "Update available")
        .description("Version 2.1 is ready to install.")
        .dismissible(false)
        .show(&ctx, |ui| {
            let mut pick = None;
            ui.horizontal(|ui| {
                if ui.add(Button::new("Later")).clicked() {
                    pick = Some("Later");
                }
                if ui.add(Button::new("Install").filled()).clicked() {
                    pick = Some("Install");
                }
            });
            pick
        });
    if let Some(pick) = choice.and_then(|r| r.inner) {
        s.last = pick;
        s.alert = false;
    }

    let choice = Modal::new(&mut s.modal, "New project").show(&ctx, |ui| {
        let mut pick = None;
        ui.label("Name it, pick a folder and a template. You can change all of this later.");
        ui.add_space(16.0);
        ui.horizontal(|ui| {
            if ui.add(Button::new("Create").filled()).clicked() {
                pick = Some("Create");
            }
        });
        pick
    });
    if let Some(pick) = choice.and_then(|r| r.inner) {
        s.last = pick;
        s.modal = false;
    }

    let choice = Modal::new(&mut s.long, "Terms").show(&ctx, |ui| {
        let mut pick = None;
        for i in 1..=40 {
            ui.label(format!("{i}. The body scrolls under the bar; the bar stays on top of it."));
        }
        ui.add_space(16.0);
        if ui.add(Button::new("Agree").filled()).clicked() {
            pick = Some("Agree");
        }
        pick
    });
    if let Some(pick) = choice.and_then(|r| r.inner) {
        s.last = pick;
        s.long = false;
    }
}
