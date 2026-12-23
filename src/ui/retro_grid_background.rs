//! A floor of grid lines running away to a glowing horizon, sliding toward you
//! without end. It is a GLSL scene on Background Canvas, drawn only while it's
//! on screen; with reduced motion it holds one still frame.

use super::background_canvas::{BackgroundCanvas, Fade};
use leptos::prelude::*;


const SCENE: &str = r#"
uniform vec3 uColor;
uniform float uHorizon;
uniform float uDensity;
uniform float uIntensity;
vec4 scene(vec2 frag) {
  vec2 uv = uvOf(frag);
  float aspect = uResolution.x / uResolution.y;
  float below = max(uHorizon - uv.y, 0.0001);
  // The floor: the further down the box, the nearer to you.
  float depth = 1.0 / below;
  vec2 g = vec2((uv.x - 0.5) * aspect * depth, depth + uTime * 0.6) * uDensity * 1.2;
  vec2 w = fwidth(g);
  vec2 lines = smoothstep(w * 1.5, vec2(0.0), abs(fract(g) - 0.5));
  // Far lines crowd closer than a pixel: they fade out before they turn to noise.
  float grid = max(lines.x, lines.y) * exp(-max(w.x, w.y) * 3.0) * step(uv.y, uHorizon);
  float haze = exp(-abs(uv.y - uHorizon) * mix(8.0, 26.0, step(uHorizon, uv.y))) * 0.55;
  return glow(uColor, (grid * 0.9 + haze) * uIntensity * uIntro);
}
"#;

#[component]
pub fn RetroGridBackground(
    /// The color of the lines and the horizon, any CSS color.
    #[prop(optional, into)]
    color: Option<String>,
    /// How far up the box the horizon sits, from 0 to 1.
    #[prop(default = 0.6)]
    horizon: f64,
    /// How closely the lines are set.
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
                ("uColor", color.unwrap_or_else(|| "#e879f9".to_string())),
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
            name="retro-grid-background"
            speed=speed
            still=3.0
            uniforms=vec![
                ("uHorizon", vec![horizon as f32]),
                ("uDensity", vec![density as f32]),
                ("uIntensity", vec![intensity as f32]),
            ]
        >
            {children.map(|children| children())}
        </BackgroundCanvas>
    }
}
