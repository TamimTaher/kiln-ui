//! The view down an endless lit tunnel: rings and ribs of light rushing toward
//! you out of a dark middle. It is a GLSL scene on Background Canvas, drawn
//! only while it's on screen; with reduced motion it holds one still frame.

use super::background_canvas::{BackgroundCanvas, Fade};
use leptos::prelude::*;

const COLORS: [&str; 3] = ["#22d3ee", "#6366f1", "#e879f9"];

const SCENE: &str = r#"
uniform vec3 uColors[8];
uniform int uColorsCount;
uniform float uSides;
uniform float uDensity;
uniform float uIntensity;
vec4 scene(vec2 frag) {
  float px = uPixelRatio / min(uResolution.x, uResolution.y);
  vec2 lean = (uPointer.xy / uResolution - 0.5) * uPointer.z;
  vec2 p = fitted(frag) - lean * 0.12;
  float r = max(length(p), 0.001);
  float ribs = clamp(floor(uSides + 0.5), 3.0, 32.0);
  // Depth grows toward the middle; moving forward is the same as the walls sliding past.
  float z = (0.3 / r + uTime * 0.5) * uDensity * 2.0;
  float around = atan(p.y, p.x) / TAU * ribs;
  // Lines a pixel and a half wide, however stretched the wall is here.
  float ring = smoothstep(0.6 * uDensity / (r * r) * 1.5 * px, 0.0, abs(fract(z) - 0.5));
  float rib = smoothstep(ribs / (TAU * r) * 1.5 * px, 0.0, abs(fract(around) - 0.5));
  float panel = step(0.9, hash21(vec2(floor(z + 0.5), floor(around + 0.5)))) * 0.25;
  float fog = smoothstep(0.03, 0.4, r);
  return glow(loopRamp(uColors, uColorsCount, z * 0.06), (max(ring, rib) * 0.9 + panel) * fog * uIntensity * uIntro);
}
"#;

#[component]
pub fn TunnelBackground(
    /// Two to eight CSS colors, changing with depth.
    #[prop(optional)]
    colors: Vec<&'static str>,
    /// How many ribs run along the tunnel, from 3 to 32.
    #[prop(default = 12.0)]
    sides: f64,
    /// How closely the rings follow one another.
    #[prop(default = 1.0)]
    density: f64,
    /// How strongly it shows over the surface.
    #[prop(default = 1.0)]
    intensity: f64,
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
    let colors = if colors.is_empty() { COLORS.to_vec() } else { colors };
    view! {
        <BackgroundCanvas
            class=class
            colors=vec![
            ]
            fade=fade
            grain=grain
            interactive=interactive
            opacity=opacity
            palettes=vec![
                ("uColors", colors.iter().map(|color| color.to_string()).collect()),
            ]
            paused=paused
            quality=quality
            scene=SCENE
            name="tunnel-background"
            speed=speed
            still=5.0
            uniforms=vec![
                ("uSides", vec![sides as f32]),
                ("uDensity", vec![density as f32]),
                ("uIntensity", vec![intensity as f32]),
            ]
        >
            {children.map(|children| children())}
        </BackgroundCanvas>
    }
}

const HOLE_SCENE: &str = r#"
uniform vec3 uStroke;
uniform vec3 uSparks;
uniform float uDiscs;
uniform float uLines;
vec4 scene(vec2 frag) {
  vec2 p = fitted(frag);
  vec2 fit = uResolution / min(uResolution.x, uResolution.y);
  float pixel = uPixelRatio / min(uResolution.x, uResolution.y);
  float clock = fract(uTime * 0.16);
  float rings = 0.0;
  for (int i = 0; i < 80; i++) {
    if (float(i) >= uDiscs) break;
    float z = fract((float(i) + 0.5) / uDiscs + clock);
    vec2 point = p - vec2(0.0, -0.04 - z * 0.27);
    float r = (0.58 * exp(-3.8 * z) + 0.025) * min(fit.x, 1.35);
    float distance = abs(length(point * vec2(1.0, 2.45)) - r);
    rings = max(rings, (1.0 - smoothstep(pixel * 0.35, pixel * 1.85, distance)) * (0.8 - 0.63 * z));
  }
  vec2 core = (p + vec2(0.0, 0.24)) * vec2(1.0, 2.3);
  float rayPhase = atan(core.y, core.x) * uLines / TAU;
  float line = 1.0 - smoothstep(0.0, 0.065, abs(fract(rayPhase) - 0.5));
  float annulus = smoothstep(0.04, 0.075, length(core)) * (1.0 - smoothstep(0.11, 0.3, length(core)));
  vec4 wire = paint(uStroke, max(rings, line * annulus * 0.24) * uIntro);

  vec2 screen = p * vec2(40.0, 49.0);
  float brightness = 0.0;
  for (int layer = 0; layer < 2; layer++) {
    float depth = float(layer);
    vec2 q = screen - vec2(depth * 7.2, uTime * (2.4 + depth * 0.7));
    vec2 tile = floor(q);
    vec2 hash = hash22(tile + depth * 43.1);
    vec2 local = fract(q) - mix(vec2(0.1), vec2(0.9), hash);
    float spot = exp(-dot(local, local * vec2(50.0, 20.0)));
    float shaft = exp(-p.x * p.x / max(0.006, 0.015 + (p.y + 0.3) * 0.13));
    brightness += spot * shaft * smoothstep(-0.28, -0.09, p.y) * (1.0 - smoothstep(0.27, 0.52, p.y)) * step(0.89, hash.x);
  }
  vec2 ribbon = p - vec2(0.0, -0.03 + 0.045 * sin(p.x * 11.0 + uTime * TAU / 5.0));
  float aura = exp(-dot(ribbon, ribbon * vec2(9.0, 52.0))) * 0.24;
  float hue = 0.5 + 0.5 * sin(p.x * 8.0 + uTime * TAU / 5.0);
  vec3 color = mix(vec3(0.34, 0.73, 0.65), vec3(0.57, 0.38, 0.88), hue);
  return over(paint(uSparks, brightness * uIntro), over(wire, paint(color, aura * uIntro)));
}
"#;

/// Rings descend into a well while sparks rise through a moving aurora.
#[component]
pub fn HoleBackground(
    #[prop(optional, into)] stroke_color: Option<String>,
    #[prop(optional, into)] particle_color: Option<String>,
    #[prop(default = 50)]
    lines: usize,
    #[prop(default = 50)]
    discs: usize,
    #[prop(default = Signal::stored(false), into)]
    paused: Signal<bool>,
    #[prop(optional, into)] class: String,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    view! {
        <BackgroundCanvas class=class name="hole-background" scene=HOLE_SCENE
            interactive=false paused=paused still=2.0 quality=0.75
            fallback="radial-gradient(ellipse at 50% 60%,#6764b066,transparent 58%)"
            colors=vec![
                ("uStroke", stroke_color.unwrap_or_else(|| "var(--muted-foreground)".to_string())),
                ("uSparks", particle_color.unwrap_or_else(|| "currentColor".to_string())),
            ]
            uniforms=vec![("uLines", vec![lines.clamp(1, 120) as f32]), ("uDiscs", vec![discs.clamp(1, 80) as f32])]
        >
            {children.map(|children| children())}
        </BackgroundCanvas>
    }
}
