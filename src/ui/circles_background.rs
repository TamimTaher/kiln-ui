//! Fine concentric rings around the middle of the box, widening slowly, with a
//! brightness that travels out from ring to ring. It is a GLSL scene on
//! Background Canvas, drawn only while it's on screen; with reduced motion it
//! holds one still frame.

use super::background_canvas::{BackgroundCanvas, Fade};
use leptos::prelude::*;


const SCENE: &str = r#"
uniform vec3 uColor;
uniform float uSpacing;
uniform float uThickness;
uniform float uIntensity;
vec4 scene(vec2 frag) {
  vec2 c = centered(frag);
  float r = length(c);
  float far = 0.5 * length(uResolution) / uPixelRatio;
  float gap = max(uSpacing, 4.0);
  float phase = r / gap - uTime * 0.15;
  // How far this pixel is from the nearest ring, in pixels.
  float d = abs(fract(phase) - 0.5) * gap;
  float line = smoothstep(uThickness * 0.5 + 0.75, uThickness * 0.5 - 0.75, d);
  // The ring keeps its number as it widens, so the brightness passes from ring to ring.
  float ring = floor(phase);
  float beat = 0.3 + 0.7 * pow(0.5 + 0.5 * sin(ring * 0.9 + uTime * 1.2), 3.0);
  vec2 away = (frag - uPointer.xy) / (uPixelRatio * 140.0);
  float near = uPointer.z * exp(-dot(away, away));
  float fade = (1.0 - smoothstep(0.25, 1.0, r / far)) * smoothstep(uIntro * far + 1.0, uIntro * far * 0.6, r);
  return glow(uColor, line * (beat + near) * fade * uIntensity);
}
"#;

#[component]
pub fn CirclesBackground(
    /// The rings' color, any CSS color.
    #[prop(optional, into)]
    color: Option<String>,
    /// The gap between rings, in pixels.
    #[prop(default = 56.0)]
    spacing: f64,
    /// How thick each ring is, in pixels.
    #[prop(default = 1.0)]
    thickness: f64,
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
                ("uColor", color.unwrap_or_else(|| "var(--primary)".to_string())),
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
            name="circles-background"
            speed=speed
            still=4.0
            uniforms=vec![
                ("uSpacing", vec![spacing as f32]),
                ("uThickness", vec![thickness as f32]),
                ("uIntensity", vec![intensity as f32]),
            ]
        >
            {children.map(|children| children())}
        </BackgroundCanvas>
    }
}
