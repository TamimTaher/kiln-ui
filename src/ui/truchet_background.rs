//! Square tiles, each carrying two quarter-circle arcs, laid at random so the
//! arcs join into loops and wandering paths. It is a GLSL scene on Background
//! Canvas, drawn only while it's on screen; with reduced motion it holds one
//! still frame.

use super::background_canvas::{BackgroundCanvas, Fade};
use leptos::prelude::*;

const COLORS: [&str; 2] = ["#6366f1", "#22d3ee"];

const SCENE: &str = r#"
uniform vec3 uColors[8];
uniform int uColorsCount;
uniform float uSize;
uniform float uThickness;
uniform float uIntensity;
vec4 scene(vec2 frag) {
  float size = max(uSize, 8.0);
  vec2 g = centered(frag) / size;
  vec2 cell = floor(g);
  vec2 f = fract(g);
  // Three tiles in ten turn over now and then; their arcs dim as they do.
  float lively = step(0.7, hash21(cell + 2.0));
  float t = uTime * 0.2 + hash21(cell + 5.0) * 8.0;
  float show = mix(1.0, smoothstep(0.0, 0.1, fract(t)) * smoothstep(1.0, 0.9, fract(t)), lively);
  if (hash21(cell + floor(t) * lively * 0.61) > 0.5) f.x = 1.0 - f.x;
  float d = min(abs(length(f) - 0.5), abs(length(f - 1.0) - 0.5)) * size;
  float line = 1.0 - smoothstep(uThickness * 0.5 - 0.75, uThickness * 0.5 + 0.75, d);
  vec3 color = ramp(uColors, uColorsCount, 0.5 + 0.5 * snoise(g * 0.12 + uTime * 0.03));
  return paint(color, line * show * 0.8 * uIntensity * uIntro);
}
"#;

#[component]
pub fn TruchetBackground(
    /// Two to eight CSS colors that drift across the pattern.
    #[prop(optional)]
    colors: Vec<&'static str>,
    /// The width of a tile, in pixels.
    #[prop(default = 40.0)]
    size: f64,
    /// How thick the arcs are, in pixels.
    #[prop(default = 2.0)]
    thickness: f64,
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
            name="truchet-background"
            speed=speed
            still=2.0
            uniforms=vec![
                ("uSize", vec![size as f32]),
                ("uThickness", vec![thickness as f32]),
                ("uIntensity", vec![intensity as f32]),
            ]
        >
            {children.map(|children| children())}
        </BackgroundCanvas>
    }
}
