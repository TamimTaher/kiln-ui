//! Dye in moving water: color wells up from slow springs, is carried and folded
//! by the current, and follows the pointer when you stir. It is a GLSL scene on
//! Background Canvas, drawn only while it's on screen; with reduced motion it
//! holds one still frame.

use super::background_canvas::{BackgroundCanvas, Fade, Simulation};
use leptos::prelude::*;

const COLORS: [&str; 4] = ["#f43f5e", "#f59e0b", "#22d3ee", "#8b5cf6"];
const SIMULATION: &str = r#"
uniform vec3 uColors[8];
uniform int uColorsCount;
// A slow swirling current: the curl of a noise field, so the water never piles up.
vec2 current(vec2 p, float t) {
  float e = 0.05;
  return vec2(snoise(p + vec2(0.0, e) + t) - snoise(p - vec2(0.0, e) + t), snoise(p - vec2(e, 0.0) + t) - snoise(p + vec2(e, 0.0) + t)) / (2.0 * e);
}
vec4 simulate(vec2 frag) {
  float side = min(uResolution.x, uResolution.y);
  vec2 box = uResolution / side;
  vec2 uv = frag / uResolution;
  vec2 p = (frag - 0.5 * uResolution) / side;
  vec2 flow = current(p * 1.5, uTime * 0.05) * 0.0012;
  // The pointer drags the dye near it along.
  vec2 away = (frag - uPointer.xy) / (uPixelRatio * 90.0);
  float near = uPointer.z * exp(-dot(away, away));
  flow += near * uPointerMove * uPixelRatio / uResolution / 60.0;
  // Last frame's dye, moved a step along the current and faded a little.
  vec4 dye = texture(uState, uv - flow) * 0.994;
  if (uSeed > 0.5) dye = vec4(0.0);
  int n = max(uColorsCount, 1);
  // New dye wells up at a few wandering springs.
  for (int i = 0; i < 4; i++) {
    float fi = float(i);
    vec2 at = 0.34 * box * vec2(sin(uTime * (0.21 + 0.07 * fi) + fi * 2.0), cos(uTime * (0.17 + 0.05 * fi) + fi * 4.0));
    vec2 d = p - at;
    dye.rgb += uColors[i % n] * exp(-dot(d, d) * 700.0) * 0.05;
  }
  // And a moving pointer leaves a trace of the first color.
  dye.rgb += uColors[0] * near * 0.08 * min(length(uPointerMove) / 300.0, 1.0);
  return clamp(dye, 0.0, 1.0);
}
"#;

const SCENE: &str = r#"
uniform vec3 uColors[8];
uniform int uColorsCount;
uniform float uIntensity;
vec4 scene(vec2 frag) {
  vec4 dye = texture(uState, uvOf(frag));
  float amount = max(dye.r, max(dye.g, dye.b));
  vec3 color = amount > 0.0 ? dye.rgb / amount : vec3(0.0);
  return paint(color, smoothstep(0.0, 0.6, amount) * uIntensity * uIntro);
}
"#;

#[component]
pub fn FluidBackground(
    /// Two to eight CSS colors of dye, one for each spring in turn.
    #[prop(optional)]
    colors: Vec<&'static str>,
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
            name="fluid-background"
            speed=speed
            still=5.0
            uniforms=vec![
                ("uIntensity", vec![intensity as f32]),
            ]
            simulation=Simulation { source: SIMULATION, scale: 0.5, steps: 1 }
        >
            {children.map(|children| children())}
        </BackgroundCanvas>
    }
}
