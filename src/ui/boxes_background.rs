//! A leaning grid of tiles drawn in hairlines; tiles light up in your colors
//! here and there and fade, and the one under the pointer lights as you pass.
//! It is a GLSL scene on Background Canvas, drawn only while it's on screen;
//! with reduced motion it holds one still frame.

use super::background_canvas::{BackgroundCanvas, Fade};
use leptos::prelude::*;

const COLORS: [&str; 4] = ["#6366f1", "#ec4899", "#22d3ee", "#f59e0b"];

const SCENE: &str = r#"
uniform vec3 uColors[8];
uniform int uColorsCount;
uniform vec3 uLine;
uniform float uSize;
uniform float uIntensity;
vec2 leaned(vec2 c) { return vec2(c.x + c.y * 0.6, c.y) / max(uSize, 4.0); }
vec4 scene(vec2 frag) {
  vec2 g = leaned(centered(frag));
  vec2 cell = floor(g);
  vec2 f = fract(g);
  float edge = min(min(f.x, 1.0 - f.x), min(f.y, 1.0 - f.y)) * uSize;
  float line = 1.0 - smoothstep(0.25, 1.25, edge);
  // Every tile has its own clock; on some of its ticks it lights and fades.
  float t = uTime * 0.5 + hash21(cell) * 10.0;
  float turn = floor(t);
  float lit = step(0.86, hash21(cell + turn * 0.37)) * exp(-fract(t) * 3.0);
  // And the tile under the pointer is lit while it's there.
  vec2 under = floor(leaned((uPointer.xy - 0.5 * uResolution) / uPixelRatio));
  lit = max(lit, uPointer.z * step(distance(cell, under), 0.5));
  int n = max(uColorsCount, 1);
  vec3 color = uColors[int(hash21(cell + turn + 4.0) * float(n)) % n];
  return over(paint(uLine, line * 0.14), paint(color, lit * 0.85)) * uIntensity * uIntro;
}
"#;

#[component]
pub fn BoxesBackground(
    /// Two to eight CSS colors the tiles light up in.
    #[prop(optional)]
    colors: Vec<&'static str>,
    /// The color of the grid's lines, any CSS color; they are drawn faintly.
    #[prop(optional, into)]
    line: Option<String>,
    /// The width of a tile, in pixels.
    #[prop(default = 48.0)]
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
    let colors = if colors.is_empty() { COLORS.to_vec() } else { colors };
    view! {
        <BackgroundCanvas
            class=class
            colors=vec![
                ("uLine", line.unwrap_or_else(|| "var(--foreground)".to_string())),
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
            name="boxes-background"
            speed=speed
            still=3.0
            uniforms=vec![
                ("uSize", vec![size as f32]),
                ("uIntensity", vec![intensity as f32]),
            ]
        >
            {children.map(|children| children())}
        </BackgroundCanvas>
    }
}
