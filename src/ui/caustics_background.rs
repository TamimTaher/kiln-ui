//! The net of light at the bottom of a swimming pool: bright lines that weave,
//! split and rejoin over tinted water. It is a GLSL scene on Background Canvas,
//! drawn only while it's on screen; with reduced motion it holds one still
//! frame.

use super::background_canvas::{BackgroundCanvas, Fade};
use leptos::prelude::*;


const SCENE: &str = r#"
uniform vec3 uColor;
uniform vec3 uWater;
uniform float uScale;
uniform float uIntensity;
// Bright where either of two folded noise fields crosses zero: lines that split and rejoin.
float net(vec2 p, float t) {
  vec2 q = p + 0.3 * vec2(snoise(p * 0.9 + vec2(t, 0.0)), snoise(p * 0.9 + vec2(4.0, t)));
  float a = abs(snoise(q * 1.4 + vec2(0.0, t * 0.7)));
  float b = abs(snoise(q * 1.83 + vec2(9.0 - t * 0.6, 3.0)));
  return pow(1.0 - min(a, b), 9.0);
}
vec4 scene(vec2 frag) {
  vec2 p = fitted(frag) * uScale * 3.0;
  float t = uTime * 0.25;
  // The water bulges like a lens under the pointer.
  vec2 away = (frag - uPointer.xy) / (uPixelRatio * 160.0);
  p += uPointer.z * 0.25 * exp(-dot(away, away)) * away;
  float light = net(p, t) + 0.5 * net(p * 1.7 + 11.0, t * 1.3);
  vec4 pool = paint(uWater, 0.55 * uIntensity * uIntro);
  return over(glow(uColor, light * 0.8 * uIntensity * uIntro), pool);
}
"#;

#[component]
pub fn CausticsBackground(
    /// The light's color, any CSS color.
    #[prop(optional, into)]
    color: Option<String>,
    /// The water's tint.
    #[prop(optional, into)]
    water: Option<String>,
    /// The size of the net: higher is finer.
    #[prop(default = 1.0)]
    scale: f64,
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
    view! {
        <BackgroundCanvas
            class=class
            colors=vec![
                ("uColor", color.unwrap_or_else(|| "#e0f7ff".to_string())),
                ("uWater", water.unwrap_or_else(|| "#0ea5e9".to_string())),
            ]
            fade=fade
            grain=grain
            interactive=interactive
            opacity=opacity
            palettes=vec![
            ]
            paused=paused
            quality=quality
            scene=SCENE
            name="caustics-background"
            speed=speed
            still=6.0
            uniforms=vec![
                ("uScale", vec![scale as f32]),
                ("uIntensity", vec![intensity as f32]),
            ]
        >
            {children.map(|children| children())}
        </BackgroundCanvas>
    }
}
