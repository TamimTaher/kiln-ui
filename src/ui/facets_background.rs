//! A sheet of flat triangles, each lit by how it tilts, shifting slowly like a
//! cut gem turned in the light. It is a GLSL scene on Background Canvas, drawn
//! only while it's on screen; with reduced motion it holds one still frame.

use super::background_canvas::{BackgroundCanvas, Fade};
use leptos::prelude::*;

const COLORS: [&str; 4] = ["#1e1b4b", "#4338ca", "#818cf8", "#e0e7ff"];

const SCENE: &str = r#"
uniform vec3 uColors[8];
uniform int uColorsCount;
uniform float uSize;
uniform float uIntensity;
float heightAt(vec2 corner) { return snoise(corner * 0.31 + uTime * 0.05); }
vec4 scene(vec2 frag) {
  vec2 c = centered(frag) / max(uSize, 8.0);
  // A mesh of triangles: a grid of leaning squares, each cut in two.
  vec2 s = vec2(c.x - c.y * 0.57735, c.y * 1.1547);
  vec2 cell = floor(s);
  vec2 f = fract(s);
  float upper = step(1.0, f.x + f.y);
  float a = heightAt(cell + upper);
  float b = heightAt(cell + vec2(1.0, 0.0));
  float d = heightAt(cell + vec2(0.0, 1.0));
  // The triangle is flat, so it has one slope, and so one shade.
  vec2 slope = mix(vec2(b - a, d - a), vec2(a - d, a - b), upper);
  vec2 lean = (uPointer.xy / uResolution - 0.5) * uPointer.z;
  vec3 sun = normalize(vec3(-0.5 + lean.x * 1.5, 0.6 + lean.y * 1.5, 0.6));
  float shade = clamp(0.5 + (dot(normalize(vec3(-slope, 0.7)), sun) - 0.6) * 1.2, 0.0, 1.0);
  return paint(ramp(uColors, uColorsCount, shade), uIntensity * uIntro);
}
"#;

#[component]
pub fn FacetsBackground(
    /// Two to eight CSS colors, from facets in shade to facets in light.
    #[prop(optional)]
    colors: Vec<&'static str>,
    /// The width of a triangle, in pixels.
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
            name="facets-background"
            speed=speed
            still=5.0
            uniforms=vec![
                ("uSize", vec![size as f32]),
                ("uIntensity", vec![intensity as f32]),
            ]
        >
            {children.map(|children| children())}
        </BackgroundCanvas>
    }
}
