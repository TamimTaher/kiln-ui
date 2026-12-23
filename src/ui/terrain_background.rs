//! A landscape drawn as lines alone: one ridge profile behind another, nearer
//! ones hiding what lies beyond them. It is a GLSL scene on Background Canvas,
//! drawn only while it's on screen; with reduced motion it holds one still
//! frame.

use super::background_canvas::{BackgroundCanvas, Fade};
use leptos::prelude::*;


const SCENE: &str = r#"
uniform vec3 uColor;
uniform float uLines;
uniform float uHeight;
uniform float uIntensity;
vec4 scene(vec2 frag) {
  vec2 uv = uvOf(frag);
  float aspect = uResolution.x / uResolution.y;
  float px = uPixelRatio / uResolution.y;
  float lean = (uPointer.x / uResolution.x - 0.5) * uPointer.z;
  float count = clamp(floor(uLines + 0.5), 4.0, 40.0);
  float x = (uv.x - 0.5) * aspect;
  // Peaks stand in the middle of the box and fall away to its sides.
  float middle = exp(-pow((uv.x - 0.5 - lean * 0.15) * 3.2, 2.0));
  float amount = 0.0;
  float hidden = 0.0;
  // From the nearest ridge, at the bottom, to the farthest.
  for (int i = 0; i < 40; i++) {
    float fi = float(i);
    if (fi >= count) break;
    float k = fi / (count - 1.0);
    float h = 0.5 + 0.5 * snoise(vec2(x * 3.0 + fi * 1.7, fi * 0.9 + uTime * 0.12));
    float y = mix(0.08, 0.72, k) + uHeight * 0.2 * h * h * middle * uIntro + 0.003 * snoise(vec2(x * 20.0, fi));
    float line = (1.0 - smoothstep(0.5 * px, 2.0 * px, abs(uv.y - y))) * (1.0 - hidden);
    amount = max(amount, line * mix(1.0, 0.4, k));
    // Anything under this ridge is ground: nothing behind it shows through.
    hidden = max(hidden, step(uv.y, y));
  }
  return glow(uColor, amount * 0.9 * uIntensity * uIntro);
}
"#;

#[component]
pub fn TerrainBackground(
    /// The lines' color, any CSS color.
    #[prop(optional, into)]
    color: Option<String>,
    /// How many ridges there are, from 4 to 40.
    #[prop(default = 24.0)]
    lines: f64,
    /// How tall the peaks are.
    #[prop(default = 1.0)]
    height: f64,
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
            name="terrain-background"
            speed=speed
            still=5.0
            uniforms=vec![
                ("uLines", vec![lines as f32]),
                ("uHeight", vec![height as f32]),
                ("uIntensity", vec![intensity as f32]),
            ]
        >
            {children.map(|children| children())}
        </BackgroundCanvas>
    }
}
