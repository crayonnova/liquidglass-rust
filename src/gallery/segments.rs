//! Gallery page: segmented control in its three sizes, and tab bars with and without icons.

use eframe::egui;
use liquidglass::widgets::segments::{Segmented, Size, Tab, TabBar};

#[derive(Default)]
pub struct State {
    sizes: [usize; 3],
    tabs: usize,
    icons: usize,
}

pub fn show(ui: &mut egui::Ui, s: &mut State) {
    ui.vertical(|ui| {
        for (i, (name, size)) in [
            ("Segmented, small", Size::Sm),
            ("Segmented, medium", Size::Md),
            ("Segmented, large", Size::Lg),
        ]
        .into_iter()
        .enumerate()
        {
            ui.label(name);
            ui.add(Segmented::new(&mut s.sizes[i], ["Day", "Week", "Month"]).size(size));
            ui.add_space(12.0);
        }
        ui.label("Tab bar");
        ui.add(TabBar::new(&mut s.tabs, ["Home", "Search", "Library"]));
        ui.add_space(12.0);
        ui.label("Tab bar with icons");
        ui.add(TabBar::new(
            &mut s.icons,
            [
                Tab {
                    label: "Home",
                    icon: Some("🏠"),
                },
                Tab {
                    label: "Search",
                    icon: Some("🔍"),
                },
                Tab {
                    label: "Library",
                    icon: Some("📚"),
                },
            ],
        ));
    });
}
