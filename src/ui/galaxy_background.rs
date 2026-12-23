//! A spiral galaxy seen at a tilt: arms of gas and stars winding out from a
//! bright core, turning almost too slowly to see. It is a GLSL scene on
//! Background Canvas, drawn only while it's on screen; with reduced motion it
//! holds one still frame.

use super::background_canvas::{BackgroundCanvas, Fade};
use leptos::prelude::*;

const COLORS: [&str; 4] = ["#fff3c4", "#f0abfc", "#818cf8", "#1e3a8a"];

const SCENE: &str = r#"
uniform vec3 uColors[8];
uniform int uColorsCount;
uniform float uArms;
uniform float uTilt;
uniform float uIntensity;
vec4 scene(vec2 frag) {
  vec2 lean = (uPointer.xy / uResolution - 0.5) * uPointer.z;
  vec2 p = rotate(0.35 + lean.x * 0.3) * fitted(frag);
  // Seen at a tilt: the disc is squashed along one axis.
  p.y /= max(1.0 - 0.75 * uTilt, 0.1);
  float r = length(p) * 2.4;
  float a = atan(p.y, p.x);
  // The arms are a logarithmic spiral that turns very slowly.
  float wind = a * floor(uArms + 0.5) - log(r + 0.03) * 4.5 + uTime * 0.05;
  float arm = pow(0.5 + 0.5 * cos(wind), 2.0);
  float dust = fbm(p * 5.0 + vec2(cos(wind), sin(wind)) * 0.3, 3) * 0.5 + 0.5;
  float disc = exp(-r * 2.2);
  float core = exp(-r * r * 40.0);
  float gas = disc * (0.25 + 0.75 * arm) * (0.5 + 0.7 * dust);
  // Stars: a fine grid of points, more of them lit along the arms.
  vec2 g = frag / (uPixelRatio * 5.0);
  vec3 h = hash32(floor(g));
  vec2 d = fract(g) - 0.5 - (h.xy - 0.5) * 0.7;
  float twinkle = 0.7 + 0.3 * sin(uTime * (0.5 + 2.0 * h.z) + h.x * TAU);
  float star = exp(-dot(d, d) * 55.0) * step(1.0 - 0.75 * gas - 0.03, h.z) * twinkle;
  vec3 color = ramp(uColors, uColorsCount, clamp(r * 0.9, 0.0, 1.0));
  float amount = (gas * 1.4 + core * 1.5 + star * 0.9) * uIntensity * uIntro;
  return glow(mix(color, vec3(1.0), clamp(core + star * 0.6, 0.0, 1.0)), amount);
}
"#;

#[component]
pub fn GalaxyBackground(
    /// Two to eight CSS colors, from the core out to the rim.
    #[prop(optional)]
    colors: Vec<&'static str>,
    /// How many arms the spiral has.
    #[prop(default = 2.0)]
    arms: f64,
    /// How far the disc is tilted away, from 0 (face on) to 1.
    #[prop(default = 0.55)]
    tilt: f64,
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
            name="galaxy-background"
            speed=speed
            still=10.0
            uniforms=vec![
                ("uArms", vec![arms as f32]),
                ("uTilt", vec![tilt as f32]),
                ("uIntensity", vec![intensity as f32]),
            ]
        >
            {children.map(|children| children())}
        </BackgroundCanvas>
    }
}
