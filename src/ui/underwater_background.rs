//! The view from below the surface: shafts of light fanning down through blue
//! water, a shimmer overhead, and motes drifting up. It is a GLSL scene on
//! Background Canvas, drawn only while it's on screen; with reduced motion it
//! holds one still frame.

use super::background_canvas::{BackgroundCanvas, Fade};
use leptos::prelude::*;

const COLORS: [&str; 4] = ["#7dd3fc", "#0ea5e9", "#0c4a6e", "#082f49"];

const SCENE: &str = r#"
uniform vec3 uColors[8];
uniform int uColorsCount;
uniform float uRays;
uniform float uIntensity;
vec4 scene(vec2 frag) {
  vec2 uv = uvOf(frag);
  float aspect = uResolution.x / uResolution.y;
  vec3 water = ramp(uColors, uColorsCount, 1.0 - uv.y);
  // Shafts of light fan down from a point above the top edge, and sway.
  vec2 from = vec2(0.5 + 0.1 * sin(uTime * 0.05) + (uPointer.x / uResolution.x - 0.5) * 0.2 * uPointer.z, 1.35);
  vec2 d = vec2((uv.x - from.x) * aspect, uv.y - from.y);
  float a = atan(d.x, -d.y);
  float shafts = 0.5 + 0.5 * snoise(vec2(a * 9.0, uTime * 0.15));
  shafts = shafts * shafts * (0.6 + 0.4 * snoise(vec2(a * 23.0 + 5.0, uTime * 0.25)));
  // The light is strong near the surface and lost in the deep.
  float lit = smoothstep(0.0, 1.0, uv.y);
  // A net of ripples just under the surface.
  float ripple = pow(1.0 - abs(snoise(vec2(uv.x * aspect * 5.0 + uTime * 0.2, uv.y * 9.0 - uTime * 0.1))), 6.0) * smoothstep(0.55, 1.0, uv.y);
  // Motes rise slowly, one to a cell.
  vec2 g = vec2(frag.x + 30.0 * uPixelRatio * sin(uTime * 0.2), frag.y - uTime * 12.0 * uPixelRatio) / (uPixelRatio * 60.0);
  vec3 h = hash32(floor(g));
  vec2 m = (fract(g) - 0.5 - (h.xy - 0.5) * 0.7) * 60.0;
  float mote = exp(-dot(m, m) / (1.0 + 4.0 * h.z)) * step(0.5, h.z) * 0.5;
  vec4 body = paint(water, 0.92 * uIntensity * uIntro);
  float light = max(shafts, 0.0) * lit * 0.5 * uRays + ripple * 0.3 + mote * lit;
  return over(glow(vec3(0.85, 0.97, 1.0), light * uIntensity * uIntro), body);
}
"#;

#[component]
pub fn UnderwaterBackground(
    /// Two to eight CSS colors, from the surface down to the deep.
    #[prop(optional)]
    colors: Vec<&'static str>,
    /// How strong the shafts of light are.
    #[prop(default = 1.0)]
    rays: f64,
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
            name="underwater-background"
            speed=speed
            still=9.0
            uniforms=vec![
                ("uRays", vec![rays as f32]),
                ("uIntensity", vec![intensity as f32]),
            ]
        >
            {children.map(|children| children())}
        </BackgroundCanvas>
    }
}
