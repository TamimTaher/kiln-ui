//! A slow gradient of noise drawn with one color and no shades: only a pattern
//! of on and off pixels, as early screens and newsprint did it. It is a GLSL
//! scene on Background Canvas, drawn only while it's on screen; with reduced
//! motion it holds one still frame.

use super::background_canvas::{BackgroundCanvas, Fade};
use leptos::prelude::*;


const SCENE: &str = r#"
uniform vec3 uColor;
uniform float uSize;
uniform float uScale;
uniform float uIntensity;
// The Bayer matrix: thresholds that spread evenly however few of them are passed.
float bayer2(vec2 a) { a = floor(a); return fract(a.x / 2.0 + a.y * a.y * 0.75); }
float bayer4(vec2 a) { return bayer2(0.5 * a) * 0.25 + bayer2(a); }
float bayer8(vec2 a) { return bayer4(0.5 * a) * 0.25 + bayer2(a); }
vec4 scene(vec2 frag) {
  float size = max(uSize, 1.0);
  vec2 cell = floor(frag / uPixelRatio / size);
  vec2 middle = (cell + 0.5) * size;
  vec2 m = (middle - 0.5 * uResolution / uPixelRatio) / 500.0;
  float value = 0.5 + 0.55 * fbm(m * uScale + vec2(uTime * 0.04, -uTime * 0.03), 4) + 0.2 * m.y;
  vec2 away = (middle - uPointer.xy / uPixelRatio) / 140.0;
  value += uPointer.z * exp(-dot(away, away)) * 0.35;
  return paint(uColor, step(bayer8(cell) + 0.02, value * uIntro) * uIntensity);
}
"#;

#[component]
pub fn DitherBackground(
    /// The color of the pixels that are on, any CSS color.
    #[prop(optional, into)]
    color: Option<String>,
    /// The width of one dithered pixel, in pixels.
    #[prop(default = 4.0)]
    size: f64,
    /// The size of the shapes under the pattern: higher is finer.
    #[prop(default = 1.0)]
    scale: f64,
    /// How strongly it shows over the surface.
    #[prop(default = 0.8)]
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
            name="dither-background"
            speed=speed
            still=5.0
            uniforms=vec![
                ("uSize", vec![size as f32]),
                ("uScale", vec![scale as f32]),
                ("uIntensity", vec![intensity as f32]),
            ]
        >
            {children.map(|children| children())}
        </BackgroundCanvas>
    }
}
