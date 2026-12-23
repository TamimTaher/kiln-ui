//! Cumulus drifting across the box in two layers, their tops catching the light
//! and their undersides in shade. It is a GLSL scene on Background Canvas,
//! drawn only while it's on screen; with reduced motion it holds one still
//! frame.

use super::background_canvas::{BackgroundCanvas, Fade};
use leptos::prelude::*;


const SCENE: &str = r#"
uniform vec3 uColor;
uniform vec3 uShade;
uniform float uCover;
uniform float uScale;
uniform float uIntensity;
float cloudAt(vec2 p) {
  return fbm(p, 5) * 0.5 + 0.5 + 0.15 * snoise(p * 0.4);
}
vec4 scene(vec2 frag) {
  vec2 lean = (uPointer.xy / uResolution - 0.5) * uPointer.z;
  vec2 p = fitted(frag) * vec2(1.0, 1.6) * uScale * 1.6 - lean * 0.06;
  float level = 1.0 - uCover * 0.75;
  vec4 sum = vec4(0.0);
  for (int l = 0; l < 2; l++) {
    float fl = float(l);
    vec2 q = p * (0.8 + 0.5 * fl) + vec2(uTime * 0.02 * (1.0 + fl), fl * 5.0);
    float d = cloudAt(q);
    float body = smoothstep(level - 0.1, level + 0.25, d);
    // Lit from above: where the cloud thins toward the light, its top catches it.
    float top = clamp(0.5 + (d - cloudAt(q + vec2(0.05, 0.14))) * 3.0, 0.0, 1.0);
    sum = over(paint(mixColor(uShade, uColor, top), body * (0.6 + 0.35 * fl)), sum);
  }
  return sum * uIntensity * uIntro;
}
"#;

#[component]
pub fn CloudsBackground(
    /// The lit tops' color, any CSS color.
    #[prop(optional, into)]
    color: Option<String>,
    /// The undersides' color.
    #[prop(optional, into)]
    shade: Option<String>,
    /// How much of the sky the clouds take, from 0 to 1.
    #[prop(default = 0.5)]
    cover: f64,
    /// The size of the clouds: higher is finer.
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
                ("uColor", color.unwrap_or_else(|| "#ffffff".to_string())),
                ("uShade", shade.unwrap_or_else(|| "#9fb0c8".to_string())),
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
            name="clouds-background"
            speed=speed
            still=10.0
            uniforms=vec![
                ("uCover", vec![cover as f32]),
                ("uScale", vec![scale as f32]),
                ("uIntensity", vec![intensity as f32]),
            ]
        >
            {children.map(|children| children())}
        </BackgroundCanvas>
    }
}
