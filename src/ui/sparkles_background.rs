//! Four-pointed glints that flare up and die away all over the box, never twice
//! in the same place. It is a GLSL scene on Background Canvas, drawn only while
//! it's on screen; with reduced motion it holds one still frame.

use super::background_canvas::{BackgroundCanvas, Fade};
use leptos::prelude::*;

const COLORS: [&str; 3] = ["#ffffff", "#fde68a", "#a5b4fc"];

const SCENE: &str = r#"
uniform vec3 uColors[8];
uniform int uColorsCount;
uniform float uCount;
uniform float uSize;
uniform float uIntensity;
vec4 scene(vec2 frag) {
  float cell = 110.0 / sqrt(max(uCount, 0.1));
  vec2 p = centered(frag) / cell;
  vec2 base = floor(p);
  vec4 sum = vec4(0.0);
  int n = max(uColorsCount, 1);
  for (int j = -1; j <= 1; j++) {
    for (int i = -1; i <= 1; i++) {
      vec2 id = base + vec2(i, j);
      vec2 k = hash22(id + 3.0);
      // A cell holds one glint at a time; when it has faded, the next appears elsewhere in the cell.
      float clock = uTime * (0.25 + 0.3 * k.x) + k.y * 7.0;
      vec3 h = hash32(id + floor(clock) * 1.7);
      float life = fract(clock);
      float swell = sin(life * PI);
      swell *= swell;
      float r = uSize * (2.0 + 5.0 * h.z) * swell;
      if (r < 0.05) continue;
      vec2 d = rotate(life * 0.6) * ((p - id - 0.5 - (h.xy - 0.5) * 0.7) * cell);
      // A four-pointed star: two thin crossed blades and a small round core.
      float blades = exp(-abs(d.x) / (r * 0.12) - abs(d.y) / (r * 1.6)) + exp(-abs(d.y) / (r * 0.12) - abs(d.x) / (r * 1.6));
      float amount = (blades + exp(-dot(d, d) / (r * r * 0.12))) * swell;
      sum += vec4(uColors[int(h.z * 97.0) % n] * amount, amount);
    }
  }
  vec3 color = sum.a > 0.0 ? sum.rgb / sum.a : vec3(0.0);
  // A little more light around the pointer.
  float away = length(frag - uPointer.xy) / (uPixelRatio * 120.0);
  float lift = 1.0 + uPointer.z * exp(-away * away);
  return glow(mix(color, vec3(1.0), clamp(sum.a - 0.6, 0.0, 0.7)), sum.a * lift * uIntensity * uIntro);
}
"#;

#[component]
pub fn SparklesBackground(
    /// Two to eight CSS colors the sparkles take.
    #[prop(optional)]
    colors: Vec<&'static str>,
    /// How many sparkles there are: 2 packs twice as many in.
    #[prop(default = 1.0)]
    count: f64,
    /// The sparkles' size.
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
            name="sparkles-background"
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
