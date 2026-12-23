//! A bundle of hairlines that fans out across the box, each drawing itself from
//! one side to the other, resting, and letting go. It is a GLSL scene on
//! Background Canvas, drawn only while it's on screen; with reduced motion it
//! holds one still frame.

use super::background_canvas::{BackgroundCanvas, Fade};
use leptos::prelude::*;


const SCENE: &str = r#"
uniform vec3 uColor;
uniform float uCount;
uniform float uSpread;
uniform float uIntensity;
vec4 scene(vec2 frag) {
  float side = min(uResolution.x, uResolution.y);
  vec2 box = uResolution / side;
  vec2 p = fitted(frag);
  float x = p.x / box.x + 0.5;
  float px = uPixelRatio / side;
  float lines = 0.0;
  for (int i = 0; i < 28; i++) {
    float fi = float(i);
    if (fi >= uCount) break;
    float k = fi / max(uCount - 1.0, 1.0) - 0.5;
    // The bundle is tight at one edge and opens toward the other; each curve bends its own way a little.
    float y = k * uSpread * box.y * (0.15 + 0.85 * x * x) + 0.1 * x * sin(x * 3.0 + fi * 0.4 + uTime * 0.1) + 0.08 * box.y * (x - 0.5) * sin(fi * 1.7);
    float hair = smoothstep(1.2 * px, 0.2 * px, abs(p.y - y));
    // It draws itself from one edge to the other, rests, then lets go from where it began.
    float beat = fract(uTime * (0.07 + 0.03 * fract(fi * 0.618)) + fi * 0.37);
    float head = smoothstep(0.0, 0.45, beat) * 1.2;
    float tail = smoothstep(0.55, 1.0, beat) * 1.2;
    float drawn = smoothstep(head, head - 0.1, x) * smoothstep(tail - 0.1, tail, x);
    lines += hair * (0.12 + 0.88 * drawn);
  }
  return glow(uColor, min(lines, 1.5) * uIntensity * uIntro);
}
"#;

#[component]
pub fn PathsBackground(
    /// The lines' color, any CSS color.
    #[prop(optional, into)]
    color: Option<String>,
    /// How many curves there are, up to 28.
    #[prop(default = 22.0)]
    count: f64,
    /// How far the bundle opens across the box.
    #[prop(default = 1.0)]
    spread: f64,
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
            name="paths-background"
            speed=speed
            still=3.0
            uniforms=vec![
                ("uCount", vec![count as f32]),
                ("uSpread", vec![spread as f32]),
                ("uIntensity", vec![intensity as f32]),
            ]
        >
            {children.map(|children| children())}
        </BackgroundCanvas>
    }
}
