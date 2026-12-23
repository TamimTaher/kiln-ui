//! A glowing trace on a graticule: a waveform that keeps changing shape as a
//! bright spot sweeps it from left to right. It is a GLSL scene on Background
//! Canvas, drawn only while it's on screen; with reduced motion it holds one
//! still frame.

use super::background_canvas::{BackgroundCanvas, Fade};
use leptos::prelude::*;


const SCENE: &str = r#"
uniform vec3 uColor;
uniform float uFrequency;
uniform float uAmplitude;
uniform float uIntensity;
float wave(float x) {
  return uAmplitude * (0.2 * sin(x * 9.0 * uFrequency + uTime * 1.3) + 0.09 * sin(x * 23.0 * uFrequency - uTime * 2.1) + 0.03 * snoise(vec2(x * 30.0, uTime)));
}
vec4 scene(vec2 frag) {
  float side = min(uResolution.x, uResolution.y);
  float px = side / uPixelRatio;
  vec2 box = uResolution / side;
  vec2 p = fitted(frag);
  vec2 uv = uvOf(frag);
  // The graticule: ten divisions by eight, with a heavier cross through the middle.
  vec2 divs = abs(fract(uv * vec2(10.0, 8.0) + 0.5) - 0.5) / vec2(10.0, 8.0) * uResolution / uPixelRatio;
  vec2 axes = abs(uv - 0.5) * uResolution / uPixelRatio;
  float grid = (1.0 - smoothstep(0.0, 1.0, min(divs.x, divs.y))) * 0.12 + (1.0 - smoothstep(0.0, 1.0, min(axes.x, axes.y))) * 0.12;
  // The trace: its distance is measured across the curve, so steep parts stay as thin as flat ones.
  float y = wave(p.x);
  float slope = (wave(p.x + 0.002) - y) / 0.002;
  float d = abs(p.y - y) / sqrt(1.0 + slope * slope) * px;
  float trace = exp(-d * d / 2.0) + 0.3 * exp(-d / 9.0);
  // The spot sweeps left to right; the trace fades behind it.
  float behind = fract(uTime * 0.35 - uv.x);
  float beam = 0.3 + 0.7 * pow(1.0 - behind, 3.0);
  return glow(uColor, (grid + trace * beam * smoothstep(0.0, 0.02, uIntro - uv.x * 0.98)) * uIntensity);
}
"#;

#[component]
pub fn OscilloscopeBackground(
    /// The trace's color, any CSS color.
    #[prop(optional, into)]
    color: Option<String>,
    /// How many waves fit across the screen.
    #[prop(default = 1.0)]
    frequency: f64,
    /// How tall the waves are.
    #[prop(default = 1.0)]
    amplitude: f64,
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
                ("uColor", color.unwrap_or_else(|| "#4ade80".to_string())),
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
            name="oscilloscope-background"
            speed=speed
            still=3.0
            uniforms=vec![
                ("uFrequency", vec![frequency as f32]),
                ("uAmplitude", vec![amplitude as f32]),
                ("uIntensity", vec![intensity as f32]),
            ]
        >
            {children.map(|children| children())}
        </BackgroundCanvas>
    }
}
