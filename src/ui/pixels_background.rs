//! A mosaic of chunky pixels whose colors step through your palette as slow
//! clouds of noise pass under them. It is a GLSL scene on Background Canvas,
//! drawn only while it's on screen; with reduced motion it holds one still
//! frame.

use super::background_canvas::{BackgroundCanvas, Fade};
use leptos::prelude::*;

const COLORS: [&str; 4] = ["#1e1b4b", "#4f46e5", "#22d3ee", "#a5f3fc"];

const SCENE: &str = r#"
uniform vec3 uColors[8];
uniform int uColorsCount;
uniform float uSize;
uniform float uScale;
uniform float uIntensity;
vec4 scene(vec2 frag) {
  float size = max(uSize, 3.0);
  vec2 g = frag / uPixelRatio / size;
  vec2 cell = floor(g);
  vec2 f = fract(g);
  float inside = step(1.0 / size, f.x) * step(1.0 / size, f.y);
  float field = 0.5 + 0.5 * snoise(cell * size * 0.0025 * uScale + vec2(uTime * 0.05, uTime * 0.03));
  float t = uTime * 0.7 + hash21(cell) * 10.0;
  float chance = mix(hash21(cell + floor(t) * 0.37), hash21(cell + (floor(t) + 1.0) * 0.37), smoothstep(0.6, 1.0, fract(t)));
  vec2 away = ((cell + 0.5) * size - uPointer.xy / uPixelRatio) / 120.0;
  float value = field + (chance - 0.5) * 0.3 + uPointer.z * exp(-dot(away, away)) * 0.3;
  // Rounded to one of six levels.
  float level = clamp(floor(value * 6.0) / 5.0, 0.0, 1.0);
  float arrived = step(hash21(cell + 9.0), uIntro * 1.01);
  return paint(ramp(uColors, uColorsCount, level), inside * mix(0.12, 1.0, level) * arrived * uIntensity);
}
"#;

#[component]
pub fn PixelsBackground(
    /// Two to eight CSS colors, from the dimmest pixels to the brightest.
    #[prop(optional)]
    colors: Vec<&'static str>,
    /// The width of a pixel, in pixels.
    #[prop(default = 18.0)]
    size: f64,
    /// The size of the clouds under the pixels: higher is finer.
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
            name="pixels-background"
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
