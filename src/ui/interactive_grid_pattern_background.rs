//! A square grid whose cells light under the pointer and fade behind it, so
//! moving across the box leaves a trail; a press sends a ring of lit cells
//! outward. It is a GLSL scene on Background Canvas, drawn only while it's on
//! screen; with reduced motion it holds one still frame.

use super::background_canvas::{BackgroundCanvas, Fade, Simulation};
use leptos::prelude::*;

const SIMULATION: &str = r#"
uniform float uSize;
uniform float uDecay;
vec4 simulate(vec2 frag) {
  float size = max(uSize, 8.0);
  // Every cell loses a little each frame, and the one under the pointer is set to full.
  float lit = texture(uState, frag / uResolution).r * (1.0 - 0.04 * uDecay);
  if (uSeed > 0.5) lit = 0.0;
  vec2 cell = floor(frag / uPixelRatio / size);
  vec2 under = floor(uPointer.xy / uPixelRatio / size);
  if (uPointer.z > 0.5 && distance(cell, under) < 0.5) lit = 1.0;
  return vec4(lit, 0.0, 0.0, 1.0);
}
"#;

const SCENE: &str = r#"
uniform vec3 uColor;
uniform vec3 uLine;
uniform float uSize;
uniform float uIntensity;
vec4 scene(vec2 frag) {
  float size = max(uSize, 8.0);
  vec2 c = frag / uPixelRatio;
  vec2 cell = floor(c / size);
  vec2 f = fract(c / size);
  float edge = min(min(f.x, 1.0 - f.x), min(f.y, 1.0 - f.y)) * size;
  float line = 1.0 - smoothstep(0.25, 1.25, edge);
  // The cell's brightness, read from the simulation at the cell's middle.
  vec2 middle = (cell + 0.5) * size;
  float lit = texture(uState, middle * uPixelRatio / uResolution).r;
  // A press sends a ring through the cells around it.
  for (int i = 0; i < 4; i++) {
    vec4 press = uPulses[i];
    float d = (length(middle - press.xy / uPixelRatio) - press.z * 320.0) / size;
    lit += press.w * exp(-d * d) * exp(-press.z * 2.0) * 0.7;
  }
  return over(paint(uLine, line * 0.14), paint(uColor, min(lit, 1.0) * 0.8)) * uIntensity * uIntro;
}
"#;

#[component]
pub fn InteractiveGridPatternBackground(
    /// The color cells light up in, any CSS color.
    #[prop(optional, into)]
    color: Option<String>,
    /// The color of the grid's lines; they are drawn faintly.
    #[prop(optional, into)]
    line: Option<String>,
    /// The width of a cell, in pixels.
    #[prop(default = 40.0)]
    size: f64,
    /// How quickly the trail dies away: higher is quicker.
    #[prop(default = 1.0)]
    decay: f64,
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
                ("uColor", color.unwrap_or_else(|| "var(--primary)".to_string())),
                ("uLine", line.unwrap_or_else(|| "var(--foreground)".to_string())),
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
            name="interactive-grid-pattern-background"
            speed=speed
            still=2.0
            uniforms=vec![
                ("uSize", vec![size as f32]),
                ("uDecay", vec![decay as f32]),
                ("uIntensity", vec![intensity as f32]),
            ]
            simulation=Simulation { source: SIMULATION, scale: 0.25, steps: 1 }
        >
            {children.map(|children| children())}
        </BackgroundCanvas>
    }
}
