//! Small dots drifting in four layers of depth: far ones small, faint and soft,
//! near ones larger and sharp, and a few wide soft discs in front of the focus.
//! A share of them takes an accent color and its neighbors in hue. They are
//! light with a bloom on a dark surface and pigment on a light one, and the
//! pointer parts them like a lens.

use super::background_canvas::{BackgroundCanvas, Fade};
use leptos::prelude::*;


const SCENE: &str = r#"
uniform vec3 uColor;
uniform vec3 uAccentColor;
uniform float uAccent;
uniform float uCount;
uniform float uDepth;
uniform float uDirection;
uniform float uDrift;
uniform float uIntensity;
uniform float uRepel;
uniform float uSize;
uniform float uSoftness;
uniform float uTwinkle;
uniform float uVariety;
uniform float uWander;
// A dot color in OKLab, kept off the surface: too close to it, its lightness flips, and a
// pale color on a light surface (or a deep one on a dark surface) meets it part-way.
vec3 legible(vec3 c, float ground) {
  vec3 lab = toOklab(c);
  lab.x = mix(lab.x, ground > 0.5 ? 0.2 : 0.97, smoothstep(0.22, 0.1, abs(lab.x - ground)));
  lab.x = ground > 0.5 ? min(lab.x, ground - 0.3) : max(lab.x, ground + 0.3);
  return lab;
}
// One layer of dots, premultiplied; halo gathers the light around them. p is in cells, cell
// is a cell in CSS pixels, z runs 0 (far) to 1 (near, in focus) and past it for the layer in
// front of the focus; keep is how much the pointer's lens shrinks distances here. tints are
// the accent and its two neighbors in hue; shade is how far a plain dot leans to them.
vec4 dots(vec2 p, float cell, float z, float keep, float seed, vec3 ink, mat3 tints, float shade, inout vec3 halo) {
  float spread = clamp(uDepth, 0.0, 1.0);
  float focus = min(z, 1.0), past = max(z - 1.0, 0.0);
  // Far dots are small, faint and soft; near ones large, strong and sharp; the few in front
  // of the focus are wide, soft discs.
  float near = mix(1.0, 0.55 + 2.05 * z * z, spread);
  float tone = mix(0.75, mix(0.5, 1.0, focus) * (1.0 - mix(1.95, 2.15, uDark) * past), spread) * uIntensity * uIntro;
  float blur = mix(uSoftness, mix(2.2 * uSoftness, uSoftness * uSoftness, focus) + 2.2 * past, spread);
  float bloom = mix(0.7, mix(0.3, 1.0, focus), spread) * tone;
  // A dot strays this far from where its cell put it, and shows within 0.22 of a cell around
  // itself: under half a cell in all, so the four cells nearest a pixel hold every dot on it.
  float stray = min(uWander * 20.0 * near / cell, 0.19);
  float limit = 0.22 + 1.415 * stray;
  vec4 sum = vec4(0);
  vec2 base = floor(p - 0.5);
  for (int j = 0; j < 2; j++) {
    for (int i = 0; i < 2; i++) {
      vec2 id = base + vec2(i, j);
      vec3 h = hash32(id + seed);
      // Too far for it to reach this pixel: skipped before the costly part.
      vec2 gap = p - id - h.xy;
      if (dot(gap, gap) > limit * limit) continue;
      vec3 k = hash32(id * 1.37 + seed + 9.1);
      if (k.z > 0.8) continue;
      // Its own slow, curved path.
      float f = 0.1 + 0.2 * k.x;
      vec2 at = id + h.xy + vec2(sin(uTime * f + h.x * TAU), cos(uTime * f * 0.87 + h.y * TAU)) * stray;
      float span = length(p - at);
      float d = span * cell * uPixelRatio / keep;
      // Most are small, a few twice as wide.
      float r = 0.5 * uSize * near * (0.6 + 0.8 * h.z * h.z) * uPixelRatio * mix(0.5, 1.0, uIntro);
      float edge = max(r * blur, 0.75);
      float beat = 1.0 - uTwinkle * 0.7 * (0.5 + 0.5 * sin(uTime * (0.3 + 0.9 * k.y) + k.x * TAU));
      float cut = smoothstep(0.22, 0.16, span);
      float amount = smoothstep(r + edge, r - edge, d) * beat * cut;
      // Its color: the accent or one of its neighbors for an accent dot, the plain color
      // (leaning to them on a light surface) for the rest.
      float hue = fract(k.z * 61.3) * 2.0;
      vec3 own = hue < 1.0 ? mix(tints[0], tints[1], hue) : mix(tints[1], tints[2], hue - 1.0);
      own = mix(mix(ink, own, shade), own, step(fract(k.z * 23.7), uAccent));
      // On a dark surface a dot burns a little whiter at its core.
      sum += vec4(mix(own, vec3(1), 0.4 * uDark) * amount, amount);
      // The bloom around it.
      float reach = r * mix(1.8, 2.4, uDark) + edge + 2.5 * uPixelRatio;
      halo += own * exp(-d * d / (reach * reach)) * beat * cut * bloom;
    }
  }
  // Pigment on a light surface is a little thinner than light on a dark one.
  return sum * min(tone * mix(0.9, 1.0, uDark), 1.0 / max(sum.a, 1.0));
}
vec4 scene(vec2 frag) {
  vec2 p = centered(frag);
  vec2 way = vec2(cos(uDirection), sin(uDirection));
  // The pointer parts the dots like a lens: each moves away from it, more the further out it
  // is, up to a reach of 180 pixels.
  vec2 pointer = (uPointer.xy - 0.5 * uResolution) / uPixelRatio;
  vec2 away = p - pointer;
  float lens = 0.25 * clamp(uRepel, 0.0, 2.0) * uPointer.z * (1.0 - smoothstep(0.0, 180.0, length(away)));
  float ground = toOklab(uSurface).x;
  vec3 plain = legible(uColor, ground);
  vec3 tint = legible(uAccentColor, ground);
  // The accent and its neighbors in hue, a turn of its chroma either way.
  mat2 swing = rotate(uVariety * 0.9);
  mat3 tints = mat3(fromOklab(vec3(tint.x, swing * tint.yz)), fromOklab(tint), fromOklab(vec3(tint.x, tint.yz * swing)));
  // On a light surface a grey dot is a speck of dirt: a neutral color leans to the accent.
  float shade = 0.75 * (1.0 - uDark) * (1.0 - smoothstep(0.02, 0.08, length(plain.yz)));
  // The discs in front are always in the accent's hues, and only when it has one: a grey disc
  // out of focus is a smudge.
  float veil = smoothstep(0.02, 0.08, length(tint.yz));
  vec3 ink = fromOklab(plain);
  vec4 result = vec4(0);
  vec3 halo = vec3(0);
  for (int l = 0; l < 4; l++) {
    float fl = float(l);
    // Far, middle and near, and one layer in front of the focus: 50, 35, 10 and 5% of the
    // count.
    float z = l == 0 ? 0.0 : l == 1 ? 0.45 : l == 2 ? 1.0 : 1.4;
    float share = l == 0 ? 0.5 : l == 1 ? 0.35 : l == 2 ? 0.1 : 0.05;
    float cell = sqrt(737280.0 / (max(uCount, 1.0) * share));
    float pace = 7.0 * uDrift * mix(1.0, min(0.55 + 2.05 * z * z, 2.6), clamp(uDepth, 0.0, 1.0)) / cell;
    mat2 spin = rotate(fl * 0.9 + 0.3);
    // Near layers part further than far ones.
    float keep = 1.0 - lens * mix(0.5, 1.0, min(z, 1.0));
    float show = l == 3 ? veil : 1.0;
    vec3 bloom = vec3(0);
    vec4 layer = dots(spin * (pointer + away * keep) / cell + fl * 17.3 - spin * way * uTime * pace, cell, z, keep, fl * 41.0, ink, tints, l == 3 ? 1.0 : shade, bloom);
    result = over(layer * show, result);
    halo += bloom * show;
  }
  float strength = max(halo.r, max(halo.g, halo.b));
  vec4 lit = glow(strength > 0.0 ? halo / strength : halo, strength * mix(0.24, 0.5, uDark));
  return over(result, lit);
}
"#;

#[component]
pub fn ParticlesBackground(
    /// The share of dots that take the accent color, from 0 to 1.
    #[prop(default = 0.35)]
    accent: f64,
    /// The accent, any CSS color.
    #[prop(optional, into)]
    accent_color: Option<String>,
    /// The plain dots' color, any CSS color.
    #[prop(optional, into)]
    color: Option<String>,
    /// About how many dots a box of 1280 by 576 pixels holds.
    #[prop(default = 360.0)]
    count: f64,
    /// How different near and far dots are, from 0 (all alike) to 1.
    #[prop(default = 0.8)]
    depth: f64,
    /// The way the dots drift, in degrees: 0 is to the right, 90 upward.
    #[prop(default = 40.0)]
    direction: f64,
    /// How fast the dots drift.
    #[prop(default = 1.0)]
    drift: f64,
    /// How strongly the dots show.
    #[prop(default = 1.0)]
    intensity: f64,
    /// How far the pointer parts the dots, from 0 to 2.
    #[prop(default = 1.0)]
    repel: f64,
    /// A dot's width in pixels, in focus.
    #[prop(default = 4.0)]
    size: f64,
    /// How soft a dot's edge is, from 0 to 1.
    #[prop(default = 0.45)]
    softness: f64,
    /// How much each dot swells and dims, from 0 to 1.
    #[prop(default = 0.4)]
    twinkle: f64,
    /// How far the accent's neighbors stray in hue.
    #[prop(default = 0.5)]
    variety: f64,
    /// How far each dot strays on its own curved path.
    #[prop(default = 1.0)]
    wander: f64,
    #[prop(optional)] fade: Fade,
    /// Film grain over the scene, from 0 to 1.
    #[prop(optional)]
    grain: f64,
    /// Whether the scene answers the pointer.
    #[prop(default = true)]
    interactive: bool,
    /// How strongly the scene shows over the surface, from 0 to 1.
    #[prop(default = 1.0)]
    opacity: f64,
    /// Holds the current frame.
    #[prop(default = Signal::stored(false), into)]
    paused: Signal<bool>,
    /// Render scale, from 0.25 to 1, of the screen's pixels.
    #[prop(default = 1.0)]
    quality: f64,
    /// Animation speed: 1 is normal, 0 holds the frame.
    #[prop(default = 1.0)]
    speed: f64,
    #[prop(optional, into)] class: String,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    view! {
        <BackgroundCanvas
            class=class
            colors=vec![
                ("uAccentColor", accent_color.unwrap_or_else(|| "#4f7dff".to_string())),
                ("uColor", color.unwrap_or_else(|| "var(--foreground)".to_string())),
            ]
            fade=fade
            grain=grain
            interactive=interactive
            opacity=opacity
            palettes=vec![
            ]
            paused=paused
            quality=quality
            scene=SCENE
            name="particles-background"
            speed=speed
            still=6.0
            uniforms=vec![
                ("uAccent", vec![accent as f32]),
                ("uCount", vec![count as f32]),
                ("uDepth", vec![depth as f32]),
                ("uDirection", vec![direction.to_radians() as f32]),
                ("uDrift", vec![drift as f32]),
                ("uIntensity", vec![intensity as f32]),
                ("uRepel", vec![repel as f32]),
                ("uSize", vec![size as f32]),
                ("uSoftness", vec![softness as f32]),
                ("uTwinkle", vec![twinkle as f32]),
                ("uVariety", vec![variety as f32]),
                ("uWander", vec![wander as f32]),
            ]
        >
            {children.map(|children| children())}
        </BackgroundCanvas>
    }
}
