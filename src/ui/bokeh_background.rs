//! Large soft discs of light, out of focus, drifting and breathing like city
//! lights behind a rain-wet window. It is a GLSL scene on Background Canvas,
//! drawn only while it's on screen; with reduced motion it holds one still
//! frame.

use super::background_canvas::{BackgroundCanvas, Fade};
use leptos::prelude::*;

const COLORS: [&str; 4] = ["#fbbf24", "#fb7185", "#a78bfa", "#38bdf8"];

const SCENE: &str = r#"
uniform vec3 uColors[8];
uniform int uColorsCount;
uniform float uCount;
uniform float uSize;
uniform float uIntensity;
// One layer of discs, p in cells: each cell holds one, and a disc can reach into its neighbors.
vec4 discs(vec2 p, float seed, float blur) {
  vec4 sum = vec4(0.0);
  vec2 base = floor(p);
  for (int j = -1; j <= 1; j++) {
    for (int i = -1; i <= 1; i++) {
      vec2 id = base + vec2(i, j);
      vec3 h = hash32(id + seed);
      vec2 at = id + 0.5 + (h.xy - 0.5) * 0.8 + 0.12 * vec2(sin(uTime * 0.2 + h.z * TAU), cos(uTime * 0.17 + h.x * TAU));
      float r = uSize * (0.16 + 0.24 * h.z);
      float d = length(p - at);
      // A light out of focus is flat inside, with a slightly brighter rim.
      float disc = smoothstep(r, r - blur, d);
      float rim = smoothstep(r - blur * 3.0, r - blur, d) * disc;
      float beat = 0.55 + 0.45 * sin(uTime * (0.3 + h.x * 0.5) + h.y * TAU);
      float amount = disc * (0.22 + 0.25 * rim) * beat;
      sum += vec4(loopRamp(uColors, uColorsCount, h.z * 3.7 + h.x) * amount, amount);
    }
  }
  return sum;
}
vec4 scene(vec2 frag) {
  vec2 lean = (uPointer.xy / uResolution - 0.5) * uPointer.z;
  vec2 c = centered(frag);
  float cell = 240.0 / sqrt(max(uCount, 0.1));
  vec4 far = discs((c - lean * 20.0) / (cell * 0.7) + 7.3 + vec2(uTime * 0.01, 0.0), 11.0, 0.08);
  vec4 near = discs((c - lean * 60.0) / cell - vec2(uTime * 0.015, 0.0), 47.0, 0.05);
  vec4 sum = far * 0.6 + near;
  vec3 color = sum.a > 0.0 ? sum.rgb / sum.a : vec3(0.0);
  return glow(color, sum.a * uIntensity * uIntro);
}
"#;

#[component]
pub fn BokehBackground(
    /// Two to eight CSS colors the lights take.
    #[prop(optional)]
    colors: Vec<&'static str>,
    /// How many discs there are: 2 packs twice as many in.
    #[prop(default = 1.0)]
    count: f64,
    /// The discs' size.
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
            name="bokeh-background"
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
