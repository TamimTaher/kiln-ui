//! One soft field of color that never quite sits still. Color points rest
//! across the box and drift on slow orbits; every pixel takes the colors around
//! it by inverse-distance weights, mixed in OKLab, and a slow flow bends the
//! result. The colors are held to a tone copy can sit on, and points near the
//! pointer lean toward it.

use super::background_canvas::{BackgroundCanvas, Fade};
use leptos::prelude::*;

const COLORS: [&str; 4] = ["#2f6bff", "#7c4dff", "#ff4f9a", "#ff7448"];

const SCENE: &str = r#"
uniform vec3 uColors[8];
uniform int uColorsCount;
uniform float uAngle;
uniform float uContrast;
uniform float uDetail;
uniform float uDrift;
uniform float uIntensity;
uniform float uPoints;
uniform float uScale;
uniform float uSeed;
uniform float uSoftness;
uniform float uSpread;
uniform float uWarp;
// One color in OKLab, held to a tone copy reads on: lifted on a light surface,
// lowered on a dark one, where a warm color turns to ember red, never brown.
// Past intensity 1 the hold lets go.
vec3 tone(vec3 lab) {
  float push = clamp(uIntensity - 1.0, 0.0, 1.0);
  float lo = mix(0.64, 0.0, push), hi = mix(0.545, 1.0, push);
  float lifted = 0.5 * (lab.x + lo + sqrt((lab.x - lo) * (lab.x - lo) + 0.004));
  float deep = lab.x * mix(0.86, 1.0, push);
  float lowered = 0.5 * (deep + hi - sqrt((deep - hi) * (deep - hi) + 0.004));
  float hue = atan(lab.z, lab.y + 1e-6);
  float warm = smoothstep(0.4, 0.85, hue) * (1.0 - smoothstep(1.8, 2.3, hue));
  float drop = max(lab.x - lowered, 0.0) * warm * uDark;
  float chroma = max(length(lab.yz), 1e-4);
  lab.yz = rotate(min(drop * 2.8, max(hue - 0.35, 0.0))) * lab.yz * clamp(0.2 / chroma, 1.0, 1.0 + drop * 2.4);
  lab.x = mix(lifted, lowered, uDark);
  return lab;
}
vec4 scene(vec2 frag) {
  // The box with its shorter side spanning 1, so nothing stretches.
  vec2 box = uResolution / min(uResolution.x, uResolution.y);
  vec2 p = fitted(frag);
  float t = uTime * 0.05;
  // Seed 0 is the layout the defaults were composed on.
  float seed = uSeed + 20.0;
  // The bend: a slow flow carries the field and a finer curl rides on it. A
  // stronger warp is also a broader one, so the field bends and never folds.
  float reach = 1.0 / max(sqrt(uScale), uScale);
  vec2 q = p * uScale * 0.5 / max(uWarp, 1.0) + seed * 4.7;
  vec2 flow = vec2(snoise(q + vec2(t, 3.1)), snoise(q + vec2(7.3, -t * 0.9)));
  vec2 bent = p + flow * 0.3 * uWarp * reach;
  vec2 r = bent * uScale * 0.9 + seed * 2.9;
  vec2 curl = vec2(snoise(r + vec2(-t * 1.2, 11.0)), snoise(r + vec2(5.0, t * 1.1)));
  vec2 w = bent + curl * 0.05 * uDetail * min(uWarp, 1.0) * reach;
  // Where the light falls from, and the grain of the mesh across it.
  vec2 toward = vec2(sin(uAngle), cos(uAngle));
  vec2 across = vec2(toward.y, -toward.x);
  // Inverse-distance weights: each point owns the color around it.
  float power = mix(2.6, 1.1, uSoftness);
  float core = mix(0.004, 0.06, uSoftness);
  // The points open out from the middle as it first shows.
  float open = mix(0.55, 1.0, uIntro);
  vec2 pointer = (uPointer.xy / uResolution - 0.5) * box;
  vec3 sum = vec3(0);
  float total = 0.0, chroma = 0.0;
  for (int i = 0; i < 8; i++) {
    float fi = float(i);
    if (fi >= uPoints) break;
    vec2 h = hash22(vec2(fi * 7.13 + 1.7, seed * 3.91 + 0.37));
    // Rest places fill the box like seeds in a sunflower, so any count covers it.
    float turn = fi * 2.39996 + seed * 1.618 + h.x * 0.8;
    float ring = sqrt((fi + 0.5) / uPoints) * 0.8 * uSpread * open;
    vec2 at = vec2(cos(turn), sin(turn)) * ring;
    at += vec2(sin(t * (1.6 + h.x * 1.3) + h.y * TAU), cos(t * (1.3 + h.y * 1.5) + h.x * TAU)) * 0.11 * uDrift;
    at *= box;
    // The points near the pointer are drawn to it.
    vec2 pull = pointer - at;
    at += pull * uPointer.z * 0.55 * exp(-dot(pull, pull) * 5.0);
    // Each area runs a little longer across the light than along it.
    vec2 d = w - at;
    d = vec2(dot(d, across) * 0.62, dot(d, toward));
    // Some points hold more ground than others, so the areas meet on curves.
    float weight = (0.7 + 0.7 * h.y) * pow(dot(d, d) + core, -power);
    // No two points are quite the same shade, so the field never goes flat.
    vec3 lab = toOklab(uColors[i % max(uColorsCount, 1)]);
    lab.x += (h.y - 0.5) * 0.1 * uContrast;
    lab = tone(lab);
    sum += lab * weight;
    total += weight;
    chroma += length(lab.yz) * weight;
  }
  vec3 lab = sum / total;
  // Where hues cross, bring back most of the chroma the average lost: no grey middles.
  float kept = length(lab.yz);
  lab.yz *= min(mix(kept, chroma / total, 0.7) / max(kept, 1e-4), 1.8);
  // The light: the lit folds thin to a light surface, the shaded ones deepen on a dark one.
  float sheen = snoise(w * 0.5 * uScale + vec2(t * 0.8, 20.0 - t * 0.6));
  float lit = smoothstep(0.0, 1.0, 0.5 + dot(w / box, toward) * 0.65 + sheen * 0.25);
  float shade = (1.0 - lit) * uDark * uContrast / (0.6 + 0.4 * uContrast);
  lab.x *= 1.0 - 0.3 * shade;
  float thin = mix(lit * 0.24 * uContrast, shade * 0.25, uDark);
  float amount = min(uIntensity, 1.0) * clamp(1.0 - thin, 0.0, 1.0);
  return paint(fromOklab(lab), amount);
}
"#;

#[component]
pub fn MeshGradientBackground(
    /// Where the light falls from, in degrees.
    #[prop(default = -45.0)]
    angle: f64,
    /// Two to eight CSS colors, given to the points in turn.
    #[prop(optional)]
    colors: Vec<&'static str>,
    /// How much the points differ in shade, and how deep the folds are lit.
    #[prop(default = 1.0)]
    contrast: f64,
    /// How much fine curl rides on the slow flow, from 0 to 1.
    #[prop(default = 0.5)]
    detail: f64,
    /// How far the points wander from where they rest.
    #[prop(default = 1.0)]
    drift: f64,
    /// How strongly the color covers the surface; past 1 the colors run at their own tone.
    #[prop(default = 1.0)]
    intensity: f64,
    /// How many color points there are, from 2 to 8.
    #[prop(default = 6.0)]
    points: f64,
    /// The size of the flow that bends the field: higher is finer.
    #[prop(default = 1.0)]
    scale: f64,
    /// Another layout of the same look.
    #[prop(default = 0.0)]
    seed: f64,
    /// How softly the areas blend, from 0 (each point owns its ground) to 1.
    #[prop(default = 0.7)]
    softness: f64,
    /// How far from the middle the points rest.
    #[prop(default = 1.0)]
    spread: f64,
    /// How far the flow bends the field.
    #[prop(default = 1.0)]
    warp: f64,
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
            name="mesh-gradient-background"
            speed=speed
            still=8.0
            uniforms=vec![
                ("uAngle", vec![angle.to_radians() as f32]),
                ("uContrast", vec![contrast as f32]),
                ("uDetail", vec![detail as f32]),
                ("uDrift", vec![drift as f32]),
                ("uIntensity", vec![intensity as f32]),
                ("uPoints", vec![points as f32]),
                ("uScale", vec![scale as f32]),
                ("uSeed", vec![seed as f32]),
                ("uSoftness", vec![softness as f32]),
                ("uSpread", vec![spread as f32]),
                ("uWarp", vec![warp as f32]),
            ]
        >
            {children.map(|children| children())}
        </BackgroundCanvas>
    }
}
