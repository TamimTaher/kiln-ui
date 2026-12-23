//! Drifting points joined by fine lines wherever two come near, a web that
//! keeps redrawing itself, with the pointer as one more point. It is a GLSL
//! scene on Background Canvas, drawn only while it's on screen; with reduced
//! motion it holds one still frame.

use super::background_canvas::{BackgroundCanvas, Fade};
use leptos::prelude::*;


const SCENE: &str = r#"
uniform vec3 uColor;
uniform float uCount;
uniform float uReach;
uniform float uIntensity;
// Where the point of a cell is: near the cell's middle, on a slow loop of its own.
vec2 pointOf(vec2 id) {
  vec2 h = hash22(id);
  return id + 0.5 + 0.35 * vec2(sin(uTime * (0.2 + 0.2 * h.x) + h.y * TAU), cos(uTime * (0.17 + 0.2 * h.y) + h.x * TAU));
}
// How far p is from the line between a and b.
float segment(vec2 p, vec2 a, vec2 b) {
  vec2 ab = b - a;
  float t = clamp(dot(p - a, ab) / max(dot(ab, ab), 1e-6), 0.0, 1.0);
  return length(p - a - ab * t);
}
vec4 scene(vec2 frag) {
  float cell = 130.0 / sqrt(max(uCount, 0.1));
  vec2 p = centered(frag) / cell;
  vec2 base = floor(p);
  float px = 1.0 / cell;
  // The nine points around this pixel: every line that can cross it joins two of them.
  vec2 pts[9];
  for (int j = 0; j < 3; j++) {
    for (int i = 0; i < 3; i++) {
      pts[j * 3 + i] = pointOf(base + vec2(i - 1, j - 1));
    }
  }
  float reach = min(uReach, 1.3);
  float dots = 0.0;
  float lines = 0.0;
  for (int i = 0; i < 9; i++) {
    float d = length(p - pts[i]);
    dots += smoothstep(2.6 * px, 1.2 * px, d) + 0.2 * exp(-d * d / (px * px * 60.0));
    for (int j = i + 1; j < 9; j++) {
      // Two points are joined while they are near, by a line that thins as they part.
      float near = smoothstep(reach, reach * 0.5, length(pts[i] - pts[j]));
      if (near <= 0.0) continue;
      lines += smoothstep(1.3 * px, 0.3 * px, segment(p, pts[i], pts[j])) * near;
    }
  }
  // The pointer is a point too: it joins the ones around it.
  vec2 m = (uPointer.xy - 0.5 * uResolution) / uPixelRatio / cell;
  for (int i = 0; i < 9; i++) {
    float near = smoothstep(reach * 1.2, reach * 0.6, length(pts[i] - m)) * uPointer.z;
    lines += smoothstep(1.3 * px, 0.3 * px, segment(p, pts[i], m)) * near;
  }
  return glow(uColor, (min(dots, 1.0) + min(lines, 1.0) * 0.45) * uIntensity * uIntro);
}
"#;

#[component]
pub fn ConstellationBackground(
    /// The points' and lines' color, any CSS color.
    #[prop(optional, into)]
    color: Option<String>,
    /// How many points there are: 2 packs twice as many in.
    #[prop(default = 1.0)]
    count: f64,
    /// How near two points must be to be joined, in cells, up to 1.3.
    #[prop(default = 0.95)]
    reach: f64,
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
            name="constellation-background"
            speed=speed
            still=5.0
            uniforms=vec![
                ("uCount", vec![count as f32]),
                ("uReach", vec![reach as f32]),
                ("uIntensity", vec![intensity as f32]),
            ]
        >
            {children.map(|children| children())}
        </BackgroundCanvas>
    }
}
