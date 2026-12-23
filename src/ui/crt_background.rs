//! The face of an old tube screen: scanlines, a faint picture of drifting
//! static, a bright band rolling down it and corners that fall away. It is a
//! GLSL scene on Background Canvas, drawn only while it's on screen; with
//! reduced motion it holds one still frame.

use super::background_canvas::{BackgroundCanvas, Fade};
use leptos::prelude::*;


const SCENE: &str = r#"
uniform vec3 uColor;
uniform float uPitch;
uniform float uCurve;
uniform float uIntensity;
vec4 scene(vec2 frag) {
  // The glass bulges: the picture bends more the nearer the corners.
  vec2 uv = uvOf(frag) * 2.0 - 1.0;
  uv *= 1.0 + uCurve * 0.07 * uv.yx * uv.yx;
  float glass = smoothstep(1.0, 0.985, max(abs(uv.x), abs(uv.y)));
  float row = (uv.y * 0.5 + 0.5) * uResolution.y / uPixelRatio;
  float scan = 0.65 + 0.35 * sin(row / max(uPitch, 2.0) * TAU);
  float picture = 0.35 + 0.25 * fbm(vec2(uv.x * 1.5, uv.y * 3.0 + uTime * 0.2), 3);
  float roll = exp(-pow((fract(uv.y * 0.5 + 0.5 + uTime * 0.1) - 0.5) * 8.0, 2.0)) * 0.22;
  float snow = (hash21(floor(frag / uPixelRatio / 2.0) + floor(uTime * 12.0) * 7.3) - 0.5) * 0.12;
  float corners = 1.0 - 0.25 * dot(uv, uv);
  return glow(uColor, (picture + roll + snow) * scan * corners * glass * uIntensity * uIntro);
}
"#;

#[component]
pub fn CrtBackground(
    /// The phosphor's color, any CSS color.
    #[prop(optional, into)]
    color: Option<String>,
    /// The distance between scanlines, in pixels.
    #[prop(default = 3.0)]
    pitch: f64,
    /// How much the glass bulges.
    #[prop(default = 1.0)]
    curve: f64,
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
            name="crt-background"
            speed=speed
            still=3.0
            uniforms=vec![
                ("uPitch", vec![pitch as f32]),
                ("uCurve", vec![curve as f32]),
                ("uIntensity", vec![intensity as f32]),
            ]
        >
            {children.map(|children| children())}
        </BackgroundCanvas>
    }
}
