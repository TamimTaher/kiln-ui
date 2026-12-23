//! A circuit board: traces that run from tile to tile at right angles and
//! diagonals, vias where they meet, and pulses of signal passing along them. It
//! is a GLSL scene on Background Canvas, drawn only while it's on screen; with
//! reduced motion it holds one still frame.

use super::background_canvas::{BackgroundCanvas, Fade};
use leptos::prelude::*;


const SCENE: &str = r#"
float segment(vec2 p, vec2 a, vec2 b) {
  vec2 pa = p - a, ba = b - a;
  return length(pa - ba * clamp(dot(pa, ba) / dot(ba, ba), 0.0, 1.0));
}
uniform vec3 uColor;
uniform vec3 uSignal;
uniform float uSize;
uniform float uIntensity;
vec4 scene(vec2 frag) {
  float size = max(uSize, 12.0);
  vec2 g = centered(frag) / size;
  vec2 cell = floor(g);
  vec2 f = fract(g);
  float kind = hash21(cell);
  float d;
  if (kind < 0.6) {
    // Two diagonal runs, each joining the middles of two neighboring sides.
    if (kind < 0.3) f.x = 1.0 - f.x;
    d = min(segment(f, vec2(0.0, 0.5), vec2(0.5, 1.0)), segment(f, vec2(0.5, 0.0), vec2(1.0, 0.5)));
  } else if (kind < 0.8) {
    // Straight over, both ways.
    d = min(abs(f.x - 0.5), abs(f.y - 0.5));
  } else {
    // Four stubs that end at a via.
    float r = length(f - 0.5);
    d = min(max(min(abs(f.x - 0.5), abs(f.y - 0.5)), 0.2 - r), abs(r - 0.16) - 0.03);
  }
  float line = 1.0 - smoothstep(0.5, 1.75, d * size);
  float pulse = pow(0.5 + 0.5 * sin(dot(g, vec2(0.8, 1.1)) - uTime * 1.6 + 2.0 * snoise(cell * 0.1)), 14.0);
  vec2 away = (frag - uPointer.xy) / (uPixelRatio * 130.0);
  float near = uPointer.z * exp(-dot(away, away));
  return over(glow(uSignal, line * (pulse + near * 0.6)), paint(uColor, line * 0.55)) * uIntensity * uIntro;
}
"#;

#[component]
pub fn CircuitBackground(
    /// The traces' color, any CSS color.
    #[prop(optional, into)]
    color: Option<String>,
    /// The color of the pulses that pass along them.
    #[prop(optional, into)]
    signal: Option<String>,
    /// The width of a tile, in pixels.
    #[prop(default = 44.0)]
    size: f64,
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
                ("uColor", color.unwrap_or_else(|| "#0f766e".to_string())),
                ("uSignal", signal.unwrap_or_else(|| "#5eead4".to_string())),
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
            name="circuit-background"
            speed=speed
            still=3.0
            uniforms=vec![
                ("uSize", vec![size as f32]),
                ("uIntensity", vec![intensity as f32]),
            ]
        >
            {children.map(|children| children())}
        </BackgroundCanvas>
    }
}
