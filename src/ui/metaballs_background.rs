//! Blobs that drift, touch and merge into one another like drops of oil, with
//! the pointer as one more. It is a GLSL scene on Background Canvas, drawn only
//! while it's on screen; with reduced motion it holds one still frame.

use super::background_canvas::{BackgroundCanvas, Fade};
use leptos::prelude::*;

const COLORS: [&str; 3] = ["#22d3ee", "#6366f1", "#d946ef"];

const SCENE: &str = r#"
uniform vec3 uColors[8];
uniform int uColorsCount;
uniform float uCount;
uniform float uSize;
uniform float uIntensity;
vec4 scene(vec2 frag) {
  float side = min(uResolution.x, uResolution.y);
  vec2 box = uResolution / side;
  vec2 p = fitted(frag);
  float field = 0.0;
  float tone = 0.0;
  for (int i = 0; i < 12; i++) {
    float fi = float(i);
    if (fi >= uCount) break;
    vec2 at = 0.4 * box * vec2(sin(uTime * (0.23 + 0.05 * fi) + fi * 1.9), cos(uTime * (0.19 + 0.04 * fi) + fi * 2.7));
    float r = uSize * (0.07 + 0.05 * fract(fi * 0.618));
    vec2 d = p - at;
    float w = r * r / max(dot(d, d), 1e-5);
    field += w;
    tone += w * fi;
  }
  // The pointer is one more ball.
  vec2 to = p - (uPointer.xy - 0.5 * uResolution) / side;
  field += uPointer.z * uSize * uSize * 0.008 / max(dot(to, to), 1e-5);
  // Where the summed pull passes 1 is inside: balls merge where they near each other.
  float edge = fwidth(field) * 1.5;
  float inside = smoothstep(1.0 - edge, 1.0 + edge, field);
  float core = smoothstep(1.0, 3.0, field);
  vec3 color = ramp(uColors, uColorsCount, tone / max(field, 1e-4) / max(uCount - 1.0, 1.0));
  color = mix(color, vec3(1.0), core * 0.25);
  float halo = smoothstep(0.35, 1.0, field) * 0.25;
  return paint(color, max(inside, halo * (1.0 - inside)) * uIntensity * uIntro);
}
"#;

#[component]
pub fn MetaballsBackground(
    /// Two to eight CSS colors the scene runs through.
    #[prop(optional)]
    colors: Vec<&'static str>,
    /// How many balls drift, from 1 to 12.
    #[prop(default = 7.0)]
    count: f64,
    /// The balls' size.
    #[prop(default = 1.0)]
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
    let colors = if colors.is_empty() { COLORS.to_vec() } else { colors };
    view! {
        <BackgroundCanvas
            class=class
            colors=vec![
            ]
            fade=fade
            grain=grain
            interactive=interactive
            opacity=opacity
            palettes=vec![
                ("uColors", colors.iter().map(|color| color.to_string()).collect()),
            ]
            paused=paused
            quality=quality
            scene=SCENE
            name="metaballs-background"
            speed=speed
            still=5.0
            uniforms=vec![
                ("uCount", vec![count as f32]),
                ("uSize", vec![size as f32]),
                ("uIntensity", vec![intensity as f32]),
            ]
        >
            {children.map(|children| children())}
        </BackgroundCanvas>
    }
}
