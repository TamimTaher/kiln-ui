//! Ridgelines one behind another, paler with distance, as if a desert stood in
//! haze at the foot of the page. It is a GLSL scene on Background Canvas, drawn
//! only while it's on screen; with reduced motion it holds one still frame.

use super::background_canvas::{BackgroundCanvas, Fade};
use leptos::prelude::*;

const COLORS: [&str; 5] = ["#f3d9b1", "#e2b07a", "#c9854f", "#8a4b2a", "#4a2716"];

const SCENE: &str = r#"
uniform vec3 uColors[8];
uniform int uColorsCount;
uniform float uLayers;
uniform float uHeight;
uniform float uIntensity;
vec4 scene(vec2 frag) {
  vec2 uv = uvOf(frag);
  float aspect = uResolution.x / uResolution.y;
  float lean = (uPointer.x / uResolution.x - 0.5) * uPointer.z;
  float count = clamp(floor(uLayers + 0.5), 2.0, 7.0);
  float aa = 1.5 / uResolution.y;
  vec4 sum = vec4(0.0);
  for (int i = 0; i < 7; i++) {
    float fi = float(i);
    if (fi >= count) break;
    // 0 is the farthest ridge, 1 the nearest.
    float k = fi / (count - 1.0);
    float x = uv.x * aspect * mix(1.6, 0.8, k) + fi * 7.7 + uTime * 0.004 * (1.0 + 3.0 * k) + lean * 0.08 * k;
    // A ridge: long swells with a finer ripple, as wind leaves them.
    float ridge = 0.5 + 0.5 * snoise(vec2(x, fi * 3.1));
    ridge = ridge * ridge * (3.0 - 2.0 * ridge) + 0.12 * snoise(vec2(x * 3.0, fi));
    float top = uHeight * mix(0.75, 0.2, k) + 0.16 * mix(0.6, 1.0, k) * ridge * mix(0.6, 1.0, uIntro);
    float body = smoothstep(top + aa, top - aa, uv.y);
    // Light rakes across: a dune is brightest just under its crest.
    float crest = exp(-max(top - uv.y, 0.0) * 14.0);
    vec3 color = ramp(uColors, uColorsCount, k) * (0.85 + 0.25 * crest);
    sum = over(paint(min(color, 1.0), body), sum);
  }
  return sum * uIntensity * uIntro;
}
"#;

#[component]
pub fn DunesBackground(
    /// Two to eight CSS colors, from the farthest ridge to the nearest.
    #[prop(optional)]
    colors: Vec<&'static str>,
    /// How many ridges there are, from 2 to 7.
    #[prop(default = 5.0)]
    layers: f64,
    /// How far up the box the farthest ridge reaches, from 0 to 1.
    #[prop(default = 0.6)]
    height: f64,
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
            name="dunes-background"
            speed=speed
            still=5.0
            uniforms=vec![
                ("uLayers", vec![layers as f32]),
                ("uHeight", vec![height as f32]),
                ("uIntensity", vec![intensity as f32]),
            ]
        >
            {children.map(|children| children())}
        </BackgroundCanvas>
    }
}
