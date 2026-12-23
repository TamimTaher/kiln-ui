//! A pattern folded into mirrored wedges around the middle of the box, turning
//! slowly as the colors inside it shift. It is a GLSL scene on Background
//! Canvas, drawn only while it's on screen; with reduced motion it holds one
//! still frame.

use super::background_canvas::{BackgroundCanvas, Fade};
use leptos::prelude::*;

const COLORS: [&str; 4] = ["#f43f5e", "#f59e0b", "#22d3ee", "#8b5cf6"];

const SCENE: &str = r#"
uniform vec3 uColors[8];
uniform int uColorsCount;
uniform float uSegments;
uniform float uScale;
uniform float uIntensity;
vec4 scene(vec2 frag) {
  vec2 p = fitted(frag);
  float r = length(p);
  // Fold the angle into one wedge and mirror it; a whole number of wedges leaves no seam.
  float wedge = TAU / clamp(floor(uSegments + 0.5), 2.0, 16.0);
  float a = abs(mod(atan(p.y, p.x) + uTime * 0.05, wedge) - 0.5 * wedge);
  vec2 q = r * vec2(cos(a), sin(a)) * uScale;
  float bend = fbm(q * 2.5 + vec2(uTime * 0.08, -uTime * 0.06), 3);
  float cells = sin(q.x * 11.0 + 3.0 * bend + uTime * 0.3) * cos(q.y * 11.0 - 3.0 * bend);
  vec3 color = loopRamp(uColors, uColorsCount, bend * 0.6 + r * 0.7 - uTime * 0.03);
  return paint(color, smoothstep(-0.15, 0.55, cells) * mix(0.4, 1.0, uIntro) * uIntensity * uIntro);
}
"#;

#[component]
pub fn KaleidoscopeBackground(
    /// Two to eight CSS colors the pattern runs through.
    #[prop(optional)]
    colors: Vec<&'static str>,
    /// How many mirrored pairs of wedges there are, from 2 to 16.
    #[prop(default = 6.0)]
    segments: f64,
    /// The size of the pattern: higher is finer.
    #[prop(default = 1.0)]
    scale: f64,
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
            name="kaleidoscope-background"
            speed=speed
            still=7.0
            uniforms=vec![
                ("uSegments", vec![segments as f32]),
                ("uScale", vec![scale as f32]),
                ("uIntensity", vec![intensity as f32]),
            ]
        >
            {children.map(|children| children())}
        </BackgroundCanvas>
    }
}
