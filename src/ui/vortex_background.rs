//! Specks of light caught in a whirlpool: they streak around the center on
//! spiral paths and fall in, smaller and faster as they go. It is a GLSL scene
//! on Background Canvas, drawn only while it's on screen; with reduced motion
//! it holds one still frame.

use super::background_canvas::{BackgroundCanvas, Fade};
use leptos::prelude::*;

const COLORS: [&str; 4] = ["#ffffff", "#67e8f9", "#818cf8", "#4c1d95"];

const SCENE: &str = r#"
uniform vec3 uColors[8];
uniform int uColorsCount;
uniform float uTwist;
uniform float uDensity;
uniform float uIntensity;
vec4 scene(vec2 frag) {
  vec2 lean = (uPointer.xy / uResolution - 0.5) * uPointer.z;
  vec2 p = fitted(frag) - lean * 0.1;
  float r = length(p) + 1e-4;
  float a = atan(p.y, p.x);
  float depth = log(r);
  // In these coordinates a straight row is a spiral arm, and moving down a column is falling in.
  float around = floor(24.0 * uDensity + 0.5);
  vec2 q = vec2((a / TAU + 0.5) * around + depth * uTwist * 4.0, depth * 5.0 * uDensity + uTime * 0.5);
  vec2 id = floor(q);
  vec3 h = hash32(vec2(mod(id.x, around), id.y));
  // Each cell holds one speck, stretched along the way it is going.
  vec2 d = fract(q) - 0.5 - (h.xy - 0.5) * 0.5;
  float speck = exp(-(d.x * d.x * 3.0 + d.y * d.y * 60.0)) * step(0.35, h.z);
  float core = exp(-r * r * 60.0);
  vec3 color = ramp(uColors, uColorsCount, clamp(r * 1.6, 0.0, 1.0));
  float amount = speck * smoothstep(0.0, 0.08, r) * (0.3 + 0.7 * exp(-r * 2.0)) + core;
  return glow(mix(color, vec3(1.0), core), amount * uIntensity * uIntro);
}
"#;

#[component]
pub fn VortexBackground(
    /// Two to eight CSS colors, from the center outward.
    #[prop(optional)]
    colors: Vec<&'static str>,
    /// How tightly the arms wind.
    #[prop(default = 1.0)]
    twist: f64,
    /// How many specks there are.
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
            name="vortex-background"
            speed=speed
            still=5.0
            uniforms=vec![
                ("uTwist", vec![twist as f32]),
                ("uDensity", vec![density as f32]),
                ("uIntensity", vec![intensity as f32]),
            ]
        >
            {children.map(|children| children())}
        </BackgroundCanvas>
    }
}
