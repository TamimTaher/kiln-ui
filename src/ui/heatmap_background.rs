//! A slow field of warm and cool patches read through a thermal camera's
//! colors, with the pointer as a warm hand. It is a GLSL scene on Background
//! Canvas, drawn only while it's on screen; with reduced motion it holds one
//! still frame.

use super::background_canvas::{BackgroundCanvas, Fade};
use leptos::prelude::*;

const COLORS: [&str; 6] = ["#0b1026", "#3b1d8f", "#c026d3", "#f97316", "#fde047", "#ffffff"];

const SCENE: &str = r#"
uniform vec3 uColors[8];
uniform int uColorsCount;
uniform float uScale;
uniform float uBands;
uniform float uIntensity;
vec4 scene(vec2 frag) {
  vec2 p = fitted(frag) * uScale;
  float t = uTime * 0.06;
  float heat = fbm(p * 1.4 + vec2(t, -t * 0.7), 4) * 0.5 + 0.5;
  heat += 0.25 * snoise(p * 0.6 - vec2(t * 0.5, t));
  // The pointer is a warm hand on the sensor.
  float away = length(frag - uPointer.xy) / (uPixelRatio * 160.0);
  heat += 0.45 * uPointer.z * exp(-away * away);
  heat = clamp(heat, 0.0, 1.0);
  // Bands turn the field into the stepped readout of a thermal camera.
  float stepped = floor(heat * uBands + 0.5) / max(uBands, 1.0);
  heat = mix(heat, stepped, step(1.5, uBands) * 0.85);
  return paint(ramp(uColors, uColorsCount, heat), uIntensity * uIntro);
}
"#;

#[component]
pub fn HeatmapBackground(
    /// Two to eight CSS colors, from the coldest reading to the hottest.
    #[prop(optional)]
    colors: Vec<&'static str>,
    /// The size of the patches: higher is finer.
    #[prop(default = 1.0)]
    scale: f64,
    /// How many steps the readout has; 0 or 1 leaves it smooth.
    #[prop(default = 0.0)]
    bands: f64,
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
            name="heatmap-background"
            speed=speed
            still=5.0
            uniforms=vec![
                ("uScale", vec![scale as f32]),
                ("uBands", vec![bands as f32]),
                ("uIntensity", vec![intensity as f32]),
            ]
        >
            {children.map(|children| children())}
        </BackgroundCanvas>
    }
}
