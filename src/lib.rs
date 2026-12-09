//! Liquid Glass UI components for egui, ported from liquidglass-web
//! (<https://github.com/crayonnova/liquidglass-web>).
//!
//! Call [`install`] once from the eframe app constructor (glow renderer), then
//! use the widgets. Glass bends whatever was painted under it earlier in the frame.

pub mod focus;
pub mod glass;
pub mod press;
pub mod spring;
pub mod theme;
pub mod widgets;

pub use glass::{Tune, install};
pub use theme::Theme;
