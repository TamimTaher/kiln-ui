//! A glowing sphere in the middle of the box, with color turning slowly inside
//! it, a bright rim and a halo around it. It is a GLSL scene on Background
//! Canvas, drawn only while it's on screen; with reduced motion it holds one
//! still frame.

use super::background_canvas::{BackgroundCanvas, Fade};
use leptos::prelude::*;

const COLORS: [&str; 3] = ["#4f46e5", "#c026d3", "#22d3ee"];

const SCENE: &str = r#"
uniform vec3 uColors[8];
uniform int uColorsCount;
uniform float uSize;
uniform float uIntensity;
vec4 scene(vec2 frag) {
  vec2 p = fitted(frag);
  float radius = 0.28 * uSize * (1.0 + 0.02 * sin(uTime * 0.8) + 0.05 * uPointer.z) * mix(0.7, 1.0, uIntro);
  vec2 s = p / radius;
  float r = length(s);
  float aa = 1.5 / (radius * min(uResolution.x, uResolution.y));
  // How far the ball's surface stands toward you at this pixel.
  float z = sqrt(max(1.0 - r * r, 0.0));
  float swirl = fbm(rotate(uTime * 0.1) * s / (1.0 + z) * 1.8 + uTime * 0.04, 4);
  vec3 color = ramp(uColors, uColorsCount, 0.5 + 0.9 * swirl);
  // Glass: the rim catches the light, and a highlight sits up and to the left.
  vec2 h = s - vec2(-0.35, 0.4);
  color = mixColor(color, vec3(1.0), pow(1.0 - z, 3.0) * 0.6 + exp(-dot(h, h) * 9.0) * 0.5);
  vec4 ball = paint(color, smoothstep(1.0, 1.0 - aa, r));
  vec4 halo = glow(ramp(uColors, uColorsCount, 0.5), exp(-max(r - 1.0, 0.0) * 3.5) * 0.45);
  return over(ball, halo) * uIntensity * uIntro;
}
"#;

#[component]
pub fn OrbBackground(
    /// Two to eight CSS colors that swirl inside the orb.
    #[prop(optional)]
    colors: Vec<&'static str>,
    /// How large the orb is.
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
            name="orb-background"
            speed=speed
            still=6.0
            uniforms=vec![
                ("uSize", vec![size as f32]),
                ("uIntensity", vec![intensity as f32]),
            ]
        >
            {children.map(|children| children())}
        </BackgroundCanvas>
    }
}
