// Port of liquidglass-web `src/engine/optics.ts` FRAGMENT. Lengths are
// physical pixels, y down, origin at the glass's top left.
//
// `under` is a copy of the framebuffer around the glass (row 0 = bottom, as
// glCopyTexImage2D leaves it), `span` pixels wide with the glass's corner
// `origin` into it. Upstream's layer boxes (a track and its fill under a
// thumb) are gone: the copy already holds whatever egui drew there.
precision highp float;
uniform sampler2D under;
uniform vec2 size;
uniform float radius;
uniform float curve;
uniform float turn;
uniform float depth;
uniform float bend;
uniform float split;
uniform float zoom;
uniform float soft;
uniform vec2 origin;
uniform vec2 span;
uniform float saturation;
uniform float gain;
uniform vec3 light;
uniform vec4 tint;
in vec2 st;
out vec4 colour;

// A coarse level read once shows its texels as blocks. Nine readings a texel
// apart, weighted as a Gaussian, one level finer, are as soft and smooth.
vec3 media(vec2 point, float level) {
  vec2 uv = (origin + point) / span;
  uv.y = 1.0 - uv.y;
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

// The way a corner's curve x^e + y^e = 1 faces where it passes through a point.
vec2 facing(vec2 at, float e) {
  return normalize(pow(at / max(at.x, at.y), vec2(e - 1.0)));
}

// The point of that curve in line with a point, from the corner's centre.
vec2 onto(vec2 at, float e) {
  float most = max(at.x, at.y);
  return at / (most * pow(pow(at.x / most, e) + pow(at.y / most, e), 1.0 / e));
}

// How far outside a rounded box's edge a point is, given how far past the
// centre of its nearest corner it is, the corner being r across.
float outside(vec2 corner, float r, float e) {
  if (e == 2.0 || r <= 0.0 || corner.x <= 0.0 || corner.y <= 0.0)
    return length(max(corner, 0.0)) + min(max(corner.x, corner.y), 0.0) - r;
  vec2 at = corner / r;
  vec2 near = onto(at, e);
  for (int i = 0; i < 6; i++) {
    vec2 along = facing(near, e).yx * vec2(-1.0, 1.0);
    near = onto(max(near + along * dot(at - near, along), 1e-6), e);
  }
  return sign(dot(at - near, facing(near, e))) * distance(at, near) * r;
}

void main() {
  vec2 point = st * size;
  vec2 from = point - size * 0.5;
  float edge = outside(abs(from) - size * 0.5 + radius, radius, curve);
  if (edge > 1.0) {
    colour = vec4(0.0);
    return;
  }

  // The way in from the rim, turned smoothly round each corner.
  vec2 round_ = abs(from) - size * 0.5 + turn;
  vec2 out_ = round_.x > 0.0 && round_.y > 0.0
    ? sign(from) * (curve == 2.0 ? normalize(round_) : facing(round_, curve))
    : round_.x > round_.y ? vec2(sign(from.x), 0.0) : vec2(0.0, sign(from.y));

  // A point `depth` in from the rim by a share x of the bevel shows what's
  // `bend * (1 - sqrt((2 - x) * x))` further in: the system's bend.
  float x = clamp(-edge / max(depth, 0.001), 0.0, 1.0);
  float pull = bend * (1.0 - sqrt((2.0 - x) * x));
  vec2 base = size * 0.5 + from / zoom - out_ * pull;
  vec2 spread = out_ * pull * split;
  float level = max(0.0, soft);

  vec3 shown;
  if (dot(spread, spread) < 0.04) {
    shown = media(base, level);
  } else {
    // Seven readings along the bend: red weighted far, blue near, green between.
    float wide = max(level, log2(max(length(spread) / 3.0, 1.0)));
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

  // The framebuffer copy is opaque, so the premultiplied maths of the
  // original reduces to plain rgb until the rim's coverage below.
  shown = min(shown * gain, 1.0);
  float grey = dot(shown, vec3(0.2126, 0.7152, 0.0722));
  shown = clamp(mix(vec3(grey), shown, saturation), 0.0, 1.0);
  shown = shown * (1.0 - tint.a) + tint.rgb * tint.a;

  // Rim light: fine line + soft glow, key from upper left, fill from lower right.
  if (light.y > 0.0) {
    float line = clamp(1.0 + edge / light.x, 0.0, 1.0);
    float glow = clamp(1.0 + edge / light.z, 0.0, 1.0);
    float key = clamp(dot(out_, vec2(-0.7071, -0.7071)), 0.0, 1.0);
    float fill = clamp(dot(out_, vec2(0.7071, 0.7071)), 0.0, 1.0);
    float lit = light.y * (0.3 + 0.7 * max(key, 0.6 * fill)) * max(line * line, 0.45 * glow * glow);
    shown = mix(shown, vec3(1.0), lit);
  }
  float cover = clamp(0.5 - edge, 0.0, 1.0);
  colour = vec4(shown * cover, cover);
}
