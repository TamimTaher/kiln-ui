//! Circles, squares, triangles and plus signs in outline, scattered over the
//! box, each turning and bobbing in its own time. It is a GLSL scene on
//! Background Canvas, drawn only while it's on screen; with reduced motion it
//! holds one still frame.

use super::background_canvas::{BackgroundCanvas, Fade};
use leptos::prelude::*;

const COLORS: [&str; 4] = ["#6366f1", "#ec4899", "#f59e0b", "#22d3ee"];

const SCENE: &str = r#"
uniform vec3 uColors[8];
uniform int uColorsCount;
uniform float uSize;
uniform float uIntensity;
// How far a point is from a shape about one unit across: negative inside.
float shapeAt(vec2 q, float kind) {
  if (kind < 0.25) return length(q) - 0.85;
  if (kind < 0.5) {
    vec2 d = abs(q) - 0.72;
    return length(max(d, 0.0)) + min(max(d.x, d.y), 0.0);
  }
  if (kind < 0.75) {
    const float k = 1.7320508;
    q.x = abs(q.x) - 0.85;
    q.y = q.y + 0.85 / k;
    if (q.x + k * q.y > 0.0) q = vec2(q.x - k * q.y, -k * q.x - q.y) / 2.0;
    q.x -= clamp(q.x, -1.7, 0.0);
    return -length(q) * sign(q.y);
  }
  q = abs(q);
  q = q.y > q.x ? q.yx : q.xy;
  vec2 d = q - vec2(0.9, 0.28);
  float k = max(d.y, d.x);
  vec2 w = k > 0.0 ? d : vec2(0.28 - q.x, -k);
  return sign(k) * length(max(w, 0.0));
}
vec4 scene(vec2 frag) {
  float size = max(uSize, 24.0);
  vec2 g = centered(frag) / size;
  vec2 cell = floor(g);
  vec3 h = hash32(cell);
  float t = uTime + h.z * TAU;
  vec2 at = (h.xy - 0.5) * 0.3 + vec2(0.0, 0.05 * sin(t * 0.7));
  float radius = 0.2 * (0.7 + 0.6 * h.z);
  vec2 q = rotate(uTime * (h.x - 0.5) * 0.8 + h.y * TAU) * (fract(g) - 0.5 - at) / radius;
  float d = shapeAt(q, hash21(cell + 7.0)) * radius * size;
  float amount = (1.0 - smoothstep(0.75, 2.0, abs(d))) + smoothstep(0.0, -1.0, d) * 0.12;
  int n = max(uColorsCount, 1);
  // One cell in four is left empty.
  return paint(uColors[int(h.z * float(n)) % n], amount * step(hash21(cell + 13.0), 0.75) * uIntensity * uIntro);
}
"#;

#[component]
pub fn ShapesBackground(
    /// Two to eight CSS colors the shapes pick from.
    #[prop(optional)]
    colors: Vec<&'static str>,
    /// The width of the cell each shape lives in, in pixels.
    #[prop(default = 110.0)]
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
            name="shapes-background"
            speed=speed
            still=2.0
            uniforms=vec![
                ("uSize", vec![size as f32]),
                ("uIntensity", vec![intensity as f32]),
            ]
        >
            {children.map(|children| children())}
        </BackgroundCanvas>
    }
}
