//! Fine lines of light strung across the box, rising and falling like plucked
//! strings, each in its own color. It is a GLSL scene on Background Canvas,
//! drawn only while it's on screen; with reduced motion it holds one still
//! frame.

use super::background_canvas::{BackgroundCanvas, Fade};
use leptos::prelude::*;

const COLORS: [&str; 3] = ["#22d3ee", "#818cf8", "#e879f9"];

const SCENE: &str = r#"
uniform vec3 uColors[8];
uniform int uColorsCount;
uniform float uCount;
uniform float uAmplitude;
uniform float uIntensity;
vec4 scene(vec2 frag) {
  float side = min(uResolution.x, uResolution.y);
  vec2 box = uResolution / side;
  vec2 p = fitted(frag);
  float x = p.x / box.x;
  float lean = (uPointer.y / uResolution.y - 0.5) * uPointer.z;
  vec4 sum = vec4(0.0);
  for (int i = 0; i < 8; i++) {
    float fi = float(i);
    if (fi >= uCount) break;
    float k = fi / max(uCount - 1.0, 1.0);
    // Two swells that slide past each other, pinched to nothing at both ends of the box.
    float swing = sin(x * (5.0 + 3.0 * k) + uTime * (0.5 + 0.3 * k) + fi) + 0.5 * sin(x * (11.0 - 4.0 * k) - uTime * 0.7 + fi * 2.0);
    float y = (uAmplitude * 0.18 * swing * mix(0.3, 1.0, uIntro) + lean * 0.3) * cos(x * PI);
    // A bright core and a soft halo, measured in CSS pixels.
    float d = abs(p.y - y) * side / uPixelRatio;
    float line = exp(-d * d / 2.0) + 0.35 * exp(-d / 14.0);
    sum += vec4(ramp(uColors, uColorsCount, k) * line, line);
  }
  vec3 color = sum.a > 0.0 ? sum.rgb / sum.a : vec3(0.0);
  return glow(color, sum.a * 0.7 * uIntensity * uIntro);
}
"#;

#[component]
pub fn LightWavesBackground(
    /// Two to eight CSS colors, from the first line to the last.
    #[prop(optional)]
    colors: Vec<&'static str>,
    /// How many lines there are, from 1 to 8.
    #[prop(default = 5.0)]
    count: f64,
    /// How far the lines swing.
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
            name="light-waves-background"
            speed=speed
            still=5.0
            uniforms=vec![
                ("uCount", vec![count as f32]),
                ("uAmplitude", vec![amplitude as f32]),
                ("uIntensity", vec![intensity as f32]),
            ]
        >
            {children.map(|children| children())}
        </BackgroundCanvas>
    }
}
