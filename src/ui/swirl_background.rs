//! Arms of color wound around a bright center, turning slowly like cream
//! stirred into coffee. It is a GLSL scene on Background Canvas, drawn only
//! while it's on screen; with reduced motion it holds one still frame.

use super::background_canvas::{BackgroundCanvas, Fade};
use leptos::prelude::*;

const COLORS: [&str; 4] = ["#0ea5e9", "#6366f1", "#d946ef", "#f97316"];

const SCENE: &str = r#"
uniform vec3 uColors[8];
uniform int uColorsCount;
uniform float uArms;
uniform float uTwist;
uniform float uIntensity;
vec4 scene(vec2 frag) {
  vec2 lean = (uPointer.xy / uResolution - 0.5) * uPointer.z;
  vec2 p = fitted(frag) - lean * 0.08;
  float r = length(p);
  float a = atan(p.y, p.x);
  // The arms wind tighter toward the middle and turn as one.
  float wind = a + uTwist * 3.0 * log(r + 0.05) - uTime * 0.25;
  // A ripple along them, taken around the circle so it has no seam.
  float ripple = fbm(vec2(r * 3.0 - uTime * 0.1, 0.0) + vec2(cos(a), sin(a)) * 0.8, 3);
  float arm = 0.5 + 0.5 * sin(wind * floor(uArms + 0.5) + ripple * 2.0);
  vec3 color = loopRamp(uColors, uColorsCount, r * 0.9 + arm * 0.25 - uTime * 0.02);
  float core = exp(-r * r * 30.0);
  float amount = (0.25 + 0.75 * arm * arm) * smoothstep(0.0, 0.2, r + 0.08);
  return paint(mix(color, vec3(1.0), core * 0.6), min(amount + core, 1.0) * uIntensity * uIntro);
}
"#;

#[component]
pub fn SwirlBackground(
    /// Two to eight CSS colors the scene runs through.
    #[prop(optional)]
    colors: Vec<&'static str>,
    /// How many arms wind around the center.
    #[prop(default = 3.0)]
    arms: f64,
    /// How tightly the arms wind.
    #[prop(default = 1.0)]
    twist: f64,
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
            name="swirl-background"
            speed=speed
            still=5.0
            uniforms=vec![
                ("uArms", vec![arms as f32]),
                ("uTwist", vec![twist as f32]),
                ("uIntensity", vec![intensity as f32]),
            ]
        >
            {children.map(|children| children())}
        </BackgroundCanvas>
    }
}
