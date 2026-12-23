//! A sheet of paper seen close: long fibers lying every which way, a fine tooth
//! and faint mottling. It doesn't move. It is a GLSL scene on Background
//! Canvas, drawn only while it's on screen; with reduced motion it holds one
//! still frame.

use super::background_canvas::{BackgroundCanvas, Fade};
use leptos::prelude::*;


const SCENE: &str = r#"
uniform vec3 uColor;
uniform vec3 uFiber;
uniform float uRoughness;
uniform float uIntensity;
vec4 scene(vec2 frag) {
  vec2 c = frag / uPixelRatio;
  // Fibers: noise stretched long and thin, lying at three angles.
  float fibers = 0.0;
  for (int i = 0; i < 3; i++) {
    float fi = float(i);
    vec2 q = rotate(fi * 1.1 + 0.4) * c + fi * 31.0;
    fibers += smoothstep(0.55, 0.9, snoise(q * vec2(0.02, 0.45)));
  }
  float tooth = hash21(floor(c)) - 0.5;
  float mottle = fbm(c / 260.0, 3);
  float mark = clamp((fibers * 0.22 + 0.1 + tooth * 0.12 + mottle * 0.12) * uRoughness, 0.0, 1.0);
  return paint(mixColor(uColor, uFiber, mark), uIntensity * uIntro);
}
"#;

#[component]
pub fn PaperBackground(
    /// The paper's color, any CSS color.
    #[prop(optional, into)]
    color: Option<String>,
    /// The color of the fibers and the tooth.
    #[prop(optional, into)]
    fiber: Option<String>,
    /// How strongly the fibers, tooth and mottling show.
    #[prop(default = 1.0)]
    roughness: f64,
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
                ("uColor", color.unwrap_or_else(|| "#f5efe0".to_string())),
                ("uFiber", fiber.unwrap_or_else(|| "#8a7f6a".to_string())),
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
            name="paper-background"
            speed=speed
            still=1.0
            uniforms=vec![
                ("uRoughness", vec![roughness as f32]),
                ("uIntensity", vec![intensity as f32]),
            ]
        >
            {children.map(|children| children())}
        </BackgroundCanvas>
    }
}
