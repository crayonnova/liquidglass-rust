//! The core-tier components (upstream `src/core.ts`). One module per component;
//! widgets are re-exported here.

pub mod button;
pub mod checkbox;
pub mod combobox;
pub mod context_menu;
pub mod dialog;
pub mod glass_frame;
pub mod input;
pub mod menu;
pub mod modal;
pub mod progress;
pub mod scroll_area;
pub mod segments;
pub mod select;
pub mod sheet;
pub mod sidebar;
pub mod slider;
pub mod spinner;
pub mod stepper;
pub mod switch;
pub mod toolbar;

// Each module's `Size`/`Variant` stays module-qualified (`button::Size`): the sets differ per component.
pub use button::Button;
pub use checkbox::{Checkbox, Radio};
pub use glass_frame::GlassFrame;
pub use input::Input;
pub use progress::Progress;
pub use segments::{Segmented, Tab, TabBar};
pub use select::Select;
pub use slider::Slider;
pub use spinner::Spinner;
pub use stepper::Stepper;
pub use switch::Switch;
