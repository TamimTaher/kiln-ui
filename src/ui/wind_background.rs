//! Wind made visible: fine streaks that run across the box along long bends in
//! the air, each at its own speed. It is a GLSL scene on Background Canvas,
//! drawn only while it's on screen; with reduced motion it holds one still
//! frame.

use super::background_canvas::{BackgroundCanvas, Fade};
use leptos::prelude::*;


const SCENE: &str = r#"
uniform vec3 uColor;
uniform float uStrength;
uniform float uDensity;
uniform float uIntensity;
vec4 scene(vec2 frag) {
  float side = min(uResolution.x, uResolution.y);
  vec2 p = fitted(frag);
  // Gusts follow long, slow bends in the air.
  float bend = snoise(vec2(p.x * 0.9 - uTime * 0.05, p.y * 0.7)) * 0.18 + snoise(vec2(p.x * 2.3, p.y * 1.5 + uTime * 0.03)) * 0.04;
  float rows = 26.0 * uDensity;
  float y = (p.y + bend) * rows;
  vec3 h = hash32(vec2(floor(y), 9.0));
  float across = abs(fract(y) - 0.5 - (h.x - 0.5) * 0.5) / rows * side;
  // Each streak is a dash that runs along its row at its own speed, and thins at both ends.
  float period = 1.2 + 1.5 * h.z;
  float along = mod(p.x - uTime * (0.35 + 0.5 * h.y) * uStrength + h.z * 10.0, period) / period;
  float len = 0.25 + 0.3 * h.y;
  float dash = smoothstep(0.0, len * 0.5, along) * smoothstep(len, len * 0.5, along);
  float line = smoothstep(1.4 * uPixelRatio, 0.2 * uPixelRatio, across);
  return glow(uColor, line * dash * step(0.35, h.z) * (0.4 + 0.6 * h.y) * uIntensity * uIntro);
}
"#;

#[component]
pub fn WindBackground(
    /// The streaks' color, any CSS color.
    #[prop(optional, into)]
    color: Option<String>,
    /// How fast the streaks travel.
    #[prop(default = 1.0)]
    strength: f64,
    /// How many rows of streaks there are.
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
    view! {
        <BackgroundCanvas
            class=class
            colors=vec![
                ("uColor", color.unwrap_or_else(|| "var(--foreground)".to_string())),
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
            name="wind-background"
            speed=speed
            still=5.0
            uniforms=vec![
                ("uStrength", vec![strength as f32]),
                ("uDensity", vec![density as f32]),
                ("uIntensity", vec![intensity as f32]),
            ]
        >
            {children.map(|children| children())}
        </BackgroundCanvas>
    }
}
