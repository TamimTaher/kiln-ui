//! One color lit like satin: long folds that drift and bend, dark across the
//! fold and bright along its ridge. It is a GLSL scene on Background Canvas,
//! drawn only while it's on screen; with reduced motion it holds one still
//! frame.

use super::background_canvas::{BackgroundCanvas, Fade};
use leptos::prelude::*;


const SCENE: &str = r#"
uniform vec3 uColor;
uniform float uScale;
uniform float uFolds;
uniform float uIntensity;
vec4 scene(vec2 frag) {
  vec2 p = rotate(0.5) * fitted(frag) * uScale;
  float t = uTime * 0.12;
  vec2 lean = (uPointer.xy / uResolution - 0.5) * uPointer.z;
  // Cloth hangs in long folds that bend and drift.
  float bend = snoise(p * 0.7 + vec2(t * 0.6, 3.0)) * 1.4 + snoise(p * 1.9 - vec2(1.0, t)) * 0.3;
  float fold = sin(p.y * 5.0 * uFolds + bend * 2.2 + p.x * 1.3 + t + lean.y * 3.0);
  // Satin is dark across a fold and bright along its ridge, with a narrow sheen on top.
  float lit = 0.5 + 0.5 * fold;
  float sheen = pow(lit, 9.0);
  vec3 lab = toOklab(uColor);
  lab.x *= mix(0.5, 1.05, lit);
  vec3 color = mix(fromOklab(lab), vec3(1.0), sheen * 0.35);
  return paint(color, uIntensity * uIntro);
}
"#;

#[component]
pub fn SilkBackground(
    /// The cloth's color, any CSS color.
    #[prop(optional, into)]
    color: Option<String>,
    /// The size of the folds: higher is finer.
    #[prop(default = 1.0)]
    scale: f64,
    /// How many folds cross the box.
    #[prop(default = 1.0)]
    folds: f64,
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
                ("uColor", color.unwrap_or_else(|| "#7c3aed".to_string())),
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
            name="silk-background"
            speed=speed
            still=5.0
            uniforms=vec![
                ("uScale", vec![scale as f32]),
                ("uFolds", vec![folds as f32]),
                ("uIntensity", vec![intensity as f32]),
            ]
        >
            {children.map(|children| children())}
        </BackgroundCanvas>
    }
}
