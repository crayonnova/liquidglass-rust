//! CSS `:focus-visible` for egui: a focus ring only when focus came from the
//! keyboard. egui focuses a widget on click too, and upstream shows no ring then.

use eframe::egui::{self, Event, Response};

/// Whether `response` should show its focus ring: focused, and the last input
/// was a key press rather than a pointer press.
pub fn visible(ui: &egui::Ui, response: &Response) -> bool {
    let (key, pointer) = ui.input(|i| {
        let key = i.events.iter().any(|e| matches!(e, Event::Key { pressed: true, .. }));
        (key, i.pointer.any_pressed())
    });
    // Updated on every call, focused or not, so a click elsewhere is never missed.
    let keyboard = ui.ctx().data_mut(|d| {
        let k = d.get_temp_mut_or_insert_with(egui::Id::unique("liquidglass::focus::keyboard"), || false);
        if pointer {
            *k = false;
        }
        if key {
            *k = true;
        }
        *k
    });
    keyboard && response.has_focus()
}
