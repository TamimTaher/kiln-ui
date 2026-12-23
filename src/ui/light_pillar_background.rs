//! A column of light standing in the box from bottom to top, with a white core,
//! a wide halo and a shimmer that climbs it. It is a GLSL scene on Background
//! Canvas, drawn only while it's on screen; with reduced motion it holds one
//! still frame.

use super::background_canvas::{BackgroundCanvas, Fade};
use leptos::prelude::*;

const COLORS: [&str; 3] = ["#f0abfc", "#818cf8", "#22d3ee"];

const SCENE: &str = r#"
uniform vec3 uColors[8];
uniform int uColorsCount;
uniform float uWidth;
uniform float uAngle;
uniform float uIntensity;
vec4 scene(vec2 frag) {
  vec2 box = uResolution / min(uResolution.x, uResolution.y);
  float lean = (uPointer.x / uResolution.x - 0.5) * uPointer.z;
  vec2 p = rotate(uAngle) * fitted(frag);
  float w = max(uWidth, 0.05) * 0.06;
  float x = p.x - lean * 0.06 + 0.012 * snoise(vec2(p.y * 2.0 - uTime * 0.3, 1.0));
  float core = exp(-x * x / (w * w));
  float shimmer = 0.75 + 0.25 * snoise(vec2(x * 24.0, p.y * 3.0 - uTime * 0.8));
  float halo = exp(-abs(x) / (w * 5.0)) * 0.45 * shimmer;
  vec3 color = ramp(uColors, uColorsCount, p.y / box.y + 0.5);
  return glow(mixColor(color, vec3(1.0), core * 0.65), (core + halo) * uIntensity * uIntro);
}
"#;

#[component]
pub fn LightPillarBackground(
    /// Two to eight CSS colors, from the foot of the pillar to its top.
    #[prop(optional)]
    colors: Vec<&'static str>,
    /// How wide the pillar is.
    #[prop(default = 1.0)]
    width: f64,
    /// How far it leans, in degrees.
    #[prop(default = 0.0)]
    angle: f64,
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
            name="light-pillar-background"
            speed=speed
            still=5.0
            uniforms=vec![
                ("uWidth", vec![width as f32]),
                ("uAngle", vec![angle.to_radians() as f32]),
                ("uIntensity", vec![intensity as f32]),
            ]
        >
            {children.map(|children| children())}
        </BackgroundCanvas>
    }
}
