//! Liquid glass surface: one fragment shader bending what egui already drew under it.
//! Port of liquidglass-web's drawn lens (`src/engine/optics.ts`).
//!
//! Each [`paint`] adds a paint callback. When egui_glow reaches it, everything
//! before it in paint order is already in the framebuffer: the callback copies
//! the pixels around the glass into a texture (with mipmaps, for the frost) and
//! draws the glass from that copy. That is upstream's Chromium path, bending
//! the live page, rather than its fallback of bending one backdrop image.
//!
//! Needs the glow renderer with no multisampling (copying from a multisampled
//! framebuffer is a GL error): eframe's defaults.

use std::sync::Arc;

use eframe::egui::{self, Color32, Rect, Vec2};
use eframe::glow::{self, HasContext as _};

/// How the glass bends, as liquidglass-web's `Optic["tune"]`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Tune {
    /// Bevel width, share of half the shorter side (0..1). 1 makes a full dome lens.
    pub depth: f32,
    /// Cap on the bevel width, in points.
    pub max_depth: f32,
    /// Pull at the rim, share of the bevel width.
    pub bend: f32,
    /// Colour split; negative swaps red and blue ends.
    pub dispersion: f32,
    /// Frost, in points.
    pub blur: f32,
    /// Magnification of what's under the glass.
    pub zoom: f32,
    pub saturate: f32,
    /// Brightness multiplier before saturation.
    pub gain: f32,
    /// Rim highlight strength, 0..1.
    pub rim: f32,
}

impl Tune {
    /// Generic `.lg-glass` (`refraction.ts` `GLASS`, `styles.css` `.lg-glass`):
    /// bevel 0.3 of the shorter side, at most 36px, bend 2, dispersion 0.6, 3px frost.
    /// ponytail: upstream bends generic glass with an SVG displacement map in
    /// Chromium; the drawn lens with these numbers is the closest single shader.
    pub const GLASS: Self = Self {
        depth: 0.6,
        max_depth: 36.0,
        bend: 2.0,
        dispersion: 0.6,
        blur: 3.0,
        zoom: 1.0,
        saturate: 1.5,
        gain: 1.0,
        rim: 0.3,
    };
    /// Switch thumb (`src/components/switch.ts`).
    pub const SWITCH: Self = Self {
        depth: 0.35,
        max_depth: f32::INFINITY,
        bend: 0.6,
        dispersion: 0.5,
        blur: 1.0,
        zoom: 0.8,
        saturate: 1.45,
        gain: 1.0,
        rim: 0.9,
    };
    /// Slider thumb (`src/components/slider.ts`).
    pub const SLIDER: Self = Self {
        depth: 0.3,
        max_depth: f32::INFINITY,
        bend: 2.6,
        dispersion: -0.4,
        blur: 0.3,
        zoom: 1.08,
        saturate: 1.5,
        gain: 1.0,
        rim: 0.9,
    };
}

/// Shader inputs in physical pixels, derived as optics.ts `draw()` does.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Uniforms {
    pub size: [f32; 2],
    pub radius: f32,
    pub turn: f32,
    pub depth: f32,
    pub bend: f32,
    pub split: f32,
    pub zoom: f32,
    pub soft: f32,
    pub saturation: f32,
    pub gain: f32,
    pub light: [f32; 3],
    pub tint: [f32; 4],
}

impl Uniforms {
    /// `size`/`corner` in points; `ppp` is pixels per point.
    pub fn new(tune: &Tune, size: Vec2, corner: f32, ppp: f32, tint: Color32) -> Self {
        let short = size.x.min(size.y);
        let radius = corner.clamp(0.0, short / 2.0) * ppp;
        let depth = (tune.depth.clamp(0.0, 1.0) * short / 2.0).min(tune.max_depth) * ppp;
        let half_short = short / 2.0 * ppp;
        let line = 1.5 * ppp;
        Self {
            size: [size.x * ppp, size.y * ppp],
            radius,
            turn: radius.max(depth).min(half_short),
            depth,
            bend: tune.bend * depth,
            split: 0.2 * tune.dispersion,
            zoom: tune.zoom,
            soft: (2.5 * tune.blur * ppp).max(1.0).log2(),
            saturation: tune.saturate,
            gain: tune.gain,
            light: [line, tune.rim, line.max(0.07 * short * ppp)],
            tint: tint.to_srgba_unmultiplied().map(|c| f32::from(c) / 255.0),
        }
    }

    /// How far outside the glass (pixels) the shader may read: zoom below 1
    /// shows a wider area, dispersion throws colours outward, frost spreads.
    fn reach(&self) -> f32 {
        let zoomed = (1.0 / self.zoom.max(0.05) - 1.0).max(0.0) * self.size[0].max(self.size[1]) / 2.0;
        zoomed + self.bend * self.split.abs() + 2.0 * self.soft.exp2() + 2.0
    }
}

const VERTEX: &str = "
out vec2 st;
void main() {
  vec2 corner = vec2(gl_VertexID == 1 ? 3.0 : -1.0, gl_VertexID == 2 ? 3.0 : -1.0);
  st = vec2(corner.x + 1.0, 1.0 - corner.y) * 0.5;
  gl_Position = vec4(corner, 0.0, 1.0);
}";

const FRAGMENT: &str = include_str!("glass.frag");

/// GL objects for the glass, shared by every surface. Handles are `Copy`, so callbacks hold it in an `Arc`.
struct Glass {
    program: glow::Program,
    vao: glow::VertexArray,
    /// Scratch copy of the framebuffer under the glass being drawn.
    under: glow::Texture,
}

impl Glass {
    fn new(gl: &glow::Context) -> Result<Self, String> {
        let version = eframe::egui_glow::ShaderVersion::get(gl);
        if !version.is_new_shader_interface() {
            return Err(format!("needs GL 3+ / GLES 3 shaders, got {version:?}"));
        }
        let header = version.version_declaration();
        // SAFETY: called on the GL thread with eframe's current context.
        unsafe {
            let program = gl.create_program()?;
            let mut shaders = Vec::with_capacity(2);
            for (kind, src) in [
                (glow::VERTEX_SHADER, VERTEX),
                (glow::FRAGMENT_SHADER, FRAGMENT),
            ] {
                let shader = gl.create_shader(kind)?;
                gl.shader_source(shader, &format!("{header}{src}"));
                gl.compile_shader(shader);
                if !gl.get_shader_compile_status(shader) {
                    return Err(gl.get_shader_info_log(shader));
                }
                gl.attach_shader(program, shader);
                shaders.push(shader);
            }
            gl.link_program(program);
            let linked = gl.get_program_link_status(program);
            for shader in shaders {
                gl.detach_shader(program, shader);
                gl.delete_shader(shader);
            }
            if !linked {
                return Err(gl.get_program_info_log(program));
            }

            let under = gl.create_texture()?;
            gl.bind_texture(glow::TEXTURE_2D, Some(under));
            for (name, value) in [
                (glow::TEXTURE_MIN_FILTER, glow::LINEAR_MIPMAP_LINEAR),
                (glow::TEXTURE_MAG_FILTER, glow::LINEAR),
                (glow::TEXTURE_WRAP_S, glow::CLAMP_TO_EDGE),
                (glow::TEXTURE_WRAP_T, glow::CLAMP_TO_EDGE),
            ] {
                gl.tex_parameter_i32(glow::TEXTURE_2D, name, value as i32);
            }
            // Core profiles refuse draws with no VAO bound, even attribute-less ones.
            let vao = gl.create_vertex_array()?;
            Ok(Self {
                program,
                vao,
                under,
            })
        }
    }

    /// Copies the framebuffer around `rect` (pixels, y down) and draws the glass over it.
    fn paint(&self, gl: &glow::Context, screen: [u32; 2], rect: [i32; 4], u: &Uniforms) {
        let [left, top, w, h] = rect;
        let (sw, sh) = (screen[0] as i32, screen[1] as i32);
        let m = u.reach().ceil() as i32;
        let (x0, y0) = ((left - m).max(0), (top - m).max(0));
        let (x1, y1) = ((left + w + m).min(sw), (top + h + m).min(sh));
        if x1 <= x0 || y1 <= y0 || w <= 0 || h <= 0 {
            return;
        }
        // SAFETY: called from egui_glow's paint callback on the GL thread;
        // egui_glow restores its own state after the callback.
        unsafe {
            gl.active_texture(glow::TEXTURE0);
            gl.bind_texture(glow::TEXTURE_2D, Some(self.under));
            // ponytail: reallocates per glass per frame; keep a roomy texture and
            // copy_tex_sub_image_2d if many glasses ever show in profiles.
            gl.copy_tex_image_2d(glow::TEXTURE_2D, 0, glow::RGB, x0, sh - y1, x1 - x0, y1 - y0, 0);
            gl.generate_mipmap(glow::TEXTURE_2D);

            gl.viewport(left, sh - top - h, w, h);
            gl.enable(glow::BLEND);
            gl.blend_func(glow::ONE, glow::ONE_MINUS_SRC_ALPHA);

            let p = self.program;
            gl.use_program(Some(p));
            let at = |name: &str| gl.get_uniform_location(p, name);
            gl.uniform_1_i32(at("under").as_ref(), 0);
            gl.uniform_2_f32(at("size").as_ref(), w as f32, h as f32);
            gl.uniform_2_f32(at("origin").as_ref(), (left - x0) as f32, (top - y0) as f32);
            gl.uniform_2_f32(at("span").as_ref(), (x1 - x0) as f32, (y1 - y0) as f32);
            for (name, v) in [
                ("radius", u.radius),
                ("curve", 2.0),
                ("turn", u.turn),
                ("depth", u.depth),
                ("bend", u.bend),
                ("split", u.split),
                ("zoom", u.zoom),
                ("soft", u.soft),
                ("saturation", u.saturation),
                ("gain", u.gain),
            ] {
                gl.uniform_1_f32(at(name).as_ref(), v);
            }
            gl.uniform_3_f32_slice(at("light").as_ref(), &u.light);
            gl.uniform_4_f32_slice(at("tint").as_ref(), &u.tint);
            gl.bind_vertex_array(Some(self.vao));
            gl.draw_arrays(glow::TRIANGLES, 0, 3);
        }
    }
}

fn key() -> egui::Id {
    egui::Id::unique("liquidglass::Glass")
}

/// Compiles the glass shader for this app. Call once from the eframe app's constructor.
pub fn install(cc: &eframe::CreationContext<'_>) -> Result<(), String> {
    let gl = cc.gl.as_ref().ok_or("liquidglass needs eframe's glow renderer")?;
    let glass = Arc::new(Glass::new(gl)?);
    cc.egui_ctx.data_mut(|d| d.insert_temp(key(), glass));
    Ok(())
}

/// Draws glass over `rect` (points) with corners `corner` points round
/// (`f32::INFINITY` = pill), bending whatever was painted under it before this call.
/// `tint` is laid over the bent picture (its alpha = how much).
///
/// Panics if [`install`] wasn't called.
pub fn paint(painter: &egui::Painter, rect: Rect, corner: f32, tune: Tune, tint: Color32) {
    let glass: Arc<Glass> = painter
        .ctx()
        .data(|d| d.get_temp(key()))
        .expect("call liquidglass::install first");
    let callback = eframe::egui_glow::CallbackFn::new(move |info, painter| {
        let ppp = info.pixels_per_point;
        // Own rounding, unclamped: egui's viewport_in_pixels clamps to the
        // screen, which would squash glass hanging off an edge.
        let r = info.viewport;
        let left = (r.min.x * ppp).round() as i32;
        let top = (r.min.y * ppp).round() as i32;
        let w = (r.max.x * ppp).round() as i32 - left;
        let h = (r.max.y * ppp).round() as i32 - top;
        let u = Uniforms::new(&tune, r.size(), corner, ppp, tint);
        glass.paint(painter.gl(), info.screen_size_px, [left, top, w, h], &u);
    });
    painter.add(egui::PaintCallback {
        rect,
        callback: Arc::new(callback),
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn uniforms_follow_optics_ts_at_2x_density() {
        // A 200x100pt pill at 2x: radius = half the height, bevel 0.35 of 50pt.
        let u = Uniforms::new(&Tune::SWITCH, Vec2::new(200.0, 100.0), f32::INFINITY, 2.0, Color32::TRANSPARENT);
        let got = [u.radius, u.depth, u.turn, u.bend, u.split, u.soft, u.light[0], u.light[2]];
        let want = [100.0, 35.0, 100.0, 21.0, 0.1, 5.0f32.log2(), 3.0, 14.0];
        for (g, w) in got.into_iter().zip(want) {
            assert!((g - w).abs() < 1e-4, "got {got:?}, want {want:?}");
        }
    }

    #[test]
    fn generic_glass_bevel_caps_at_36pt() {
        let u = Uniforms::new(&Tune::GLASS, Vec2::new(400.0, 300.0), 24.0, 1.0, Color32::TRANSPARENT);
        assert_eq!((u.depth, u.radius, u.turn), (36.0, 24.0, 36.0));
    }
}
