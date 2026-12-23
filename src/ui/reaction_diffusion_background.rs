//! Spots and stripes that grow, split and fill the box like the markings on an
//! animal's coat, from two chemicals feeding on each other. It is a GLSL scene
//! on Background Canvas, drawn only while it's on screen; with reduced motion
//! it holds one still frame.

use super::background_canvas::{BackgroundCanvas, Fade, Simulation};
use leptos::prelude::*;

const COLORS: [&str; 3] = ["#0f766e", "#2dd4bf", "#ccfbf1"];
const SIMULATION: &str = r#"
uniform float uFeed;
uniform float uKill;
// r: the chemical that is fed in. g: the one that eats it.
vec4 simulate(vec2 frag) {
  vec2 uv = frag / uResolution;
  vec2 e = 1.0 / uResolution;
  if (uSeed > 0.5) return vec4(1.0, step(0.72, vnoise(frag / 6.0)), 0.0, 1.0);
  vec2 c = texture(uState, uv).rg;
  // How much more of each there is around this spot than on it.
  vec2 around = -c
    + 0.2 * (texture(uState, uv + vec2(e.x, 0.0)).rg + texture(uState, uv - vec2(e.x, 0.0)).rg + texture(uState, uv + vec2(0.0, e.y)).rg + texture(uState, uv - vec2(0.0, e.y)).rg)
    + 0.05 * (texture(uState, uv + e).rg + texture(uState, uv - e).rg + texture(uState, uv + vec2(e.x, -e.y)).rg + texture(uState, uv + vec2(-e.x, e.y)).rg);
  float eaten = c.r * c.g * c.g;
  float a = c.r + around.r - eaten + uFeed * (1.0 - c.r);
  float b = c.g + 0.5 * around.g + eaten - (uKill + uFeed) * c.g;
  vec2 away = (frag - uPointer.xy) / (uPixelRatio * 24.0);
  b += uPointer.z * exp(-dot(away, away)) * 0.2;
  return vec4(clamp(a, 0.0, 1.0), clamp(b, 0.0, 1.0), 0.0, 1.0);
}
"#;

const SCENE: &str = r#"
uniform vec3 uColors[8];
uniform int uColorsCount;
uniform float uIntensity;
vec4 scene(vec2 frag) {
  float b = texture(uState, uvOf(frag)).g;
  return paint(ramp(uColors, uColorsCount, b * 2.5), smoothstep(0.08, 0.3, b) * uIntensity * uIntro);
}
"#;

#[component]
pub fn ReactionDiffusionBackground(
    /// Two to eight CSS colors, from the edge of a marking to its middle.
    #[prop(optional)]
    colors: Vec<&'static str>,
    /// How fast the first chemical is fed in. With `kill` it decides the pattern: try 0.035 and 0.065 for spots.
    #[prop(default = 0.055)]
    feed: f64,
    /// How fast the second chemical decays.
    #[prop(default = 0.062)]
    kill: f64,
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
            name="reaction-diffusion-background"
            speed=speed
            still=3.0
            uniforms=vec![
                ("uFeed", vec![feed as f32]),
                ("uKill", vec![kill as f32]),
                ("uIntensity", vec![intensity as f32]),
            ]
            simulation=Simulation { source: SIMULATION, scale: 0.25, steps: 8 }
        >
            {children.map(|children| children())}
        </BackgroundCanvas>
    }
}
