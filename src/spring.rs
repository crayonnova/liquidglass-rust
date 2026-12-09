//! Damped spring, exact port of liquidglass-web `src/engine/spring.ts` (`advance`).
//!
//! Widgets keep one per animated value in egui memory ([`Spring::animate`]) and
//! step it with the frame time, asking for repaints while it moves.

use eframe::egui;

/// A value heading for `target` as a mass on a damped spring.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Spring {
    pub value: f32,
    pub target: f32,
    pub velocity: f32,
    pub stiffness: f32,
    pub damping: f32,
}

impl Spring {
    pub fn new(value: f32, stiffness: f32, damping: f32) -> Self {
        Self {
            value,
            target: value,
            velocity: 0.0,
            stiffness,
            damping,
        }
    }

    /// Heads for `target`: at once if `instant`; `velocity` (units/s) throws it, as a drag let go.
    pub fn set(&mut self, target: f32, instant: bool, velocity: Option<f32>) {
        self.target = target;
        if let Some(v) = velocity {
            self.velocity = v;
        }
        if instant {
            self.value = target;
            self.velocity = 0.0;
        }
    }

    pub fn tune(&mut self, stiffness: f32, damping: f32) {
        self.stiffness = stiffness;
        self.damping = damping;
    }

    pub fn moving(&self) -> bool {
        self.value != self.target || self.velocity != 0.0
    }

    /// Advances `dt` seconds (clamped to 0..0.1 as spring.ts does). Returns whether it still moves.
    pub fn step(&mut self, dt: f32) -> bool {
        if !self.moving() {
            return false;
        }
        // f64 inside: exp() of large negative roots loses the tail in f32.
        let dt = f64::from(dt.clamp(0.0, 0.1));
        let x = f64::from(self.value - self.target);
        let v = f64::from(self.velocity);
        let k = f64::from(self.stiffness);
        let half = f64::from(self.damping) / 2.0;
        let discriminant = half * half - k;

        let (x, v) = if discriminant.abs() < 1e-4 {
            let decay = (-half * dt).exp();
            let b = v + half * x;
            (decay * (x + b * dt), decay * (v - half * b * dt))
        } else if discriminant > 0.0 {
            let root = discriminant.sqrt();
            let (r1, r2) = (-half + root, -half - root);
            let a = (v - r2 * x) / (r1 - r2);
            let b = x - a;
            let (e1, e2) = ((r1 * dt).exp(), (r2 * dt).exp());
            (a * e1 + b * e2, a * r1 * e1 + b * r2 * e2)
        } else {
            let omega = (-discriminant).sqrt();
            let decay = (-half * dt).exp();
            let (sin, cos) = (omega * dt).sin_cos();
            (
                decay * (x * cos + ((v + half * x) / omega) * sin),
                decay * (v * cos - ((half * v + k * x) / omega) * sin),
            )
        };
        self.value = self.target + x as f32;
        self.velocity = v as f32;
        if (self.value - self.target).abs() < 1e-4 && self.velocity.abs() < 1e-3 {
            self.value = self.target;
            self.velocity = 0.0;
        }
        self.moving()
    }

    /// The spring stored under `id`, made by `init` the first time, moved to
    /// `target` and stepped one frame. Requests a repaint while it moves.
    /// `ui.style().animation_time == 0` (reduced motion) snaps it.
    pub fn animate(
        ui: &egui::Ui,
        id: egui::Id,
        target: f32,
        init: impl FnOnce() -> Self,
        edit: impl FnOnce(&mut Self),
    ) -> f32 {
        let instant = ui.style().animation_time == 0.0;
        let dt = ui.input(|i| i.stable_dt);
        let (value, moving) = ui.ctx().data_mut(|d| {
            let s = d.get_temp_mut_or_insert_with(id, init);
            edit(s);
            if s.target != target || instant {
                s.set(target, instant, None);
            }
            let moving = s.step(dt);
            (s.value, moving)
        });
        if moving {
            ui.ctx().request_repaint();
        }
        value
    }
}


#[cfg(test)]
mod tests {
    use super::*;

    fn after(stiffness: f32, damping: f32, dt: f32) -> f32 {
        let mut s = Spring::new(1.0, stiffness, damping);
        s.set(0.0, false, None);
        s.step(dt);
        s.value
    }

    // Expected values hand-computed from spring.ts's closed forms, x0 = 1, v0 = 0.
    #[test]
    fn critically_damped() {
        assert!((after(100.0, 20.0, 0.1) - 0.735_759).abs() < 1e-5);
    }

    #[test]
    fn under_damped_press_release() {
        assert!((after(230.0, 23.7, 0.05) - 0.807_721).abs() < 1e-4);
    }

    #[test]
    fn over_damped_switch() {
        assert!((after(1000.0, 80.0, 0.05) - 0.593_804).abs() < 1e-4);
    }

    #[test]
    fn settles_and_snaps() {
        let mut s = Spring::new(0.0, 230.0, 23.7);
        s.set(1.0, false, Some(5.0));
        let mut frames = 0;
        while s.step(1.0 / 60.0) {
            frames += 1;
            assert!(frames < 600, "never settled: {s:?}");
        }
        assert_eq!((s.value, s.velocity), (1.0, 0.0));
    }

    #[test]
    fn instant_jumps() {
        let mut s = Spring::new(0.0, 230.0, 23.7);
        s.set(3.0, true, Some(9.0));
        assert!(!s.moving());
        assert_eq!(s.value, 3.0);
    }
}
