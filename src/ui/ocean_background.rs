//! Open sea to the horizon: rows of swell that crowd together with distance,
//! and a path of glints under a low sun. It is a GLSL scene on Background
//! Canvas, drawn only while it's on screen; with reduced motion it holds one
//! still frame.

use super::background_canvas::{BackgroundCanvas, Fade};
use leptos::prelude::*;


const SCENE: &str = r#"
uniform vec3 uWater;
uniform vec3 uLight;
uniform float uHorizon;
uniform float uSwell;
uniform float uIntensity;
vec4 scene(vec2 frag) {
  vec2 uv = uvOf(frag);
  float aspect = uResolution.x / uResolution.y;
  float sun = 0.5 + (uPointer.x / uResolution.x - 0.5) * 0.2 * uPointer.z;
  if (uv.y > uHorizon) {
    // The sky: a low sun in its own glow.
    vec2 d = vec2((uv.x - sun) * aspect, uv.y - uHorizon - 0.03);
    float halo = exp(-dot(d, d) * 9.0) * 0.5 + exp(-length(d) * 2.2) * 0.25;
    float disc = smoothstep(0.036, 0.03, length(d));
    return glow(uLight, (halo + disc) * uIntensity * uIntro);
  }
  // The sea in perspective: the further down the box, the nearer, and rows crowd toward the horizon.
  float far = 1.0 / max(uHorizon - uv.y, 0.002);
  vec2 w = vec2((uv.x - 0.5) * aspect * far * 0.35, far * 0.35);
  float t = uTime * 0.4;
  float waves = (sin(w.y * 6.0 + t * 2.0 + 0.6 * snoise(w * vec2(0.5, 1.0) + t * 0.2)) * 0.5 + 0.35 * snoise(vec2(w.x * 2.0, w.y * 3.0 - t))) * uSwell;
  // Far water flattens into haze.
  float near = exp(-far * 0.035);
  float shade = 0.5 + 0.5 * waves * near;
  // Crests that face the sun flash, in a column under it.
  float column = exp(-pow((uv.x - sun) * aspect * (1.5 + far * 0.02), 2.0) * 6.0);
  float glint = pow(max(waves, 0.0), 3.0) * column;
  vec4 sea = paint(clamp(uWater * mix(0.55, 1.15, shade), 0.0, 1.0), 0.92 * uIntensity * uIntro);
  return over(glow(uLight, (glint * 1.2 + column * 0.12 * (1.0 - near)) * uIntensity * uIntro), sea);
}
"#;

#[component]
pub fn OceanBackground(
    /// The sea's color, any CSS color.
    #[prop(optional, into)]
    water: Option<String>,
    /// The sun's color, and the glints'.
    #[prop(optional, into)]
    light: Option<String>,
    /// How far up the box the horizon sits, from 0 to 1.
    #[prop(default = 0.58)]
    horizon: f64,
    /// How high the waves run.
    #[prop(default = 1.0)]
    swell: f64,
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
                ("uWater", water.unwrap_or_else(|| "#0b3a5e".to_string())),
                ("uLight", light.unwrap_or_else(|| "#ffd9a8".to_string())),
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
            name="ocean-background"
            speed=speed
            still=5.0
            uniforms=vec![
                ("uHorizon", vec![horizon as f32]),
                ("uSwell", vec![swell as f32]),
                ("uIntensity", vec![intensity as f32]),
            ]
        >
            {children.map(|children| children())}
        </BackgroundCanvas>
    }
}
