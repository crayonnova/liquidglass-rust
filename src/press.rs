//! Pressed glass grows and, dragged, stretches along the drag and follows it a
//! little. Port of liquidglass-web `src/engine/press.ts`.
//!
//! ponytail: a key press (Enter/Space) shows no press; upstream holds it 120ms.

use eframe::egui::{self, Pos2, Rect, Response, Vec2};

use crate::spring::Spring;

struct Feel {
    /// How many points the longer side grows while pressed.
    grow: f32,
    press: (f32, f32),
    release: (f32, f32),
}

/// A mouse press stays subtle.
const POINTER: Feel = Feel {
    grow: 6.0,
    press: (417.6, 29.2),
    release: (230.0, 23.7),
};
/// A finger gets the iOS 26 glass button: grows ~15pt, bounces back past rest on release.
const TOUCH: Feel = Feel {
    grow: 15.0,
    press: (515.0, 27.3),
    release: (250.0, 11.8),
};

/// Where `rect` is drawn while `response` is pressed: scaled about its centre
/// and moved. `stretches = false` keeps its shape and place (`--lg-press-stretch: none`).
/// Disabled widgets don't press.
pub fn rect(ui: &egui::Ui, response: &Response, stretches: bool) -> Rect {
    let (touch, origin, now) = ui.input(|i| (i.any_touches(), i.pointer.press_origin(), i.pointer.interact_pos()));
    let feel = if touch { &TOUCH } else { &POINTER };
    let size = response.rect.size();
    let target = match (response.enabled() && response.is_pointer_button_down_on(), origin, now) {
        (true, Some(origin), Some(now)) => pressed(feel, size, origin, now, stretches),
        _ => [1.0, 1.0, 0.0, 0.0],
    };
    let (stiffness, damping) = if target == [1.0, 1.0, 0.0, 0.0] { feel.release } else { feel.press };
    let [sx, sy, tx, ty] = std::array::from_fn(|i| {
        let rest = if i < 2 { 1.0 } else { 0.0 };
        Spring::animate(
            ui,
            response.id.with(("press", i)),
            target[i],
            || Spring::new(rest, stiffness, damping),
            |s| s.tune(stiffness, damping),
        )
    });
    Rect::from_center_size(
        response.rect.center() + Vec2::new(tx, ty),
        Vec2::new(size.x * sx, size.y * sy),
    )
}

/// press.ts `track()`: [scale x, scale y, translate x, translate y].
fn pressed(feel: &Feel, size: Vec2, origin: Pos2, now: Pos2, stretches: bool) -> [f32; 4] {
    let base = 1.0 + feel.grow / size.x.max(size.y);
    let aspect = size.x / size.y;
    let d = Vec2::new((now.x - origin.x) / aspect, now.y - origin.y);
    let length = d.length();
    if length == 0.0 || !stretches {
        return [base, base, 0.0, 0.0];
    }
    let n = d / length;
    let rubber = 1.0 - 1.0 / (1.0 + length / size.y / (5.0 * aspect));
    let stretch = 1.0 + (6.0 / size.y) * rubber * (n.x.abs() - n.y.abs()).abs();
    let (sx, sy) = if n.x.abs() > n.y.abs() {
        (stretch, 1.0 / stretch)
    } else {
        (1.0 / stretch, stretch)
    };
    [base * sx, base * sy, n.x * 8.0 * rubber, n.y * 8.0 * rubber]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn still_press_grows_evenly() {
        let p = pressed(&POINTER, Vec2::new(120.0, 40.0), Pos2::ZERO, Pos2::ZERO, true);
        assert!((p[0] - 1.05).abs() < 1e-6 && p[0] == p[1] && p[2..] == [0.0, 0.0], "{p:?}");
    }

    #[test]
    fn sideways_drag_stretches_wide_and_follows() {
        let [sx, sy, tx, ty] = pressed(&POINTER, Vec2::new(120.0, 40.0), Pos2::ZERO, Pos2::new(60.0, 0.0), true);
        assert!(sx > 1.05 && sy < 1.05, "{sx} {sy}");
        assert!(tx > 0.0 && ty == 0.0);
    }
}
