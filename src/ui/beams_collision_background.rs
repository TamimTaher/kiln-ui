//! Thin beams drop from the top of the box and burst into sparks where they
//! land on its bottom edge. It is a GLSL scene on Background Canvas, drawn only
//! while it's on screen; with reduced motion it holds one still frame.

use super::background_canvas::{BackgroundCanvas, Fade};
use leptos::prelude::*;

const COLORS: [&str; 3] = ["#6366f1", "#a855f7", "#22d3ee"];

const SCENE: &str = r#"
uniform vec3 uColors[8];
uniform int uColorsCount;
uniform float uCount;
uniform float uIntensity;
vec4 scene(vec2 frag) {
  // CSS pixels from the bottom left.
  vec2 c = frag / uPixelRatio;
  vec2 size = uResolution / uPixelRatio;
  float count = clamp(floor(uCount + 0.5), 1.0, 16.0);
  vec3 light = vec3(0.0);
  for (int i = 0; i < 16; i++) {
    float fi = float(i);
    if (fi >= count) break;
    vec2 r = hash22(vec2(fi, 3.0));
    float x = (fi + 0.2 + 0.6 * r.x) / count * size.x;
    float t = uTime / (3.0 + 4.0 * r.y) + r.x * 7.0;
    float turn = floor(t);
    float k = fract(t);
    vec3 color = ramp(uColors, uColorsCount, hash21(vec2(fi, turn)));
    float side = c.x - x;
    if (k < 0.7) {
      // The fall: a head that speeds up, and a tail that fades behind it.
      float fall = k / 0.7;
      float tail = 60.0 + 80.0 * r.y;
      float above = c.y - mix(size.y + tail, 0.0, fall * fall);
      float streak = step(0.0, above) * exp(-above / tail * 3.0);
      light += color * streak * (exp(-side * side / 1.5) + 0.2 * exp(-abs(side) / 6.0));
    } else {
      // The landing: a flash, and sparks that arc up and drop back.
      float b = (k - 0.7) / 0.3;
      float burst = exp(-(side * side + c.y * c.y) / 900.0) * exp(-b * 8.0);
      for (int j = 0; j < 8; j++) {
        vec2 h = hash22(vec2(fi * 13.0 + float(j), turn));
        float angle = PI * (0.1 + 0.8 * h.x);
        vec2 at = vec2(x, 0.0) + vec2(cos(angle), sin(angle)) * (60.0 + 110.0 * h.y) * b - vec2(0.0, 120.0 * b * b);
        vec2 d = c - at;
        burst += exp(-dot(d, d) / 3.0) * (1.0 - b);
      }
      light += color * burst;
    }
  }
  float amount = max(light.r, max(light.g, light.b));
  return glow(light / max(amount, 0.0001), amount * uIntensity * uIntro);
}
"#;

#[component]
pub fn BeamsCollisionBackground(
    /// Two to eight CSS colors the beams pick from.
    #[prop(optional)]
    colors: Vec<&'static str>,
    /// How many beams there are, from 1 to 16.
    #[prop(default = 8.0)]
    count: f64,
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
            name="beams-collision-background"
            speed=speed
            still=3.0
            uniforms=vec![
                ("uCount", vec![count as f32]),
                ("uIntensity", vec![intensity as f32]),
            ]
        >
            {children.map(|children| children())}
        </BackgroundCanvas>
    }
}
