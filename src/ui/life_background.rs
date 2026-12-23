//! Conway's Game of Life: a grid of cells that live, die and are born by three
//! rules, throwing up gliders, blinkers and slow explosions. It is a GLSL scene
//! on Background Canvas, drawn only while it's on screen; with reduced motion
//! it holds one still frame.

use super::background_canvas::{BackgroundCanvas, Fade, Simulation};
use leptos::prelude::*;

const SIMULATION: &str = r#"
uniform float uRate;
float aliveAt(vec2 cell) { return step(0.5, texture(uState, (cell + 0.5) / uResolution).r); }
// r: alive. g: frames waited since the last step. b: the fading mark. a: steps since colonies were last sown.
vec4 simulate(vec2 frag) {
  vec2 cell = floor(frag);
  vec4 last = texture(uState, (cell + 0.5) / uResolution);
  if (uSeed > 0.5) {
    // The start: colonies, a third of their cells alive.
    return vec4(step(0.65, hash21(cell)) * step(0.5, vnoise(cell / 9.0 + 3.0)), 0.0, 0.0, 0.0);
  }
  vec2 away = (frag - uPointer.xy) / (uPixelRatio * 40.0);
  bool stirred = uPointer.z > 0.5 && dot(away, away) < 1.0 && length(uPointerMove) > 20.0 && hash21(cell + uTime) > 0.6;
  // ponytail: steps are counted in frames, so a 120 Hz screen runs twice as fast; count in seconds if that matters.
  float waited = floor(last.g * 255.0 + 0.5) + 1.0;
  if (waited < max(floor(60.0 / max(uRate, 0.5) + 0.5), 1.0)) return vec4(stirred ? 1.0 : last.r, waited / 255.0, last.b, last.a);
  float n = aliveAt(cell + vec2(-1.0, -1.0)) + aliveAt(cell + vec2(0.0, -1.0)) + aliveAt(cell + vec2(1.0, -1.0))
    + aliveAt(cell + vec2(-1.0, 0.0)) + aliveAt(cell + vec2(1.0, 0.0))
    + aliveAt(cell + vec2(-1.0, 1.0)) + aliveAt(cell + vec2(0.0, 1.0)) + aliveAt(cell + vec2(1.0, 1.0));
  // The rules: three neighbors bring a cell to life, two keep a live one alive.
  float next = (abs(n - 3.0) < 0.5 || (last.r > 0.5 && abs(n - 2.0) < 0.5)) ? 1.0 : 0.0;
  float steps = floor(last.a * 255.0 + 0.5) + 1.0;
  if (steps >= 240.0) {
    steps = 0.0;
    if (vnoise(cell / 9.0 + uTime) > 0.6) next = max(next, step(0.6, hash21(cell + uTime)));
  }
  if (stirred) next = 1.0;
  return vec4(next, 0.0, max(next, last.b * 0.82), steps / 255.0);
}
"#;

const SCENE: &str = r#"
uniform vec3 uColor;
uniform vec3 uTrail;
uniform float uIntensity;
vec4 scene(vec2 frag) {
  // One texel of the simulation is one cell.
  vec2 g = uvOf(frag) * uStateSize;
  vec2 f = fract(g);
  vec4 cell = texture(uState, (floor(g) + 0.5) / uStateSize);
  float alive = step(0.5, cell.r);
  float inside = step(0.12, f.x) * step(0.12, f.y);
  return paint(mixColor(uTrail, uColor, alive), inside * max(alive, cell.b * 0.35) * uIntensity * uIntro);
}
"#;

#[component]
pub fn LifeBackground(
    /// The color of live cells, any CSS color.
    #[prop(optional, into)]
    color: Option<String>,
    /// The color of the mark a cell leaves when it dies.
    #[prop(optional, into)]
    trail: Option<String>,
    /// How many steps it takes a second, on a 60 Hz screen.
    #[prop(default = 10.0)]
    rate: f64,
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
                ("uTrail", trail.unwrap_or_else(|| "#64748b".to_string())),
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
            name="life-background"
            speed=speed
            still=3.0
            uniforms=vec![
                ("uRate", vec![rate as f32]),
                ("uIntensity", vec![intensity as f32]),
            ]
            simulation=Simulation { source: SIMULATION, scale: 0.1, steps: 1 }
        >
            {children.map(|children| children())}
        </BackgroundCanvas>
    }
}
