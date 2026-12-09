//! Liquid glass circle drawn with one fragment shader over a backdrop texture.
//! Port of liquidglass-web's drawn lens (`src/engine/optics.ts`).

use eframe::glow::{self, HasContext as _};

/// How the glass bends, as liquidglass-web's `Optic["tune"]`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Tune {
    /// Bevel width, share of the radius (0..1). 1 makes a full dome lens.
    pub depth: f32,
    /// Pull at the rim, share of the bevel width.
    pub bend: f32,
    /// Colour split; negative swaps red and blue ends.
    pub dispersion: f32,
    /// Frost, in points.
    pub blur: f32,
    /// Magnification of what's under the glass.
    pub zoom: f32,
    pub saturate: f32,
    /// Rim highlight strength, 0..1.
    pub rim: f32,
}

impl Tune {
    /// liquidglass-web switch thumb (`src/components/switch.ts`).
    pub const SWITCH: Self = Self {
        depth: 0.35,
        bend: 0.6,
        dispersion: 0.5,
        blur: 1.0,
        zoom: 0.8,
        saturate: 1.45,
        rim: 0.9,
    };
    /// liquidglass-web slider thumb (`src/components/slider.ts`).
    pub const SLIDER: Self = Self {
        depth: 0.3,
        bend: 2.6,
        dispersion: -0.4,
        blur: 0.3,
        zoom: 1.08,
        saturate: 1.5,
        rim: 0.9,
    };
}

/// Shader inputs in physical pixels, derived as optics.ts `draw()` does.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Uniforms {
    pub view: [f32; 2],
    pub centre: [f32; 2],
    pub radius: f32,
    pub depth: f32,
    pub bend: f32,
    pub split: f32,
    pub zoom: f32,
    pub soft: f32,
    pub finest: f32,
    pub saturation: f32,
    pub light: [f32; 3],
    pub tint: [f32; 4],
}

impl Uniforms {
    /// `view`/`centre`/`radius` in points; `ppp` is pixels per point; `texels` the backdrop size.
    pub fn new(
        tune: &Tune,
        view: [f32; 2],
        centre: [f32; 2],
        radius: f32,
        ppp: f32,
        texels: [u32; 2],
        tint: [f32; 4],
    ) -> Self {
        let view = view.map(|v| v * ppp);
        let radius = radius * ppp;
        let depth = tune.depth.clamp(0.0, 1.0) * radius;
        let finest = (texels[0] as f32 / view[0])
            .max(texels[1] as f32 / view[1])
            .max(1e-3)
            .log2();
        Self {
            view,
            centre: centre.map(|c| c * ppp),
            radius,
            depth,
            bend: tune.bend * depth,
            split: 0.2 * tune.dispersion,
            zoom: tune.zoom,
            soft: (2.5 * tune.blur * ppp).max(1.0).log2(),
            finest,
            saturation: tune.saturate,
            light: [1.5 * ppp, tune.rim, (1.5 * ppp).max(0.07 * 2.0 * radius)],
            tint,
        }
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

/// GL objects for the glass. All handles are `Copy`, so paint callbacks share it via `Arc`.
pub struct Glass {
    program: glow::Program,
    vao: glow::VertexArray,
    texture: glow::Texture,
    texels: [u32; 2],
}

impl Glass {
    /// Compiles the shader and uploads `backdrop` (RGBA8, row 0 on top) with mipmaps.
    pub fn new(gl: &glow::Context, backdrop: &[u8], texels: [u32; 2]) -> Result<Self, String> {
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

            let texture = gl.create_texture()?;
            gl.bind_texture(glow::TEXTURE_2D, Some(texture));
            gl.tex_image_2d(
                glow::TEXTURE_2D,
                0,
                glow::RGBA8 as i32,
                texels[0] as i32,
                texels[1] as i32,
                0,
                glow::RGBA,
                glow::UNSIGNED_BYTE,
                glow::PixelUnpackData::Slice(Some(backdrop)),
            );
            gl.generate_mipmap(glow::TEXTURE_2D);
            gl.tex_parameter_i32(
                glow::TEXTURE_2D,
                glow::TEXTURE_MIN_FILTER,
                glow::LINEAR_MIPMAP_LINEAR as i32,
            );
            gl.tex_parameter_i32(
                glow::TEXTURE_2D,
                glow::TEXTURE_MAG_FILTER,
                glow::LINEAR as i32,
            );
            gl.tex_parameter_i32(
                glow::TEXTURE_2D,
                glow::TEXTURE_WRAP_S,
                glow::CLAMP_TO_EDGE as i32,
            );
            gl.tex_parameter_i32(
                glow::TEXTURE_2D,
                glow::TEXTURE_WRAP_T,
                glow::CLAMP_TO_EDGE as i32,
            );

            // Core profiles refuse draws with no VAO bound, even attribute-less ones.
            let vao = gl.create_vertex_array()?;
            Ok(Self {
                program,
                vao,
                texture,
                texels,
            })
        }
    }

    pub fn texels(&self) -> [u32; 2] {
        self.texels
    }

    /// Draws backdrop + glass over the callback's viewport (egui_glow sets `gl.viewport`).
    pub fn paint(&self, gl: &glow::Context, u: &Uniforms) {
        // SAFETY: called from egui_glow's paint callback on the GL thread.
        unsafe {
            let p = self.program;
            gl.use_program(Some(p));
            gl.disable(glow::BLEND);
            gl.active_texture(glow::TEXTURE0);
            gl.bind_texture(glow::TEXTURE_2D, Some(self.texture));
            let at = |name: &str| gl.get_uniform_location(p, name);
            gl.uniform_1_i32(at("under").as_ref(), 0);
            gl.uniform_2_f32(at("view").as_ref(), u.view[0], u.view[1]);
            gl.uniform_2_f32(at("centre").as_ref(), u.centre[0], u.centre[1]);
            for (name, v) in [
                ("radius", u.radius),
                ("depth", u.depth),
                ("bend", u.bend),
                ("split", u.split),
                ("zoom", u.zoom),
                ("soft", u.soft),
                ("finest", u.finest),
                ("saturation", u.saturation),
                ("gain", 1.0),
            ] {
                gl.uniform_1_f32(at(name).as_ref(), v);
            }
            gl.uniform_3_f32_slice(at("light").as_ref(), &u.light);
            gl.uniform_4_f32_slice(at("tint").as_ref(), &u.tint);
            gl.bind_vertex_array(Some(self.vao));
            gl.draw_arrays(glow::TRIANGLES, 0, 3);
        }
    }

    pub fn destroy(&self, gl: &glow::Context) {
        // SAFETY: GL thread, objects unused after this.
        unsafe {
            gl.delete_program(self.program);
            gl.delete_vertex_array(self.vao);
            gl.delete_texture(self.texture);
        }
    }
}

/// Busy procedural backdrop (gradient, checker, grid lines) so bending is visible.
/// ponytail: procedural only; load an image via the `image` crate if real photos are wanted.
pub fn backdrop(w: u32, h: u32) -> Vec<u8> {
    let mut px = Vec::with_capacity((w * h * 4) as usize);
    for y in 0..h {
        for x in 0..w {
            let (u, v) = (x as f32 / w as f32, y as f32 / h as f32);
            let checker = if (x / 80 + y / 80) % 2 == 0 {
                1.0
            } else {
                0.82
            };
            let line = if x % 40 < 3 || y % 40 < 3 { 0.35 } else { 1.0 };
            let stripe = if (x + y) % 160 < 20 { 0.6 } else { 1.0 };
            let k = checker * line * stripe * 255.0;
            px.extend_from_slice(&[
                (u * k) as u8,
                ((1.0 - v) * 0.8 * k) as u8,
                ((0.4 + 0.6 * v) * k) as u8,
                255,
            ]);
        }
    }
    px
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn uniforms_follow_optics_ts_at_2x_density() {
        let u = Uniforms::new(
            &Tune::SWITCH,
            [400.0, 300.0],
            [200.0, 150.0],
            100.0,
            2.0,
            [800, 600],
            [0.0; 4],
        );
        let got = [
            u.radius, u.depth, u.bend, u.split, u.soft, u.finest, u.light[0], u.light[2],
        ];
        let want = [200.0, 70.0, 42.0, 0.1, 5.0f32.log2(), 0.0, 3.0, 28.0];
        for (g, w) in got.into_iter().zip(want) {
            assert!((g - w).abs() < 1e-4, "got {got:?}, want {want:?}");
        }
    }
}
