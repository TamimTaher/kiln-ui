//! Layers of waves rising from the bottom of the box, each a sheet of color
//! sliding past the ones behind it. It is a GLSL scene on Background Canvas,
//! drawn only while it's on screen; with reduced motion it holds one still
//! frame.

use super::background_canvas::{BackgroundCanvas, Fade};
use leptos::prelude::*;

const COLORS: [&str; 4] = ["#bae6fd", "#7dd3fc", "#38bdf8", "#0ea5e9"];

const SCENE: &str = r#"
uniform vec3 uColors[8];
uniform int uColorsCount;
uniform float uWaves;
uniform float uHeight;
uniform float uAmplitude;
uniform float uIntensity;
vec4 scene(vec2 frag) {
  vec2 uv = uvOf(frag);
  float x = uv.x * uResolution.x / uResolution.y;
  float lean = (uPointer.x / uResolution.x - 0.5) * uPointer.z;
  float count = clamp(floor(uWaves + 0.5), 1.0, 8.0);
  float aa = 1.5 / uResolution.y;
  int n = max(uColorsCount, 1);
  vec4 sum = vec4(0.0);
  for (int i = 0; i < 8; i++) {
    float fi = float(i);
    if (fi >= count) break;
    // 0 is the wave at the back, 1 the one in front: lower, and a little faster.
    float k = fi / max(count - 1.0, 1.0);
    float swell = sin(x * (2.2 + k) + uTime * (0.35 + 0.25 * k) + fi * 1.9 + lean * 2.0) + 0.5 * sin(x * (4.7 - k) - uTime * 0.45 + fi * 0.7);
    float crest = uHeight * mix(1.0, 0.45, k) * mix(0.5, 1.0, uIntro) + uAmplitude * 0.06 * swell;
    sum = over(paint(uColors[i % n], smoothstep(crest + aa, crest - aa, uv.y) * 0.7), sum);
  }
  return sum * uIntensity * uIntro;
}
"#;

#[component]
pub fn WavyBackground(
    /// Two to eight CSS colors, from the wave at the back to the one in front.
    #[prop(optional)]
    colors: Vec<&'static str>,
    /// How many layers there are, from 1 to 8.
    #[prop(default = 4.0)]
    waves: f64,
    /// How far up the box the back wave reaches, from 0 to 1.
    #[prop(default = 0.5)]
    height: f64,
    /// How high the waves run.
    #[prop(default = 1.0)]
    amplitude: f64,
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
            name="wavy-background"
            speed=speed
            still=5.0
            uniforms=vec![
                ("uWaves", vec![waves as f32]),
                ("uHeight", vec![height as f32]),
                ("uAmplitude", vec![amplitude as f32]),
                ("uIntensity", vec![intensity as f32]),
            ]
        >
            {children.map(|children| children())}
        </BackgroundCanvas>
    }
}
