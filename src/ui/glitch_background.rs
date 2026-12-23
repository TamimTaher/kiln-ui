//! A broken signal: rows of blocks that jump sideways, split into red and cyan
//! at their edges and settle again. It is a GLSL scene on Background Canvas,
//! drawn only while it's on screen; with reduced motion it holds one still
//! frame.

use super::background_canvas::{BackgroundCanvas, Fade};
use leptos::prelude::*;


const SCENE: &str = r#"
uniform vec3 uColor;
uniform float uAmount;
uniform float uDensity;
uniform float uIntensity;
// Whether there's a block here: rows of them, some knocked sideways for a moment.
float blocks(vec2 uv) {
  float row = floor(uv.y * 18.0);
  float tick = floor(uTime * 3.0);
  float jolt = step(0.85, hash21(vec2(row, tick)));
  float x = uv.x + jolt * (hash21(vec2(row + 3.0, tick)) - 0.5) * 0.4 * uAmount;
  float wide = floor(x * (3.0 + 5.0 * hash21(vec2(row, 1.0))));
  float change = floor(uTime * 0.4 + hash21(vec2(row, 9.0)));
  return step(1.0 - 0.25 * uDensity, hash21(vec2(wide, row + change * 13.0)));
}
vec4 scene(vec2 frag) {
  vec2 uv = uvOf(frag);
  // The channels are read from three places; now and then the split widens.
  float split = 0.006 * uAmount * (1.0 + 3.0 * step(0.9, hash21(vec2(floor(uTime * 2.0), 2.0))));
  vec3 rgb = vec3(blocks(uv + vec2(split, 0.0)), blocks(uv), blocks(uv - vec2(split, 0.0)));
  vec3 light = uColor * rgb.g + (vec3(1.0, 0.1, 0.35) * rgb.r + vec3(0.0, 0.9, 1.0) * rgb.b) * (1.0 - rgb.g);
  float amount = max(light.r, max(light.g, light.b));
  return glow(light / max(amount, 0.0001), amount * 0.8 * uIntensity * uIntro);
}
"#;

#[component]
pub fn GlitchBackground(
    /// The blocks' color, any CSS color.
    #[prop(optional, into)]
    color: Option<String>,
    /// How far rows jump and how wide the color split is.
    #[prop(default = 1.0)]
    amount: f64,
    /// How much of each row is filled with blocks.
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
            name="glitch-background"
            speed=speed
            still=3.0
            uniforms=vec![
                ("uAmount", vec![amount as f32]),
                ("uDensity", vec![density as f32]),
                ("uIntensity", vec![intensity as f32]),
            ]
        >
            {children.map(|children| children())}
        </BackgroundCanvas>
    }
}
