//! Your palette in wide bands across the box, set moving: slow noise bends the
//! bands into folds and they travel along the angle. Colors are mixed in OKLab
//! and held to a tone copy can sit on; light rides with the bands, and they bow
//! toward the pointer.

use super::background_canvas::{BackgroundCanvas, Fade};
use leptos::prelude::*;

const COLORS: [&str; 4] = ["#fb923c", "#f472b6", "#6366f1", "#38bdf8"];

/// Where a radial or conic gradient starts from.
// The docs site doesn't use every variant.
#[allow(dead_code)]
#[derive(Clone, Copy, PartialEq, Default)]
pub enum GradientOrigin {
    /// The middle of the box.
    #[default]
    Center,
    /// The top edge.
    Top,
    /// The bottom edge.
    Bottom,
    /// The left edge.
    Left,
    /// The right edge.
    Right,
}

/// The shape the bands take.
// The docs site doesn't use every variant.
#[allow(dead_code)]
#[derive(Clone, Copy, PartialEq, Default)]
pub enum GradientKind {
    /// Bands along the angle.
    #[default]
    Linear,
    /// Rings out from the origin.
    Radial,
    /// Wedges around the origin.
    Conic,
}

const SCENE: &str = r#"
uniform vec3 uColors[8];
uniform int uColorsCount;
uniform float uAngle;
uniform float uContrast;
uniform float uDetail;
uniform float uFlow;
uniform float uIntensity;
uniform vec2 uOrigin;
uniform float uScale;
uniform float uSeed;
uniform float uSoftness;
uniform float uType;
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
// The palette there and back, so only neighbors in the list ever blend.
// edge is one device pixel in runs of the palette: a flat band stays antialiased.
vec3 band(float t, float edge) {
  int last = max(uColorsCount - 1, 1);
  float x = (1.0 - abs(fract(t * 0.5) * 2.0 - 1.0)) * float(last);
  int i = int(min(floor(x), float(last - 1)));
  float soft = clamp(max(uSoftness, edge * float(last)) * 0.5, 0.0, 0.5);
  return mix(tone(toOklab(uColors[i])), tone(toOklab(uColors[min(i + 1, uColorsCount - 1)])), smoothstep(0.5 - soft, 0.5 + soft, x - float(i)));
}
vec4 scene(vec2 frag) {
  float side = min(uResolution.x, uResolution.y);
  // The box with its shorter side spanning 1, so the bends never stretch.
  vec2 box = uResolution / side;
  vec2 p = fitted(frag);
  float time = uTime * 0.04;
  // The run: across the box along the angle, out from the origin, or around it.
  vec2 dir = vec2(sin(uAngle), cos(uAngle));
  vec2 from = p - uOrigin * 0.5 * box;
  float r = max(length(from), 1e-4);
  float run, slope;
  if (uType < 0.5) {
    slope = uScale / (abs(dir.x) * box.x + abs(dir.y) * box.y);
    run = dot(p, dir) * slope + 0.5;
  } else if (uType < 1.5) {
    slope = uScale / length((0.5 + 0.5 * abs(uOrigin)) * box);
    run = r * slope;
  } else {
    float turns = 2.0 * max(floor(uScale + 0.5), 1.0);
    slope = turns / (TAU * max(r, 0.3));
    run = (atan(from.x, from.y) - uAngle) / TAU * turns;
  }
  // The bend, in short sides: two slow layers of noise, the finer one carried
  // by the broader. A stronger warp is also a broader one, so bands never break up.
  vec2 q = p + uSeed * 5.3;
  float broad = snoise(q * 0.6 / max(uWarp, 1.0) + vec2(time, -time * 0.6));
  float fine = snoise(rotate(1.1) * q * 1.5 + vec2(-time * 0.9, time * 1.2) + broad * 0.4);
  // The bands bow toward the pointer.
  vec2 away = p - (uPointer.xy - 0.5 * uResolution) / side;
  float bend = (broad * 0.24 * uWarp + fine * 0.07 * uDetail * min(uWarp, 1.0) + uPointer.z * 0.14 * exp(-dot(away, away) * 7.0)) * slope;
  // The bands slide into place as it first shows, then travel along the run.
  float t = run + bend - uTime * 0.02 * uFlow + (1.0 - uIntro) * 0.3;
  float edge = slope / side + length(vec2(dFdx(bend), dFdy(bend)));
  vec3 lab = band(t, edge * 1.5);
  // Light travels with the bands, two crests to a run of the palette: a crest
  // thins toward a light surface, the trough between two sinks into a dark one.
  float sheen = snoise(q * 0.35 + vec2(4.0 - time * 0.5, time * 0.3));
  float lit = smoothstep(0.0, 1.0, 0.5 + 0.2 * uDark - 0.5 * cos(2.0 * TAU * t + 1.6 * sheen));
  float shade = (1.0 - lit) * uDark * uContrast / (0.6 + 0.4 * uContrast);
  lab.x *= 1.0 - 0.2 * shade;
  float thin = mix(lit * 0.25 * uContrast, shade * 0.6, uDark);
  float amount = min(uIntensity, 1.0) * clamp(1.0 - thin, 0.0, 1.0);
  return paint(fromOklab(lab), amount);
}
"#;

#[component]
pub fn GradientBackground(
    /// The direction the bands run along, in degrees.
    #[prop(default = 135.0)]
    angle: f64,
    /// Two to eight CSS colors, in the order the bands run.
    #[prop(optional)]
    colors: Vec<&'static str>,
    /// How much light and shade ride with the bands.
    #[prop(default = 1.0)]
    contrast: f64,
    /// How much fine bending rides on the broad folds, from 0 to 1.
    #[prop(default = 0.5)]
    detail: f64,
    /// How fast the bands travel; 0 holds them in place while they still bend.
    #[prop(default = 1.0)]
    flow: f64,
    /// How strongly the color covers the surface; past 1 the colors run at their own tone.
    #[prop(default = 1.0)]
    intensity: f64,
    #[prop(optional)] origin: GradientOrigin,
    /// How many runs of the palette cross the box.
    #[prop(default = 1.0)]
    scale: f64,
    /// Another layout of the same look.
    #[prop(default = 0.0)]
    seed: f64,
    /// How softly one band blends into the next, from 0 (hard edges) to 1.
    #[prop(default = 1.0)]
    softness: f64,
    #[prop(optional)] kind: GradientKind,
    /// How far the bands bend out of line.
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
    let origin_value = match origin {
        GradientOrigin::Center => vec![0.0, 0.0],
        GradientOrigin::Top => vec![0.0, 1.0],
        GradientOrigin::Bottom => vec![0.0, -1.0],
        GradientOrigin::Left => vec![-1.0, 0.0],
        GradientOrigin::Right => vec![1.0, 0.0],
    };
    let kind_value = match kind {
        GradientKind::Linear => vec![0.0],
        GradientKind::Radial => vec![1.0],
        GradientKind::Conic => vec![2.0],
    };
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
            name="gradient-background"
            speed=speed
            still=6.0
            uniforms=vec![
                ("uAngle", vec![angle.to_radians() as f32]),
                ("uContrast", vec![contrast as f32]),
                ("uDetail", vec![detail as f32]),
                ("uFlow", vec![flow as f32]),
                ("uIntensity", vec![intensity as f32]),
                ("uOrigin", origin_value),
                ("uScale", vec![scale as f32]),
                ("uSeed", vec![seed as f32]),
                ("uSoftness", vec![softness as f32]),
                ("uType", kind_value),
                ("uWarp", vec![warp as f32]),
            ]
        >
            {children.map(|children| children())}
        </BackgroundCanvas>
    }
}
