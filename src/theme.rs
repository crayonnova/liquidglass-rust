//! Colours and finish values from liquidglass-web `src/styles.css`
//! (`:root` = light, `[data-theme="dark"]` = dark). Only what the core components use.

use eframe::egui::{self, Color32};

const fn rgba(r: u8, g: u8, b: u8, a: f32) -> Color32 {
    Color32::from_rgba_unmultiplied_const(r, g, b, (a * 255.0 + 0.5) as u8)
}

/// One palette; pick with [`Theme::of`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Theme {
    pub foreground: Color32,
    pub muted: Color32,
    /// Generic glass tint (`--lg-glass`), and while pressed/active.
    pub glass: Color32,
    pub glass_active: Color32,
    /// `data-variant="clear"` glass.
    pub glass_clear: Color32,
    pub glass_clear_active: Color32,
    /// Hairline round glass.
    pub edge: Color32,
    pub drop: Color32,
    pub selection: Color32,
    pub hover: Color32,
    pub separator: Color32,
    pub segment_track: Color32,
    pub segment_thumb: Color32,
    pub segment_label: Color32,
    /// Slider/switch track, progress rail.
    pub track: Color32,
    pub rail: Color32,
    pub destructive: Color32,
    /// Switch on.
    pub on: Color32,
    /// Accent: filled buttons, slider fill, checkbox.
    pub fill: Color32,
    pub ring: Color32,
    pub shadow: Color32,
    /// Text-field glass and finish (`--lg-field-*`).
    pub field_glass: Color32,
    pub field_glass_active: Color32,
    pub field_saturate: f32,
    pub field_gain: f32,
    pub field_shine: f32,
    pub placeholder: Color32,
    /// Rim light strength on generic glass (`--lg-rim-shine`).
    pub rim_shine: f32,
    /// Hairline outside a field or checkbox (`--lg-field-outline`).
    pub field_outline: Color32,
    /// Pressed stepper button (`--lg-highlight`).
    pub highlight: Color32,
    /// Tab bar selection under its label, light and dark (`--lg-tab-selection`, `--lg-tab-well`).
    pub tab_selection: Color32,
    pub tab_well: Color32,
    /// Icon tab bar's selected label: the fill mixed toward this colour, alpha = weight (`--lg-tab-vivid`).
    pub tab_vivid: Color32,
    /// Clear button disc (`--lg-input-clear`).
    pub input_clear: Color32,
    /// Keycap fill (`--lg-within`).
    pub within: Color32,
    /// Modal card's glass (`--lg-surface`).
    pub surface: Color32,
    /// Sidebar panel glass (`--lg-sidebar-glass`).
    pub sidebar_glass: Color32,
}

impl Theme {
    pub const LIGHT: Self = Self {
        foreground: rgba(0, 0, 0, 0.88),
        muted: rgba(60, 60, 67, 0.6),
        glass: rgba(255, 255, 255, 0.6),
        glass_active: rgba(236, 236, 240, 0.85),
        glass_clear: rgba(255, 255, 255, 0.14),
        glass_clear_active: rgba(255, 255, 255, 0.28),
        edge: rgba(0, 0, 0, 0.08),
        drop: rgba(0, 0, 0, 0.06),
        selection: rgba(0, 0, 0, 0.1),
        hover: rgba(0, 0, 0, 0.05),
        separator: rgba(60, 60, 67, 0.15),
        segment_track: rgba(118, 118, 128, 0.12),
        segment_thumb: rgba(255, 255, 255, 1.0),
        segment_label: rgba(0, 0, 0, 1.0),
        track: rgba(59, 59, 66, 0.3),
        rail: rgba(0, 0, 0, 0.1),
        destructive: Color32::from_rgb(0xff, 0x38, 0x3c),
        on: Color32::from_rgb(0x34, 0xc7, 0x59),
        fill: Color32::from_rgb(0x00, 0x88, 0xff),
        ring: rgba(0, 0, 0, 0.4),
        shadow: rgba(25, 25, 35, 0.12),
        field_glass: rgba(252, 252, 252, 0.5),
        field_glass_active: rgba(236, 236, 240, 0.8),
        field_saturate: 1.95,
        field_gain: 1.0,
        field_shine: 0.5,
        placeholder: rgba(0, 0, 0, 0.5),
        rim_shine: 0.3,
        field_outline: rgba(0, 0, 0, 0.06),
        highlight: rgba(60, 60, 67, 0.09),
        tab_selection: rgba(0, 0, 0, 0.1),
        tab_well: Color32::TRANSPARENT,
        tab_vivid: rgba(0, 0, 0, 0.08),
        input_clear: rgba(0, 0, 0, 0.5),
        within: rgba(0, 0, 0, 0.06),
        surface: rgba(250, 250, 252, 0.86),
        sidebar_glass: rgba(227, 226, 225, 0.6),
    };

    pub const DARK: Self = Self {
        foreground: rgba(255, 255, 255, 1.0),
        muted: rgba(235, 235, 245, 0.6),
        glass: rgba(40, 40, 40, 0.62),
        glass_active: rgba(70, 70, 70, 0.62),
        glass_clear: rgba(255, 255, 255, 0.12),
        glass_clear_active: rgba(255, 255, 255, 0.24),
        edge: rgba(255, 255, 255, 0.08),
        drop: Color32::TRANSPARENT,
        selection: rgba(255, 255, 255, 0.145),
        hover: rgba(255, 255, 255, 0.1),
        separator: rgba(235, 235, 245, 0.16),
        segment_track: Color32::TRANSPARENT,
        segment_thumb: rgba(235, 235, 245, 0.3),
        segment_label: rgba(255, 255, 255, 1.0),
        track: rgba(235, 235, 245, 0.3),
        rail: rgba(255, 255, 255, 0.1),
        destructive: Color32::from_rgb(0xff, 0x42, 0x45),
        on: Color32::from_rgb(0x30, 0xd1, 0x58),
        fill: Color32::from_rgb(0x00, 0x91, 0xff),
        ring: rgba(255, 255, 255, 0.5),
        shadow: rgba(0, 0, 0, 0.38),
        field_glass: rgba(110, 110, 110, 0.35),
        field_glass_active: rgba(150, 150, 150, 0.4),
        field_saturate: 1.7,
        field_gain: 1.1,
        field_shine: 0.27,
        placeholder: rgba(255, 255, 255, 0.66),
        rim_shine: 0.13,
        field_outline: rgba(0, 0, 0, 0.2),
        highlight: rgba(235, 235, 245, 0.13),
        tab_selection: Color32::TRANSPARENT,
        tab_well: rgba(0, 0, 0, 0.25),
        tab_vivid: rgba(255, 255, 255, 0.18),
        input_clear: rgba(255, 255, 255, 0.55),
        within: rgba(255, 255, 255, 0.09),
        surface: rgba(28, 28, 31, 0.86),
        sidebar_glass: rgba(19, 19, 19, 0.62),
    };

    /// Light or dark, following egui's visuals.
    pub fn of(ui: &egui::Ui) -> &'static Self {
        if ui.visuals().dark_mode { &Self::DARK } else { &Self::LIGHT }
    }
}
