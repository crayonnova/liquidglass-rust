//! Pressed glass grows and, dragged, stretches along the drag and follows it a
//! little. Port of liquidglass-web `src/engine/press.ts`.
//!
//! ponytail: a key press (Enter/Space) shows no press; upstream holds it 120ms.
//! ponytail: stretch picks the drag's dominant axis, so it flips at 45°; upstream blends.

use eframe::egui::{self, Pos2, Rect, Response, Vec2};

use crate::spring::Spring;

struct Feel {
    /// How many points the longer side grows while pressed.
    grow: f32,
    /// (stiffness, damping) of the spring towards the pressed shape.
    press: (f32, f32),
}

/// A mouse press stays subtle.
const POINTER: Feel = Feel {
    grow: 6.0,
    press: (417.6, 29.2),
};
/// A finger gets the iOS 26 glass button: grows ~15pt.
const TOUCH: Feel = Feel {
    grow: 15.0,
    press: (515.0, 27.3),
};
/// Release always bounces back past rest: (stiffness, damping).
const RELEASE: (f32, f32) = (250.0, 11.8);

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
    let (stiffness, damping) = if target == [1.0, 1.0, 0.0, 0.0] { RELEASE } else { feel.press };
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
    let rubber = 1.0 - 1.0 / (1.0 + length / size.y);
    let stretch = 1.0 + 0.15 * rubber;
    let (sx, sy) = if n.x.abs() > n.y.abs() {
        (stretch, 1.0 / stretch)
    } else {
        (1.0 / stretch, stretch)
    };
    let follow = rubber * 0.25 * size.x.min(size.y);
    [base * sx, base * sy, n.x * follow, n.y * follow]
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
        // 60px drag on 120x40: d = (20, 0) after the aspect split, rubber = 1/3.
        let [sx, sy, tx, ty] = pressed(&POINTER, Vec2::new(120.0, 40.0), Pos2::ZERO, Pos2::new(60.0, 0.0), true);
        let stretch = 1.0 + 0.15 / 3.0;
        assert!((sx - 1.05 * stretch).abs() < 1e-5 && (sy - 1.05 / stretch).abs() < 1e-5, "{sx} {sy}");
        assert!((tx - 40.0 / 3.0 * 0.25).abs() < 1e-5 && ty == 0.0, "{tx} {ty}");
    }

    #[test]
    fn rubber_band_saturates_below_one() {
        // Far drag: rubber -> 1, so stretch -> 1.15 and follow -> 0.25 * short side.
        let [_, _, tx, _] = pressed(&TOUCH, Vec2::new(120.0, 40.0), Pos2::ZERO, Pos2::new(1e6, 0.0), true);
        assert!((tx - 10.0).abs() < 1e-2, "{tx}");
    }
}
