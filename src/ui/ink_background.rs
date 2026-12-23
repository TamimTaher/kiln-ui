//! Ink let into water: dense pools that pull into threads and curls on slow
//! currents, and swirl around the pointer. It is a GLSL scene on Background
//! Canvas, drawn only while it's on screen; with reduced motion it holds one
//! still frame.

use super::background_canvas::{BackgroundCanvas, Fade};
use leptos::prelude::*;

const COLORS: [&str; 3] = ["#94a3b8", "#334155", "#0f172a"];

const SCENE: &str = r#"
uniform vec3 uColors[8];
uniform int uColorsCount;
uniform float uScale;
uniform float uSpread;
uniform float uIntensity;
vec4 scene(vec2 frag) {
  vec2 p = fitted(frag) * uScale;
  float t = uTime * 0.04;
  // The pointer stirs the water around it.
  vec2 away = (frag - uPointer.xy) / (uPixelRatio * 200.0);
  p += uPointer.z * 0.12 * exp(-dot(away, away)) * vec2(-away.y, away.x);
  // Ink is carried twice over by slow currents, so it pulls into threads and curls.
  vec2 q = p + 0.6 * vec2(fbm(p + vec2(0.0, t), 3), fbm(p + vec2(5.2, -t), 3));
  vec2 r = q + 0.5 * vec2(fbm(q * 1.7 + vec2(t, 9.1), 3), fbm(q * 1.7 + vec2(3.3, t), 3));
  float ink = fbm(r * 1.3, 4) * 0.5 + 0.5;
  // It blooms outward as it first shows.
  float amount = smoothstep(1.0 - uSpread * mix(0.4, 1.0, uIntro), 1.2 - uSpread * 0.5, ink + 0.35);
  float dense = smoothstep(0.45, 0.9, ink);
  return paint(ramp(uColors, uColorsCount, dense), amount * uIntensity);
}
"#;

#[component]
pub fn InkBackground(
    /// Two to eight CSS colors, from thin ink to dense.
    #[prop(optional)]
    colors: Vec<&'static str>,
    /// The size of the curls: higher is finer.
    #[prop(default = 1.0)]
    scale: f64,
    /// How much of the box the ink takes, from 0 to 1.
    #[prop(default = 0.6)]
    spread: f64,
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
            name="ink-background"
            speed=speed
            still=5.0
            uniforms=vec![
                ("uScale", vec![scale as f32]),
                ("uSpread", vec![spread as f32]),
                ("uIntensity", vec![intensity as f32]),
            ]
        >
            {children.map(|children| children())}
        </BackgroundCanvas>
    }
}
