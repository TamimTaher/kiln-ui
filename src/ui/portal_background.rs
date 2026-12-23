//! A doorway of light: a bright ring with streaks spiraling into its dark
//! middle and a glow spilling outside it. It is a GLSL scene on Background
//! Canvas, drawn only while it's on screen; with reduced motion it holds one
//! still frame.

use super::background_canvas::{BackgroundCanvas, Fade};
use leptos::prelude::*;

const COLORS: [&str; 3] = ["#22d3ee", "#818cf8", "#e879f9"];

const SCENE: &str = r#"
uniform vec3 uColors[8];
uniform int uColorsCount;
uniform float uSize;
uniform float uTwist;
uniform float uIntensity;
vec4 scene(vec2 frag) {
  vec2 p = fitted(frag);
  float a = atan(p.y, p.x);
  float k = length(p) / (0.3 * uSize * mix(0.6, 1.0, uIntro));
  // Five arms, wound tighter toward the middle; whole turns only, so no seam shows.
  float wobble = snoise(vec2(cos(a), sin(a)) * 1.5 + k * 2.0 - uTime * 0.3);
  float arms = 0.5 + 0.5 * sin(5.0 * (a + uTwist * 0.6 / (k + 0.3) + uTime * 0.5) + 2.0 * wobble);
  float rim = exp(-pow((k - 1.0) * 6.0, 2.0)) * (0.7 + 0.3 * arms);
  float inner = smoothstep(1.0, 0.25, k) * smoothstep(0.0, 0.4, k) * arms * 0.5;
  float outer = exp(-max(k - 1.0, 0.0) * 4.0) * 0.3 * (0.5 + 0.5 * arms);
  float amount = rim + (k < 1.0 ? inner : outer);
  return glow(loopRamp(uColors, uColorsCount, a / TAU + k * 0.4 - uTime * 0.05), amount * uIntensity * uIntro);
}
"#;

#[component]
pub fn PortalBackground(
    /// Two to eight CSS colors that travel around the ring.
    #[prop(optional)]
    colors: Vec<&'static str>,
    /// How large the ring is.
    #[prop(default = 1.0)]
    size: f64,
    /// How tightly the arms wind toward the middle.
    #[prop(default = 1.0)]
    twist: f64,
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
            name="portal-background"
            speed=speed
            still=5.0
            uniforms=vec![
                ("uSize", vec![size as f32]),
                ("uTwist", vec![twist as f32]),
                ("uIntensity", vec![intensity as f32]),
            ]
        >
            {children.map(|children| children())}
        </BackgroundCanvas>
    }
}
