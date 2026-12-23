//! Rings spreading from a few moving points and crossing: bright where two
//! crests meet, dark where a crest meets a trough. It is a GLSL scene on
//! Background Canvas, drawn only while it's on screen; with reduced motion it
//! holds one still frame.

use super::background_canvas::{BackgroundCanvas, Fade};
use leptos::prelude::*;


const SCENE: &str = r#"
uniform vec3 uColor;
uniform float uSources;
uniform float uWavelength;
uniform float uIntensity;
vec4 scene(vec2 frag) {
  vec2 c = centered(frag);
  vec2 box = 0.5 * uResolution / uPixelRatio;
  float count = clamp(floor(uSources + 0.5), 2.0, 6.0);
  float sum = 0.0;
  for (int i = 0; i < 6; i++) {
    float fi = float(i);
    if (fi >= count) break;
    vec2 at = box * 0.6 * vec2(sin(uTime * (0.11 + 0.03 * fi) + fi * 2.1), cos(uTime * (0.09 + 0.04 * fi) + fi * 1.3));
    if (i == 0) at = mix(at, (uPointer.xy - 0.5 * uResolution) / uPixelRatio, uPointer.z);
    sum += sin(length(c - at) / max(uWavelength, 4.0) * TAU - uTime * 2.0);
  }
  return glow(uColor, pow(0.5 + 0.5 * sum / count, 2.0) * 0.8 * uIntensity * uIntro);
}
"#;

#[component]
pub fn InterferenceBackground(
    /// The color of the bright fringes, any CSS color.
    #[prop(optional, into)]
    color: Option<String>,
    /// How many points send out rings, from 2 to 6.
    #[prop(default = 3.0)]
    sources: f64,
    /// The distance from one ring to the next, in pixels.
    #[prop(default = 36.0)]
    wavelength: f64,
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
            name="interference-background"
            speed=speed
            still=4.0
            uniforms=vec![
                ("uSources", vec![sources as f32]),
                ("uWavelength", vec![wavelength as f32]),
                ("uIntensity", vec![intensity as f32]),
            ]
        >
            {children.map(|children| children())}
        </BackgroundCanvas>
    }
}
