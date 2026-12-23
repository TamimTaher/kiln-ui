//! Raindrops on still water: rings open where each one lands, widen, fade and
//! cross one another, and a press drops one of your own. It is a GLSL scene on
//! Background Canvas, drawn only while it's on screen; with reduced motion it
//! holds one still frame.

use super::background_canvas::{BackgroundCanvas, Fade};
use leptos::prelude::*;


const SCENE: &str = r#"
uniform vec3 uColor;
uniform float uFrequency;
uniform float uSize;
uniform float uIntensity;
// The rings of a drop that landed at `at`, `age` seconds ago.
float rings(vec2 c, vec2 at, float age) {
  if (age < 0.0 || age > 4.0) return 0.0;
  float d = length(c - at);
  float radius = age * 70.0 * uSize;
  float wide = 2.0 + age * 3.0;
  float fade = 1.0 - age / 4.0;
  float outer = exp(-pow((d - radius) / wide, 2.0));
  float inner = 0.5 * exp(-pow((d - radius * 0.6) / wide, 2.0));
  return (outer + inner) * fade * fade;
}
vec4 scene(vec2 frag) {
  vec2 box = 0.5 * uResolution / uPixelRatio;
  vec2 c = centered(frag);
  float amount = 0.0;
  for (int i = 0; i < 10; i++) {
    float fi = float(i);
    if (fi >= 5.0 * uFrequency) break;
    // Each drop has a turn of 4.4 seconds, and lands somewhere new on every turn.
    float clock = uTime / 4.4 + fi * 0.37;
    vec2 h = hash22(vec2(floor(clock), fi));
    amount += rings(c, (h - 0.5) * 1.8 * box, fract(clock) * 4.4);
  }
  // A press is a drop under the pointer.
  for (int i = 0; i < 4; i++) {
    vec4 press = uPulses[i];
    amount += press.w * rings(c, (press.xy - 0.5 * uResolution) / uPixelRatio, press.z);
  }
  return glow(uColor, amount * 0.7 * uIntensity * uIntro);
}
"#;

#[component]
pub fn DropsBackground(
    /// The rings' color, any CSS color.
    #[prop(optional, into)]
    color: Option<String>,
    /// How many drops are falling: 2 is twice as many.
    #[prop(default = 1.0)]
    frequency: f64,
    /// How far the rings spread.
    #[prop(default = 1.0)]
    size: f64,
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
            name="drops-background"
            speed=speed
            still=7.0
            uniforms=vec![
                ("uFrequency", vec![frequency as f32]),
                ("uSize", vec![size as f32]),
                ("uIntensity", vec![intensity as f32]),
            ]
        >
            {children.map(|children| children())}
        </BackgroundCanvas>
    }
}
