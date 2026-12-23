//! A radar screen: a beam sweeping round a set of range rings, leaving a fading
//! wake and lighting up contacts as it passes them. It is a GLSL scene on
//! Background Canvas, drawn only while it's on screen; with reduced motion it
//! holds one still frame.

use super::background_canvas::{BackgroundCanvas, Fade};
use leptos::prelude::*;


const SCENE: &str = r#"
uniform vec3 uColor;
uniform float uRings;
uniform float uContacts;
uniform float uIntensity;
vec4 scene(vec2 frag) {
  float px = min(uResolution.x, uResolution.y) / uPixelRatio;
  vec2 p = fitted(frag);
  float r = length(p);
  float reach = 0.46;
  float dial = smoothstep(reach + 0.004, reach, r);
  float turned = uTime * 0.9;
  // How long ago the beam passed this bearing: 0 just now, up to a whole turn.
  float since = mod(turned - atan(p.y, p.x), TAU);
  float wake = exp(-since * 1.3) * 0.5 + exp(-since * 40.0) * 0.5;
  float count = clamp(floor(uRings + 0.5), 1.0, 10.0);
  float ring = 1.0 - smoothstep(0.0, 1.2, abs(fract(r / reach * count + 0.5) - 0.5) * reach / count * px);
  float axes = 1.0 - smoothstep(0.0, 1.2, min(abs(p.x), abs(p.y)) * px);
  float amount = (ring + axes) * 0.22 + wake * 0.55;
  // Contacts: each lights as the beam crosses it and fades until it returns.
  for (int i = 0; i < 12; i++) {
    float fi = float(i);
    if (fi >= uContacts) break;
    vec2 h = hash22(vec2(fi, 11.0));
    float bearing = h.x * TAU;
    vec2 d = (p - reach * (0.2 + 0.7 * h.y) * vec2(cos(bearing), sin(bearing))) * px;
    amount += exp(-dot(d, d) / 14.0) * exp(-mod(turned - bearing, TAU) * 0.7) * 1.5;
  }
  return glow(uColor, amount * dial * uIntensity * uIntro);
}
"#;

#[component]
pub fn SonarBackground(
    /// The screen's color, any CSS color.
    #[prop(optional, into)]
    color: Option<String>,
    /// How many range rings there are, from 1 to 10.
    #[prop(default = 4.0)]
    rings: f64,
    /// How many contacts are on the dial, from 0 to 12.
    #[prop(default = 6.0)]
    contacts: f64,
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
                ("uColor", color.unwrap_or_else(|| "#22c55e".to_string())),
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
            name="sonar-background"
            speed=speed
            still=3.0
            uniforms=vec![
                ("uRings", vec![rings as f32]),
                ("uContacts", vec![contacts as f32]),
                ("uIntensity", vec![intensity as f32]),
            ]
        >
            {children.map(|children| children())}
        </BackgroundCanvas>
    }
}
