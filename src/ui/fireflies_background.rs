//! A few warm lights wander through the dark on looping paths, each glowing in
//! slow pulses and going out between them. It is a GLSL scene on Background
//! Canvas, drawn only while it's on screen; with reduced motion it holds one
//! still frame.

use super::background_canvas::{BackgroundCanvas, Fade};
use leptos::prelude::*;


const SCENE: &str = r#"
uniform vec3 uColor;
uniform float uCount;
uniform float uSize;
uniform float uIntensity;
vec4 scene(vec2 frag) {
  vec2 box = 0.5 * uResolution / uPixelRatio;
  vec2 c = centered(frag);
  float light = 0.0;
  for (int i = 0; i < 40; i++) {
    float fi = float(i);
    if (fi >= uCount) break;
    vec3 h = hash32(vec2(fi, 4.2));
    // It wanders on a slow looping path of its own, with a quicker wobble on top.
    float t = uTime * (0.07 + 0.06 * h.z);
    vec2 at = vec2(sin(t * 1.3 + h.x * TAU) + 0.35 * sin(t * 3.1 + fi), cos(t + h.y * TAU) + 0.35 * cos(t * 2.7 - fi)) * box * 0.72;
    at += 6.0 * vec2(sin(uTime * 1.7 + fi), cos(uTime * 1.3 + fi * 2.0));
    // It glows in slow pulses, and goes dark between them.
    float pulse = smoothstep(0.1, 0.9, sin(uTime * (0.5 + 0.5 * h.x) + h.y * TAU) * 0.5 + 0.5);
    float d = length(c - at);
    float r = uSize * (1.2 + 1.2 * h.z);
    light += (exp(-d * d / (r * r)) + 0.35 * exp(-d / (r * 6.0))) * pulse;
  }
  return glow(mix(uColor, vec3(1.0), clamp(light - 0.8, 0.0, 0.6)), light * uIntensity * uIntro);
}
"#;

#[component]
pub fn FirefliesBackground(
    /// The lights' color, any CSS color.
    #[prop(optional, into)]
    color: Option<String>,
    /// How many fireflies there are, up to 40.
    #[prop(default = 18.0)]
    count: f64,
    /// The lights' size.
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
    view! {
        <BackgroundCanvas
            class=class
            colors=vec![
                ("uColor", color.unwrap_or_else(|| "#d9f99d".to_string())),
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
            name="fireflies-background"
            speed=speed
            still=5.0
            uniforms=vec![
                ("uCount", vec![count as f32]),
                ("uSize", vec![size as f32]),
                ("uIntensity", vec![intensity as f32]),
            ]
        >
            {children.map(|children| children())}
        </BackgroundCanvas>
    }
}
