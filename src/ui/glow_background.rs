//! A soft pool of colored light at one edge of the box or in its middle, made
//! of a few lights that drift over one another. It is a GLSL scene on
//! Background Canvas, drawn only while it's on screen; with reduced motion it
//! holds one still frame.

use super::background_canvas::{BackgroundCanvas, Fade};
use leptos::prelude::*;

const COLORS: [&str; 3] = ["#6366f1", "#ec4899", "#22d3ee"];

/// Where the light sits.
// The docs site doesn't use every variant.
#[allow(dead_code)]
#[derive(Clone, Copy, PartialEq, Default)]
pub enum GlowPlacement {
    /// Along the top edge.
    #[default]
    Top,
    /// Along the bottom edge.
    Bottom,
    /// In the middle of the box.
    Center,
    /// Along the left edge.
    Left,
    /// Along the right edge.
    Right,
}

const SCENE: &str = r#"
uniform vec3 uColors[8];
uniform int uColorsCount;
uniform vec2 uPlace;
uniform float uSize;
uniform float uIntensity;
vec4 scene(vec2 frag) {
  vec2 box = uResolution / min(uResolution.x, uResolution.y);
  vec2 p = fitted(frag);
  vec2 lean = (uPointer.xy / uResolution - 0.5) * box * uPointer.z * 0.15;
  vec2 home = uPlace * 0.5 * box + lean;
  int n = max(uColorsCount, 1);
  vec3 lab = vec3(0.0);
  float total = 0.0;
  for (int i = 0; i < 4; i++) {
    float fi = float(i);
    // Each light wanders around the spot, wider than it is tall.
    vec2 at = home + 0.22 * uSize * vec2(1.4 * sin(uTime * 0.13 + fi * 2.4), 0.6 * cos(uTime * 0.11 + fi * 1.7));
    vec2 d = (p - at) / (uSize * (0.55 + 0.12 * sin(uTime * 0.2 + fi)));
    float w = exp(-dot(d, d) * 2.2);
    lab += toOklab(uColors[i % n]) * w;
    total += w;
  }
  return glow(fromOklab(lab / max(total, 0.0001)), min(total, 1.0) * 0.9 * uIntensity * uIntro);
}
"#;

#[component]
pub fn GlowBackground(
    #[prop(optional)] placement: GlowPlacement,
    /// Two to eight CSS colors the scene runs through.
    #[prop(optional)]
    colors: Vec<&'static str>,
    /// How wide the pool of light is.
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
    let placement_value = match placement {
        GlowPlacement::Top => vec![0.0, 1.0],
        GlowPlacement::Bottom => vec![0.0, -1.0],
        GlowPlacement::Center => vec![0.0, 0.0],
        GlowPlacement::Left => vec![-1.0, 0.0],
        GlowPlacement::Right => vec![1.0, 0.0],
    };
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
            name="glow-background"
            speed=speed
            still=8.0
            uniforms=vec![
                ("uPlace", placement_value),
                ("uSize", vec![size as f32]),
                ("uIntensity", vec![intensity as f32]),
            ]
        >
            {children.map(|children| children())}
        </BackgroundCanvas>
    }
}
