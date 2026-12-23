//! Washes of pigment laid over one another, darker where each pooled at its
//! edge, on the tooth of the paper. It is a GLSL scene on Background Canvas,
//! drawn only while it's on screen; with reduced motion it holds one still
//! frame.

use super::background_canvas::{BackgroundCanvas, Fade};
use leptos::prelude::*;

const COLORS: [&str; 4] = ["#93c5fd", "#fca5a5", "#fde68a", "#a7f3d0"];

const SCENE: &str = r#"
uniform vec3 uColors[8];
uniform int uColorsCount;
uniform float uScale;
uniform float uTooth;
uniform float uIntensity;
// One wash: pigment pools toward its edge, as it does when water dries.
vec4 wash(vec2 p, float seed, vec3 color, float level) {
  float f = fbm(p + seed * 7.3, 4) + 0.35 * snoise(p * 0.5 - seed);
  float body = smoothstep(level, level + 0.08, f);
  float rim = smoothstep(level + 0.22, level + 0.02, f) * body;
  return paint(color * mix(1.0, 0.72, rim), body * (0.5 + 0.3 * rim));
}
vec4 scene(vec2 frag) {
  vec2 p = fitted(frag) * uScale + uTime * 0.01;
  vec4 sum = vec4(0.0);
  int n = max(uColorsCount, 1);
  for (int i = 0; i < 5; i++) {
    float fi = float(i);
    // The washes spread as they first show, then breathe very slowly.
    float level = mix(0.5, -0.2, uIntro) + 0.05 * fi + 0.03 * sin(uTime * 0.15 + fi);
    sum = over(wash(p * (0.8 + 0.15 * fi), fi + 1.0, uColors[i % n], level), sum);
  }
  // The paper's tooth breaks the pigment up.
  float grain = vnoise(frag / uPixelRatio * 0.9) - 0.5;
  sum.rgb *= 1.0 + grain * 0.25 * uTooth;
  return sum * uIntensity;
}
"#;

#[component]
pub fn WatercolorBackground(
    /// Two to eight CSS colors, one for each wash in turn.
    #[prop(optional)]
    colors: Vec<&'static str>,
    /// The size of the washes: higher is finer.
    #[prop(default = 1.0)]
    scale: f64,
    /// How much the paper's grain shows in the pigment.
    #[prop(default = 1.0)]
    tooth: f64,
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
            name="watercolor-background"
            speed=speed
            still=5.0
            uniforms=vec![
                ("uScale", vec![scale as f32]),
                ("uTooth", vec![tooth as f32]),
                ("uIntensity", vec![intensity as f32]),
            ]
        >
            {children.map(|children| children())}
        </BackgroundCanvas>
    }
}
