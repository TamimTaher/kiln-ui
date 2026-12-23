//! A field of dots laid out like a tilted sheet, lifted and dropped by waves
//! that travel through it, with a swell under the pointer. It is a GLSL scene
//! on Background Canvas, drawn only while it's on screen; with reduced motion
//! it holds one still frame.

use super::background_canvas::{BackgroundCanvas, Fade};
use leptos::prelude::*;


const SCENE: &str = r#"
uniform vec3 uColor;
uniform float uSpacing;
uniform float uAmplitude;
uniform float uIntensity;
vec4 scene(vec2 frag) {
  vec2 c = centered(frag);
  // Rows are closer together than columns, as if the grid lay back at an angle.
  vec2 cell = vec2(uSpacing, uSpacing * 0.55);
  vec2 base = floor(c / cell);
  vec2 m = (uPointer.xy - 0.5 * uResolution) / uPixelRatio;
  float dots = 0.0;
  // A lifted dot can sit two rows above its own, so those rows are looked at too.
  for (int j = -2; j <= 2; j++) {
    for (int i = -1; i <= 1; i++) {
      vec2 id = base + vec2(i, j);
      vec2 home = (id + 0.5) * cell;
      vec2 to = home - m;
      float h = sin(id.x * 0.35 + uTime * 1.2) * 0.5 + sin(id.y * 0.5 - uTime * 0.9 + id.x * 0.15) * 0.35 + uPointer.z * exp(-dot(to, to) / 16000.0);
      float d = length(c - home - vec2(0.0, h * min(uAmplitude, 1.0) * uSpacing * 0.9));
      float r = (1.0 + 0.9 * h) * uSpacing * 0.07 + 0.6;
      dots += smoothstep(r + 0.8, r - 0.5, d) * (0.35 + 0.65 * smoothstep(-0.8, 0.9, h));
    }
  }
  return glow(uColor, min(dots, 1.0) * uIntensity * uIntro);
}
"#;

#[component]
pub fn WaveGridBackground(
    /// The dots' color, any CSS color.
    #[prop(optional, into)]
    color: Option<String>,
    /// The distance between two dots, in pixels.
    #[prop(default = 26.0)]
    spacing: f64,
    /// How high the waves lift the dots, up to 1.
    #[prop(default = 1.0)]
    amplitude: f64,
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
            name="wave-grid-background"
            speed=speed
            still=5.0
            uniforms=vec![
                ("uSpacing", vec![spacing as f32]),
                ("uAmplitude", vec![amplitude as f32]),
                ("uIntensity", vec![intensity as f32]),
            ]
        >
            {children.map(|children| children())}
        </BackgroundCanvas>
    }
}
