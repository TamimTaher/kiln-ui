//! The classic plasma: interfering waves of color that roll through your
//! palette without ever repeating. It is a GLSL scene on Background Canvas,
//! drawn only while it's on screen; with reduced motion it holds one still
//! frame.

use super::background_canvas::{BackgroundCanvas, Fade};
use leptos::prelude::*;

const COLORS: [&str; 4] = ["#ff3d81", "#ffb347", "#3ddcff", "#7b5cff"];

const SCENE: &str = r#"
uniform vec3 uColors[8];
uniform int uColorsCount;
uniform float uScale;
uniform float uBands;
uniform float uIntensity;
vec4 scene(vec2 frag) {
  float side = min(uResolution.x, uResolution.y);
  vec2 p = fitted(frag) * uScale * 6.0;
  float t = uTime * 0.5;
  // The round wave spreads from a center that wanders, and goes to the pointer when it's there.
  vec2 center = (uPointer.xy - 0.5 * uResolution) / side * uScale * 6.0 * uPointer.z + vec2(sin(t * 0.3), cos(t * 0.4)) * 2.0;
  float v = sin(p.x * 1.1 + t);
  v += sin(p.y * 1.3 - t * 0.8);
  v += sin((p.x + p.y) * 0.8 + t * 0.6);
  v += sin(length(p - center) * 1.6 - t);
  return paint(loopRamp(uColors, uColorsCount, v * 0.125 * uBands + uTime * 0.02), uIntensity * uIntro);
}
"#;

#[component]
pub fn PlasmaBackground(
    /// Two to eight CSS colors the scene runs through.
    #[prop(optional)]
    colors: Vec<&'static str>,
    /// The size of the waves: higher is finer.
    #[prop(default = 1.0)]
    scale: f64,
    /// How many times the palette repeats across the waves.
    #[prop(default = 1.0)]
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
            name="plasma-background"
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
