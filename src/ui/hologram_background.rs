//! Holographic foil: hues that turn with place and with the pointer's tilt,
//! crossed by bright bands and fine embossed lines. It is a GLSL scene on
//! Background Canvas, drawn only while it's on screen; with reduced motion it
//! holds one still frame.

use super::background_canvas::{BackgroundCanvas, Fade};
use leptos::prelude::*;


const SCENE: &str = r#"
uniform float uScale;
uniform float uChroma;
uniform float uIntensity;
vec4 scene(vec2 frag) {
  vec2 p = fitted(frag) * uScale;
  vec2 tilt = (uPointer.xy / uResolution - 0.5) * uPointer.z;
  // The hue turns with place, with a slow ripple in the foil, and with how the foil is tilted.
  float fold = snoise(p * 1.3 + uTime * 0.05);
  float hue = (p.x * 1.6 + p.y * 0.9 + fold * 0.6 + tilt.x * 2.5 + tilt.y * 1.5 + uTime * 0.03) * TAU;
  vec3 color = fromOklab(vec3(mix(0.8, 0.72, uDark), uChroma * cos(hue), uChroma * sin(hue)));
  // Bright bands where the foil faces the light, and the fine lines of its embossing.
  float sheen = pow(0.5 + 0.5 * sin(hue * 2.0 + fold * 3.0), 6.0);
  float lines = 0.9 + 0.1 * sin((frag.x + frag.y) / uPixelRatio * 1.2);
  color = mix(color, vec3(1.0), sheen * 0.55);
  return paint(color * lines, (0.6 + 0.4 * sheen) * uIntensity * uIntro);
}
"#;

#[component]
pub fn HologramBackground(
    /// How many turns of the spectrum cross the box.
    #[prop(default = 1.0)]
    scale: f64,
    /// How saturated the foil is, in OKLCH chroma.
    #[prop(default = 0.13)]
    chroma: f64,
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
            name="hologram-background"
            speed=speed
            still=5.0
            uniforms=vec![
                ("uScale", vec![scale as f32]),
                ("uChroma", vec![chroma as f32]),
                ("uIntensity", vec![intensity as f32]),
            ]
        >
            {children.map(|children| children())}
        </BackgroundCanvas>
    }
}
