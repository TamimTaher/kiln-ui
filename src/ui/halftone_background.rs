//! Rows of dots on a slanted screen, large where the picture under them is dark
//! and small where it is light, as newspapers print photographs. It is a GLSL
//! scene on Background Canvas, drawn only while it's on screen; with reduced
//! motion it holds one still frame.

use super::background_canvas::{BackgroundCanvas, Fade};
use leptos::prelude::*;


const SCENE: &str = r#"
uniform vec3 uColor;
uniform float uSize;
uniform float uAngle;
uniform float uScale;
uniform float uIntensity;
vec4 scene(vec2 frag) {
  float pitch = max(uSize, 3.0);
  vec2 c = rotate(uAngle) * centered(frag);
  vec2 cell = floor(c / pitch);
  vec2 f = (fract(c / pitch) - 0.5) * pitch;
  // The tone at the dot's own middle, back on the unturned box.
  vec2 middle = rotate(-uAngle) * ((cell + 0.5) * pitch);
  float tone = 0.45 + 0.5 * fbm(middle / 500.0 * uScale + vec2(uTime * 0.04, 0.0), 3) - 0.4 * middle.y * uPixelRatio / uResolution.y;
  vec2 away = (middle - (uPointer.xy - 0.5 * uResolution) / uPixelRatio) / 130.0;
  tone = clamp(tone + uPointer.z * exp(-dot(away, away)) * 0.4, 0.0, 1.0) * uIntro;
  // A dot's area follows the tone, so its radius follows the tone's square root.
  float radius = pitch * 0.72 * sqrt(tone);
  return paint(uColor, smoothstep(radius + 0.75, radius - 0.75, length(f)) * uIntensity);
}
"#;

#[component]
pub fn HalftoneBackground(
    /// The dots' color, any CSS color.
    #[prop(optional, into)]
    color: Option<String>,
    /// The distance from one dot to the next, in pixels.
    #[prop(default = 10.0)]
    size: f64,
    /// The angle of the screen, in degrees.
    #[prop(default = 45.0)]
    angle: f64,
    /// The size of the shapes the dots carry: higher is finer.
    #[prop(default = 1.0)]
    scale: f64,
    /// How strongly it shows over the surface.
    #[prop(default = 0.6)]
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
            name="halftone-background"
            speed=speed
            still=5.0
            uniforms=vec![
                ("uSize", vec![size as f32]),
                ("uAngle", vec![angle.to_radians() as f32]),
                ("uScale", vec![scale as f32]),
                ("uIntensity", vec![intensity as f32]),
            ]
        >
            {children.map(|children| children())}
        </BackgroundCanvas>
    }
}
