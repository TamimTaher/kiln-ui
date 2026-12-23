//! A field of small squares, each holding its own brightness for a moment and
//! then drifting to another. It is a GLSL scene on Background Canvas, drawn
//! only while it's on screen; with reduced motion it holds one still frame.

use super::background_canvas::{BackgroundCanvas, Fade};
use leptos::prelude::*;


const SCENE: &str = r#"
uniform vec3 uColor;
uniform float uSize;
uniform float uGap;
uniform float uFlicker;
uniform float uIntensity;
vec4 scene(vec2 frag) {
  float pitch = max(uSize + uGap, 2.0);
  vec2 g = frag / uPixelRatio / pitch;
  vec2 cell = floor(g);
  vec2 f = fract(g) * pitch;
  float square = step(f.x, uSize) * step(f.y, uSize);
  // Each square holds a brightness, then slides to its next one.
  float t = uTime * uFlicker * 0.8 + hash21(cell) * 10.0;
  float level = mix(hash21(cell + floor(t) * 0.37), hash21(cell + (floor(t) + 1.0) * 0.37), smoothstep(0.7, 1.0, fract(t)));
  vec2 away = ((cell + 0.5) * pitch - uPointer.xy / uPixelRatio) / 110.0;
  level = min(level + uPointer.z * exp(-dot(away, away)), 1.0);
  return paint(uColor, square * level * uIntensity * uIntro);
}
"#;

#[component]
pub fn FlickeringGridBackground(
    /// The squares' color, any CSS color.
    #[prop(optional, into)]
    color: Option<String>,
    /// The width of a square, in pixels.
    #[prop(default = 4.0)]
    size: f64,
    /// The space between squares, in pixels.
    #[prop(default = 6.0)]
    gap: f64,
    /// How often a square changes: higher is busier.
    #[prop(default = 1.0)]
    flicker: f64,
    /// The brightest a square gets, from 0 to 1.
    #[prop(default = 0.35)]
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
                ("uColor", color.unwrap_or_else(|| "var(--foreground)".to_string())),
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
            name="flickering-grid-background"
            speed=speed
            still=3.0
            uniforms=vec![
                ("uSize", vec![size as f32]),
                ("uGap", vec![gap as f32]),
                ("uFlicker", vec![flicker as f32]),
                ("uIntensity", vec![intensity as f32]),
            ]
        >
            {children.map(|children| children())}
        </BackgroundCanvas>
    }
}
