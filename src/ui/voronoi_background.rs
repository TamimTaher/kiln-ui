//! The box divided into cells, each the ground nearest to one drifting point,
//! like cracked mud, soap film or a giraffe's coat. It is a GLSL scene on
//! Background Canvas, drawn only while it's on screen; with reduced motion it
//! holds one still frame.

use super::background_canvas::{BackgroundCanvas, Fade};
use leptos::prelude::*;

const COLORS: [&str; 4] = ["#0c4a6e", "#0369a1", "#0ea5e9", "#7dd3fc"];

const SCENE: &str = r#"
uniform vec3 uColors[8];
uniform int uColorsCount;
uniform float uSize;
uniform float uIntensity;
// Where the point that belongs to a grid square is, inside that square.
vec2 pointIn(vec2 square) { return 0.5 + 0.38 * sin(uTime * 0.5 + TAU * hash22(square)); }
vec4 scene(vec2 frag) {
  float size = max(uSize, 16.0);
  vec2 g = centered(frag) / size;
  vec2 square = floor(g);
  vec2 f = fract(g);
  // First the nearest point, then how far the nearest wall is: a wall lies halfway to each other point.
  vec2 owner = vec2(0.0);
  vec2 toOwner = vec2(0.0);
  float best = 8.0;
  for (int j = -1; j <= 1; j++) {
    for (int i = -1; i <= 1; i++) {
      vec2 o = vec2(float(i), float(j));
      vec2 r = o + pointIn(square + o) - f;
      float d = dot(r, r);
      if (d < best) { best = d; toOwner = r; owner = square + o; }
    }
  }
  float wall = 8.0;
  for (int j = -2; j <= 2; j++) {
    for (int i = -2; i <= 2; i++) {
      vec2 o = vec2(float(i), float(j));
      vec2 r = o + pointIn(square + o) - f;
      vec2 gap = r - toOwner;
      if (dot(gap, gap) > 0.00001) wall = min(wall, dot(0.5 * (toOwner + r), normalize(gap)));
    }
  }
  float line = 1.0 - smoothstep(0.5, 2.0, wall * size);
  vec3 color = ramp(uColors, uColorsCount, hash21(owner + 3.0));
  vec2 away = (frag - uPointer.xy) / (uPixelRatio * 150.0);
  float fill = 0.25 + 0.3 * hash21(owner) + uPointer.z * exp(-dot(away, away)) * 0.3;
  return over(paint(mixColor(color, vec3(1.0), 0.5), line * 0.8), paint(color, fill)) * uIntensity * uIntro;
}
"#;

#[component]
pub fn VoronoiBackground(
    /// Two to eight CSS colors the cells pick from.
    #[prop(optional)]
    colors: Vec<&'static str>,
    /// The typical width of a cell, in pixels.
    #[prop(default = 90.0)]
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
            name="voronoi-background"
            speed=speed
            still=4.0
            uniforms=vec![
                ("uSize", vec![size as f32]),
                ("uIntensity", vec![intensity as f32]),
            ]
        >
            {children.map(|children| children())}
        </BackgroundCanvas>
    }
}
