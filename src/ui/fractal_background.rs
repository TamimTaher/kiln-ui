//! A Julia set that never holds still: curling, branching filigree that folds
//! into itself and opens again as its one number changes. It is a GLSL scene on
//! Background Canvas, drawn only while it's on screen; with reduced motion it
//! holds one still frame.

use super::background_canvas::{BackgroundCanvas, Fade};
use leptos::prelude::*;

const COLORS: [&str; 4] = ["#0ea5e9", "#6366f1", "#e879f9", "#f59e0b"];

const SCENE: &str = r#"
uniform vec3 uColors[8];
uniform int uColorsCount;
uniform float uZoom;
uniform float uIntensity;
vec4 scene(vec2 frag) {
  vec2 lean = (uPointer.xy / uResolution - 0.5) * uPointer.z;
  vec2 z = fitted(frag) * 2.4 / max(uZoom, 0.1);
  float t = uTime * 0.1;
  // The constant goes round a circle; every place on it makes a different set.
  vec2 c = 0.7885 * vec2(cos(t), sin(t)) + lean * 0.1;
  float n = 0.0;
  for (int i = 0; i < 80; i++) {
    z = vec2(z.x * z.x - z.y * z.y, 2.0 * z.x * z.y) + c;
    if (dot(z, z) > 64.0) break;
    n += 1.0;
  }
  if (n > 79.5) return vec4(0.0);
  // How long it took to escape, with the steps between whole counts filled in.
  float took = n - log2(log2(dot(z, z))) + 3.0;
  return paint(loopRamp(uColors, uColorsCount, took * 0.035 + uTime * 0.02), smoothstep(0.0, 8.0, took) * uIntensity * uIntro);
}
"#;

#[component]
pub fn FractalBackground(
    /// Two to eight CSS colors the bands run through.
    #[prop(optional)]
    colors: Vec<&'static str>,
    /// How close in the view is: higher is closer.
    #[prop(default = 1.0)]
    zoom: f64,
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
            name="fractal-background"
            speed=speed
            still=11.0
            uniforms=vec![
                ("uZoom", vec![zoom as f32]),
                ("uIntensity", vec![intensity as f32]),
            ]
        >
            {children.map(|children| children())}
        </BackgroundCanvas>
    }
}
