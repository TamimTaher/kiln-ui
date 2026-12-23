//! A screen full of characters, heavier ones where a slow field of noise is
//! bright and lighter ones where it is dim, so shapes drift through the text.
//! It is a GLSL scene on Background Canvas, drawn only while it's on screen;
//! with reduced motion it holds one still frame.

use super::background_canvas::{Atlas, BackgroundCanvas, Fade};
use leptos::prelude::*;

/// From lightest to heaviest.
const GLYPHS: &str = " .:-=+*#%@";

const SCENE: &str = r#"
uniform vec3 uColor;
uniform float uSize;
uniform float uScale;
uniform float uIntensity;
vec4 scene(vec2 frag) {
  // A character cell is six tenths as wide as it is tall.
  vec2 size = max(uSize, 6.0) * vec2(0.6, 1.0);
  vec2 c = frag / uPixelRatio;
  vec2 cell = floor(c / size);
  vec2 q = fract(c / size);
  vec2 middle = (cell + 0.5) * size;
  vec2 m = (middle - 0.5 * uResolution / uPixelRatio) / 400.0;
  float value = 0.5 + 0.6 * fbm(m * uScale + vec2(uTime * 0.05, uTime * 0.03), 3);
  vec2 away = (middle - uPointer.xy / uPixelRatio) / 120.0;
  value = clamp(value + uPointer.z * exp(-dot(away, away)) * 0.5, 0.0, 1.0) * uIntro;
  // The brighter the field, the heavier the character.
  float index = min(floor(value * uAtlasCount), uAtlasCount - 1.0);
  float glyph = texture(uAtlas, vec2((index + 0.5 + (q.x - 0.5) * 0.6) / uAtlasCount, q.y)).a;
  return paint(uColor, glyph * (0.35 + 0.65 * value) * uIntensity);
}
"#;

#[component]
pub fn AsciiBackground(
    /// The characters' color, any CSS color.
    #[prop(optional, into)]
    color: Option<String>,
    /// The height of a character cell, in pixels.
    #[prop(default = 14.0)]
    size: f64,
    /// The size of the shapes that drift through the text: higher is finer.
    #[prop(default = 1.0)]
    scale: f64,
    /// How strongly it shows over the surface.
    #[prop(default = 1.0)]
    intensity: f64,
    /// The characters to draw with, from lightest to heaviest, up to 64.
    #[prop(default = GLYPHS)]
    glyphs: &'static str,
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
                ("uColor", color.unwrap_or_else(|| "var(--primary)".to_string())),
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
            name="ascii-background"
            speed=speed
            still=5.0
            uniforms=vec![
                ("uSize", vec![size as f32]),
                ("uScale", vec![scale as f32]),
                ("uIntensity", vec![intensity as f32]),
            ]
            atlas=Atlas { chars: if glyphs.is_empty() { GLYPHS } else { glyphs }, font: "ui-monospace, monospace", weight: 500 }
        >
            {children.map(|children| children())}
        </BackgroundCanvas>
    }
}

const GLYPH_SCENE: &str = r#"
uniform vec3 uGlow;
uniform vec3 uWave;
uniform float uSize;
vec4 scene(vec2 frag) {
  vec2 size = uSize * vec2(0.6, 1.0);
  vec2 p = frag / uPixelRatio;
  vec2 cell = floor(p / size);
  vec2 q = fract(p / size);
  vec2 middle = (cell + 0.5) * size;
  float cursorSpeed = clamp(length(uPointerMove) / 350.0, 0.0, 1.0);
  vec2 turn = (middle + uTime * vec2(18.0, 20.0)) / 210.0;
  float haze = smoothstep(0.03, 0.38, fbm(turn, 3));
  float near = uPointer.z * exp(-length(middle - uPointer.xy / uPixelRatio) / 37.0);
  float lit = clamp(haze * (0.65 + 0.32 * cursorSpeed) + near * min(1.4, 0.8 + cursorSpeed), 0.0, 1.0);
  float wave = 0.0;
  for (int i = 0; i < 4; i++) {
    vec4 at = uPulses[i];
    vec2 d = middle - at.xy / uPixelRatio;
    float angle = atan(d.y, d.x);
    float waver = 1.0 + sin(angle * 3.0 + at.z * 2.0) * 0.12 + sin(angle - 0.6) * 0.09;
    for (int ring = 0; ring < 2; ring++) {
      float age = at.z - float(ring) * 0.3;
      if (age <= 0.0 || age >= 3.7 || at.w < 0.5) continue;
      float radius = (270.0 * log(1.0 + 2.4 * age)) * waver;
      float edge = radius - length(d);
      float strength = smoothstep(-4.0, 1.0, edge) * exp(-max(edge, 0.0) / 39.0);
      wave = max(wave, strength * (1.0 - age / 3.7) * (ring == 0 ? 1.0 : 0.64));
    }
  }
  float flip = floor(uTime * 1.6 + 12.0 * hash21(cell)) * 0.05;
  float old = hash21(cell);
  float h = old > 0.88 ? hash21(cell + flip) : old;
  float index = floor(h * uAtlasCount);
  float glyph = texture(uAtlas, vec2((index + 0.5 + (q.x - 0.5) * 0.72) / uAtlasCount, q.y)).a;
  float light = max(lit, wave);
  return paint(mix(uGlow, uWave, wave / max(lit + wave, 1e-4)), glyph * light * uIntro);
}
"#;

/// A field of letters and digits revealed by drifting light and pointer waves.
#[component]
pub fn GlyphBackground(
    #[prop(optional, into)] glow_color: Option<String>,
    #[prop(optional, into)] wave_color: Option<String>,
    #[prop(default = 10.0)] font_size: f64,
    #[prop(default = true)] interactive: bool,
    #[prop(optional, into)] class: String,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    view! {
        <BackgroundCanvas class=class name="glyph-background" scene=GLYPH_SCENE interactive=interactive touch_press=true
            still=4.0
            fallback="radial-gradient(ellipse at 30% 40%,var(--muted),transparent 65%)"
            atlas=Atlas { chars: "0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZ", font: "ui-monospace, monospace", weight: 600 }
            colors=vec![
                ("uGlow", glow_color.unwrap_or_else(|| "currentColor".to_string())),
                ("uWave", wave_color.unwrap_or_else(|| "currentColor".to_string())),
            ]
            uniforms=vec![("uSize", vec![font_size.clamp(8.0, 28.0) as f32])]
        >
            {children.map(|children| children())}
        </BackgroundCanvas>
    }
}
