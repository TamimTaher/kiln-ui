//! Smoke rising from the bottom of the box in slow curls that spread, thin and
//! part around the pointer. It is a GLSL scene on Background Canvas, drawn only
//! while it's on screen; with reduced motion it holds one still frame.

use super::background_canvas::{BackgroundCanvas, Fade};
use leptos::prelude::*;


const SCENE: &str = r#"
uniform vec3 uColor;
uniform float uDensity;
uniform float uScale;
uniform float uIntensity;
vec4 scene(vec2 frag) {
  vec2 uv = uvOf(frag);
  vec2 p = vec2((uv.x - 0.5) * uResolution.x / uResolution.y, uv.y) * uScale * 2.2;
  float t = uTime * 0.12;
  // The pointer parts the smoke.
  vec2 away = (frag - uPointer.xy) / (uPixelRatio * 150.0);
  float cleared = uPointer.z * exp(-dot(away, away));
  // Smoke rises, and curls as it goes: the noise that shapes it is itself carried sideways by noise.
  vec2 q = p - vec2(0.0, t * 1.4);
  q.x += 0.45 * snoise(vec2(p.x * 0.7, p.y * 0.6 - t)) * (0.3 + uv.y);
  q += 0.25 * vec2(snoise(q * 1.7 + 3.0), snoise(q * 1.7 - 5.0));
  float body = fbm(q * 1.2, 5) * 0.5 + 0.5;
  // Thick where it starts at the bottom, thinning as it climbs.
  float rise = smoothstep(1.05, 0.0, uv.y) * mix(0.3, 1.0, uIntro);
  float amount = smoothstep(0.42, 0.95, body + rise * 0.45 * uDensity - 0.2) * rise * (1.0 - 0.8 * cleared);
  vec3 color = uColor * (0.75 + 0.35 * snoise(q * 0.8));
  return paint(clamp(color, 0.0, 1.0), amount * uIntensity);
}
"#;

#[component]
pub fn SmokeBackground(
    /// The smoke's color, any CSS color.
    #[prop(optional, into)]
    color: Option<String>,
    /// How thick the smoke is.
    #[prop(default = 1.0)]
    density: f64,
    /// The size of the curls: higher is finer.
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
                ("uColor", color.unwrap_or_else(|| "#94a3b8".to_string())),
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
            name="smoke-background"
            speed=speed
            still=8.0
            uniforms=vec![
                ("uDensity", vec![density as f32]),
                ("uScale", vec![scale as f32]),
                ("uIntensity", vec![intensity as f32]),
            ]
        >
            {children.map(|children| children())}
        </BackgroundCanvas>
    }
}
