//! A bar of light hung near the top of the box, with its glow falling in a
//! widening cone beneath it. It is a GLSL scene on Background Canvas, drawn
//! only while it's on screen; with reduced motion it holds one still frame.

use super::background_canvas::{BackgroundCanvas, Fade};
use leptos::prelude::*;


const SCENE: &str = r#"
uniform vec3 uColor;
uniform float uWidth;
uniform float uSpread;
uniform float uIntensity;
vec4 scene(vec2 frag) {
  float side = min(uResolution.x, uResolution.y);
  vec2 box = uResolution / side;
  vec2 p = fitted(frag);
  float lean = (uPointer.x / uResolution.x - 0.5) * uPointer.z;
  float reach = 0.3 * uWidth * mix(0.2, 1.0, uIntro);
  // x from the bar's middle, y how far below the bar.
  vec2 q = vec2(p.x, 0.5 * box.y - 0.14 - p.y);
  float past = max(abs(q.x) - reach, 0.0);
  float px = q.y * side / uPixelRatio;
  float bar = exp(-px * px / 1.5) * smoothstep(reach, reach - 0.02, abs(q.x));
  float halo = exp(-length(vec2(past, q.y)) * 11.0) * 0.5;
  // The cone: as wide as the bar where it starts, wider the further it falls.
  float below = max(q.y, 0.0);
  float wide = reach + below * 0.8 * uSpread;
  float cone = smoothstep(wide, wide * 0.15, abs(q.x - lean * below * 0.5)) * exp(-below * 2.4) * smoothstep(0.0, 0.02, q.y) * 0.6;
  return glow(mixColor(uColor, vec3(1.0), bar * 0.7), (bar + halo + cone) * uIntensity * uIntro);
}
"#;

#[component]
pub fn LampBackground(
    /// The light's color, any CSS color.
    #[prop(optional, into)]
    color: Option<String>,
    /// How wide the bar is.
    #[prop(default = 1.0)]
    width: f64,
    /// How quickly the cone widens as it falls.
    #[prop(default = 1.0)]
    spread: f64,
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
                ("uColor", color.unwrap_or_else(|| "#22d3ee".to_string())),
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
            name="lamp-background"
            speed=speed
            still=3.0
            uniforms=vec![
                ("uWidth", vec![width as f32]),
                ("uSpread", vec![spread as f32]),
                ("uIntensity", vec![intensity as f32]),
            ]
        >
            {children.map(|children| children())}
        </BackgroundCanvas>
    }
}
