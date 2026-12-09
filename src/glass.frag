// Port of liquidglass-web `src/engine/optics.ts` FRAGMENT, specialised to a
// circle over one opaque backdrop texture. Lengths are viewport pixels, y down.
//
// Circle case of the original rounded-box maths: radius = half the box and
// curve = 2, so `outside()` is `length(from) - radius` and the way in from
// the rim (`out_`) is `normalize(from)`. ponytail: no layers/rounded boxes;
// bring back `outside()`/`facing()` from optics.ts for non-circle shapes.
precision highp float;
uniform sampler2D under;
uniform vec2 view;
uniform vec2 centre;
uniform float radius;
uniform float depth;
uniform float bend;
uniform float split;
uniform float zoom;
uniform float soft;
uniform float finest;
uniform float saturation;
uniform float gain;
uniform vec3 light;
uniform vec4 tint;
in vec2 st;
out vec4 colour;

// A coarse level read once shows its texels as blocks. Nine readings a texel
// apart, weighted as a Gaussian, one level finer, are as soft and smooth.
vec3 media(vec2 point, float level) {
  vec2 uv = point / view;
  if (level < 0.5) return textureLod(under, uv, level).rgb;
  float finer = max(level - 1.0, 0.0);
  vec2 step_ = exp2(finer) / vec2(textureSize(under, 0));
  vec3 sum = textureLod(under, uv, finer).rgb * 4.0;
  sum += (textureLod(under, uv + vec2(step_.x, 0.0), finer).rgb + textureLod(under, uv - vec2(step_.x, 0.0), finer).rgb +
          textureLod(under, uv + vec2(0.0, step_.y), finer).rgb + textureLod(under, uv - vec2(0.0, step_.y), finer).rgb) * 2.0;
  sum += textureLod(under, uv + step_, finer).rgb + textureLod(under, uv - step_, finer).rgb +
         textureLod(under, uv + vec2(step_.x, -step_.y), finer).rgb + textureLod(under, uv + vec2(-step_.x, step_.y), finer).rgb;
  return sum / 16.0;
}

void main() {
  vec2 point = st * view;
  vec3 back = textureLod(under, st, max(finest, 0.0)).rgb;
  vec2 from = point - centre;
  float r = length(from);
  float edge = r - radius;
  if (edge > 1.0) {
    colour = vec4(back, 1.0);
    return;
  }
  vec2 out_ = r > 0.0 ? from / r : vec2(0.0);

  // A point `depth` in from the rim by a share x of the bevel shows what's
  // `bend * (1 - sqrt((2 - x) * x))` further in: the system's bend.
  float x = clamp(-edge / max(depth, 0.001), 0.0, 1.0);
  float pull = bend * (1.0 - sqrt((2.0 - x) * x));
  vec2 base = centre + from / zoom - out_ * pull;
  vec2 spread = out_ * pull * split;
  float level = max(0.0, finest + soft);

  vec3 shown;
  if (dot(spread, spread) < 0.04) {
    shown = media(base, level);
  } else {
    // Seven readings along the bend: red weighted far, blue near, green between.
    float wide = max(level, finest + log2(max(length(spread) / 3.0, 1.0)));
    vec3 a = media(base + spread, wide);
    vec3 b = media(base + spread * 0.6667, wide);
    vec3 c = media(base + spread * 0.3333, wide);
    vec3 d = media(base, wide);
    vec3 e = media(base - spread * 0.3333, wide);
    vec3 f = media(base - spread * 0.6667, wide);
    vec3 g = media(base - spread, wide);
    shown = vec3(
      (a.r + b.r * 0.6667 + c.r * 0.3333) * 0.5,
      (b.g * 0.3333 + c.g * 0.6667 + d.g + e.g * 0.6667 + f.g * 0.3333) / 3.0,
      (e.b * 0.3333 + f.b * 0.6667 + g.b) * 0.5
    );
  }

  // Backdrop is opaque, so alpha stays 1 and the premultiplied maths of the
  // original reduces to plain rgb.
  shown = min(shown * gain, 1.0);
  float grey = dot(shown, vec3(0.2126, 0.7152, 0.0722));
  shown = clamp(mix(vec3(grey), shown, saturation), 0.0, 1.0);
  shown = mix(shown, tint.rgb, tint.a);

  // Rim light: fine line + soft glow, key from upper left, fill from lower right.
  if (light.y > 0.0) {
    float line = clamp(1.0 + edge / light.x, 0.0, 1.0);
    float glow = clamp(1.0 + edge / light.z, 0.0, 1.0);
    float key = clamp(dot(out_, vec2(-0.7071, -0.7071)), 0.0, 1.0);
    float fill = clamp(dot(out_, vec2(0.7071, 0.7071)), 0.0, 1.0);
    float lit = light.y * (0.3 + 0.7 * max(key, 0.6 * fill)) * max(line * line, 0.45 * glow * glow);
    shown = mix(shown, vec3(1.0), lit);
  }
  colour = vec4(mix(back, shown, clamp(0.5 - edge, 0.0, 1.0)), 1.0);
}
