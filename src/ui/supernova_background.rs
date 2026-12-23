//! A star that keeps exploding: a shell of light races out from a white-hot
//! core, ragged with turbulence, and fades as the next begins. It is a GLSL
//! scene on Background Canvas, drawn only while it's on screen; with reduced
//! motion it holds one still frame.

use super::background_canvas::{BackgroundCanvas, Fade};
use leptos::prelude::*;

const COLORS: [&str; 5] = ["#ffffff", "#fde047", "#f97316", "#be123c", "#4c1d95"];

const SCENE: &str = r#"
uniform vec3 uColors[8];
uniform int uColorsCount;
uniform float uSize;
uniform float uIntensity;
// A shock front `age` (0 to 1) into its life: it grows fast, then slows, thickens and fades.
float front(vec2 p, float age, float rough) {
  float radius = 0.9 * pow(age, 0.6);
  float thick = 0.012 + 0.07 * age;
  float edge = (length(p) - radius + rough * 0.05 * age) / thick;
  return exp(-edge * edge) * (1.0 - age);
}
vec4 scene(vec2 frag) {
  float size = max(uSize, 0.1);
  vec2 p = fitted(frag) / size;
  float r = length(p);
  float a = atan(p.y, p.x);
  float rough = fbm(vec2(cos(a), sin(a)) * 3.0 + r * 2.0 - uTime * 0.1, 4);
  float cycle = uTime * 0.11;
  float age = fract(cycle);
  float shell = front(p, age, rough) + 0.5 * front(p, fract(cycle + 0.5), -rough);
  // Filaments left inside the shell.
  float inner = smoothstep(0.9 * pow(age, 0.6), 0.0, r) * (0.5 + 0.5 * rough) * (1.0 - age) * 0.6;
  float core = exp(-r * r * 260.0) * (1.2 + 0.4 * sin(uTime * 3.0)) + exp(-r * 10.0) * 0.35;
  // A press sets off a smaller blast where it lands.
  float blasts = 0.0;
  for (int i = 0; i < 4; i++) {
    vec4 press = uPulses[i];
    vec2 q = (frag - press.xy) / min(uResolution.x, uResolution.y) / size;
    blasts += press.w * front(q * 1.8, clamp(press.z * 0.5, 0.0, 1.0), rough);
  }
  vec3 color = ramp(uColors, uColorsCount, clamp(r * 1.3 + 0.2 * rough, 0.0, 1.0));
  float amount = (shell + inner + core + blasts) * uIntensity * uIntro;
  return glow(mix(color, vec3(1.0), clamp(core, 0.0, 1.0)), amount);
}
"#;

#[component]
pub fn SupernovaBackground(
    /// Two to eight CSS colors, from the core outward.
    #[prop(optional)]
    colors: Vec<&'static str>,
    /// How large the blast grows.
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
            name="supernova-background"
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
