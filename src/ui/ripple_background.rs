//! Soft discs of light stacked around the middle of the box, each swelling a
//! beat after the one inside it; a press sends a ring out from under it. It is
//! a GLSL scene on Background Canvas, drawn only while it's on screen; with
//! reduced motion it holds one still frame.

use super::background_canvas::{BackgroundCanvas, Fade};
use leptos::prelude::*;


const SCENE: &str = r#"
uniform vec3 uColor;
uniform float uRings;
uniform float uSize;
uniform float uSpacing;
uniform float uIntensity;
vec4 scene(vec2 frag) {
  vec2 c = centered(frag);
  float r = length(c);
  float count = clamp(floor(uRings + 0.5), 1.0, 12.0);
  float amount = 0.0;
  for (int i = 0; i < 12; i++) {
    float fi = float(i);
    if (fi >= count) break;
    // Each disc swells a beat after the one inside it.
    float radius = (uSize * 0.5 + fi * uSpacing) * (1.0 + 0.05 * sin(uTime * 1.6 - fi * 0.5)) * mix(0.6, 1.0, uIntro);
    float disc = smoothstep(radius + 1.0, radius - 1.0, r);
    float edge = exp(-pow((r - radius) / 1.2, 2.0));
    amount += (disc * 0.07 + edge * 0.25) * (1.0 - fi / count);
  }
  // A press sends one ring out from under the pointer.
  for (int i = 0; i < 4; i++) {
    vec4 press = uPulses[i];
    float d = length(c - (press.xy - 0.5 * uResolution) / uPixelRatio) - press.z * 240.0;
    amount += press.w * exp(-d * d / 60.0) * exp(-press.z * 1.6) * 0.6;
  }
  return glow(uColor, amount * uIntensity * uIntro);
}
"#;

#[component]
pub fn RippleBackground(
    /// The discs' color, any CSS color.
    #[prop(optional, into)]
    color: Option<String>,
    /// How many discs there are, from 1 to 12.
    #[prop(default = 6.0)]
    rings: f64,
    /// The innermost disc's width, in pixels.
    #[prop(default = 120.0)]
    size: f64,
    /// How much wider each disc is than the one inside it, in pixels of radius.
    #[prop(default = 70.0)]
    spacing: f64,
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
            name="ripple-background"
            speed=speed
            still=2.0
            uniforms=vec![
                ("uRings", vec![rings as f32]),
                ("uSize", vec![size as f32]),
                ("uSpacing", vec![spacing as f32]),
                ("uIntensity", vec![intensity as f32]),
            ]
        >
            {children.map(|children| children())}
        </BackgroundCanvas>
    }
}
