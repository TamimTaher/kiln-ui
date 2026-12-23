//! A ring of fire: a bright rim around an empty middle, with streamers of light
//! that reach outward and waver. It is a GLSL scene on Background Canvas, drawn
//! only while it's on screen; with reduced motion it holds one still frame.

use super::background_canvas::{BackgroundCanvas, Fade};
use leptos::prelude::*;

const COLORS: [&str; 4] = ["#7c2d12", "#f97316", "#fde68a", "#ffffff"];

const SCENE: &str = r#"
uniform vec3 uColors[8];
uniform int uColorsCount;
uniform float uRadius;
uniform float uReach;
uniform float uIntensity;
vec4 scene(vec2 frag) {
  vec2 lean = (uPointer.xy / uResolution - 0.5) * uPointer.z;
  vec2 p = fitted(frag) - lean * 0.05;
  float r = length(p);
  vec2 dir = p / max(r, 0.0001);
  float edge = r - uRadius * mix(0.8, 1.0, uIntro);
  // Streamers: noise read around the ring and sliding outward, so no seam shows.
  float streams = 0.5 + 0.5 * fbm(dir * 2.5 + r * 1.5 - uTime * 0.12, 4);
  float flare = exp(-max(edge, 0.0) / (uReach * (0.03 + 0.3 * streams * streams)));
  float inside = exp(min(edge, 0.0) * 45.0);
  float rim = exp(-abs(edge) * 70.0);
  float amount = flare * inside * 0.85 + rim;
  return glow(ramp(uColors, uColorsCount, amount), amount * uIntensity * uIntro);
}
"#;

#[component]
pub fn CoronaBackground(
    /// Two to eight CSS colors, from the streamers' tips to the rim.
    #[prop(optional)]
    colors: Vec<&'static str>,
    /// The ring's radius, as a share of the box's shorter side.
    #[prop(default = 0.28)]
    radius: f64,
    /// How far the streamers reach.
    #[prop(default = 1.0)]
    reach: f64,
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
            name="corona-background"
            speed=speed
            still=6.0
            uniforms=vec![
                ("uRadius", vec![radius as f32]),
                ("uReach", vec![reach as f32]),
                ("uIntensity", vec![intensity as f32]),
            ]
        >
            {children.map(|children| children())}
        </BackgroundCanvas>
    }
}
