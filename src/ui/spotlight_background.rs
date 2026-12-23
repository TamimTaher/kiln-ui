//! A cone of light thrown down into the box from above, sweeping slowly from
//! side to side and turning to follow the pointer. It is a GLSL scene on
//! Background Canvas, drawn only while it's on screen; with reduced motion it
//! holds one still frame.

use super::background_canvas::{BackgroundCanvas, Fade};
use leptos::prelude::*;

/// Where along the top edge the light shines from.
// The docs site doesn't use every variant.
#[allow(dead_code)]
#[derive(Clone, Copy, PartialEq, Default)]
pub enum SpotlightFrom {
    /// From the top left.
    #[default]
    Left,
    /// From the middle of the top edge.
    Center,
    /// From the top right.
    Right,
}

const SCENE: &str = r#"
uniform float uFrom;
uniform vec3 uColor;
uniform float uWidth;
uniform float uIntensity;
vec4 scene(vec2 frag) {
  float side = min(uResolution.x, uResolution.y);
  vec2 box = uResolution / side;
  vec2 p = fitted(frag);
  vec2 source = vec2(uFrom * 0.42 * box.x, 0.5 * box.y + 0.08);
  // Left alone it sweeps; with the pointer over the box it turns to it.
  vec2 target = mix(vec2(0.25 * box.x * sin(uTime * 0.4) - uFrom * 0.1 * box.x, -0.2), (uPointer.xy - 0.5 * uResolution) / side, uPointer.z);
  vec2 ray = p - source;
  float far = length(ray);
  float off = acos(clamp(dot(ray / max(far, 0.0001), normalize(target - source)), -1.0, 1.0));
  float open = 0.2 * uWidth * mix(0.3, 1.0, uIntro);
  float dust = 0.85 + 0.15 * snoise(p * 5.0 + vec2(uTime * 0.1, 0.0));
  float cone = smoothstep(open, open * 0.2, off) * (0.3 + 0.7 * exp(-far * 1.3)) * dust;
  return glow(uColor, cone * 0.8 * uIntensity * uIntro);
}
"#;

#[component]
pub fn SpotlightBackground(
    #[prop(optional)] from: SpotlightFrom,
    /// The light's color, any CSS color.
    #[prop(optional, into)]
    color: Option<String>,
    /// How wide the cone opens.
    #[prop(default = 1.0)]
    width: f64,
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
    let from_value = match from {
        SpotlightFrom::Left => vec![-1.0],
        SpotlightFrom::Center => vec![0.0],
        SpotlightFrom::Right => vec![1.0],
    };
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
            name="spotlight-background"
            speed=speed
            still=2.0
            uniforms=vec![
                ("uFrom", from_value),
                ("uWidth", vec![width as f32]),
                ("uIntensity", vec![intensity as f32]),
            ]
        >
            {children.map(|children| children())}
        </BackgroundCanvas>
    }
}
