//! Liquid metal: a slow, heavy surface that mirrors bands of light and dents
//! under the pointer. It is a GLSL scene on Background Canvas, drawn only while
//! it's on screen; with reduced motion it holds one still frame.

use super::background_canvas::{BackgroundCanvas, Fade};
use leptos::prelude::*;


const SCENE: &str = r#"
uniform vec3 uColor;
uniform float uScale;
uniform float uIntensity;
float surfaceAt(vec2 p) {
  float t = uTime * 0.08;
  vec2 q = p + 0.35 * vec2(snoise(p * 0.8 + vec2(t, 1.7)), snoise(p * 0.8 + vec2(4.1, -t)));
  return snoise(q * 1.2 + t * 0.5) + 0.35 * snoise(q * 2.6 - t);
}
vec4 scene(vec2 frag) {
  vec2 p = fitted(frag) * uScale;
  // The pointer presses a dent into the surface.
  vec2 away = (frag - uPointer.xy) / (uPixelRatio * 180.0);
  vec2 dent = uPointer.z * 1.5 * exp(-dot(away, away)) * away;
  // The slope of the surface, from two nearby heights.
  float e = 0.01;
  float h = surfaceAt(p);
  vec2 slope = vec2(surfaceAt(p + vec2(e, 0.0)) - h, surfaceAt(p + vec2(0.0, e)) - h) / e + dent;
  vec3 n = normalize(vec3(-slope * 0.35, 1.0));
  // A mirror shows its surroundings: here a sky of soft bands, bent by the slope.
  float sky = 0.5 + 0.5 * sin(n.y * 7.0 + n.x * 3.0 + h * 1.5);
  float spec = pow(max(dot(n, normalize(vec3(-0.4, 0.6, 0.7))), 0.0), 40.0);
  vec3 metal = mix(uColor * 0.12, uColor, smoothstep(0.1, 0.95, sky)) + spec * 0.6;
  return paint(clamp(metal, 0.0, 1.0), uIntensity * uIntro);
}
"#;

#[component]
pub fn MercuryBackground(
    /// The metal's tint, any CSS color.
    #[prop(optional, into)]
    color: Option<String>,
    /// The size of the swells: higher is finer.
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
    view! {
        <BackgroundCanvas
            class=class
            colors=vec![
                ("uColor", color.unwrap_or_else(|| "#d5dbe6".to_string())),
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
            name="mercury-background"
            speed=speed
            still=5.0
            uniforms=vec![
                ("uScale", vec![scale as f32]),
                ("uIntensity", vec![intensity as f32]),
            ]
        >
            {children.map(|children| children())}
        </BackgroundCanvas>
    }
}
