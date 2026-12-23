//! Polished stone: a pale ground with dark veins that branch and fold, drifting
//! too slowly to catch moving. It is a GLSL scene on Background Canvas, drawn
//! only while it's on screen; with reduced motion it holds one still frame.

use super::background_canvas::{BackgroundCanvas, Fade};
use leptos::prelude::*;


const SCENE: &str = r#"
uniform vec3 uColor;
uniform vec3 uVein;
uniform float uScale;
uniform float uIntensity;
vec4 scene(vec2 frag) {
  vec2 p = fitted(frag) * 1.1 * uScale;
  float t = uTime * 0.01;
  // Stone is folded: the veins follow a field that has itself been bent by another.
  vec2 fold = vec2(fbm(p + vec2(t, 0.0), 4), fbm(p + vec2(5.2, 1.3 - t), 4));
  float field = fbm(p * 0.8 + 1.8 * fold, 5);
  float veins = pow(1.0 - abs(sin((p.x * 0.6 + p.y + 1.6 * field) * 2.2)), 12.0);
  float hairs = pow(1.0 - abs(sin((p.x - p.y * 0.4 + 2.0 * fold.x) * 4.0)), 30.0) * 0.3;
  float cloud = 0.5 + 0.5 * field;
  return paint(mixColor(uColor, uVein, cloud * 0.2 + veins * 0.7 + hairs), uIntensity * uIntro);
}
"#;

#[component]
pub fn MarbleBackground(
    /// The stone's color, any CSS color.
    #[prop(optional, into)]
    color: Option<String>,
    /// The veins' color.
    #[prop(optional, into)]
    vein: Option<String>,
    /// The size of the figure: higher is finer veining.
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
    view! {
        <BackgroundCanvas
            class=class
            colors=vec![
                ("uColor", color.unwrap_or_else(|| "#f5f5f4".to_string())),
                ("uVein", vein.unwrap_or_else(|| "#57534e".to_string())),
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
            name="marble-background"
            speed=speed
            still=5.0
            uniforms=vec![
                ("uScale", vec![scale as f32]),
                ("uIntensity", vec![intensity as f32]),
            ]
        >
            {children.map(|children| children())}
        </BackgroundCanvas>
    }
}
