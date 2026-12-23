//! A storm at night: every few seconds a forked bolt drops from the top of the
//! box, lights the clouds, flickers once and is gone. It is a GLSL scene on
//! Background Canvas, drawn only while it's on screen; with reduced motion it
//! holds one still frame.

use super::background_canvas::{BackgroundCanvas, Fade};
use leptos::prelude::*;


const SCENE: &str = r#"
uniform vec3 uColor;
uniform float uFrequency;
uniform float uBranches;
uniform float uIntensity;
// Where the bolt is across the box, at a depth y from the top (0 to 1).
float pathAt(float y, float seed) {
  return 0.5 + (hash21(vec2(seed, 1.0)) - 0.5) * 0.5 + (fbm(vec2(y * 3.0, seed * 7.3), 4) * 0.22 + snoise(vec2(y * 17.0, seed)) * 0.01) * smoothstep(0.0, 0.2, y);
}
// A stroke at a distance d from its path (in box heights): a hot core and a halo around it.
float stroke(float d, float core) {
  return smoothstep(core, core * 0.3, d) + 0.3 * exp(-d * 45.0);
}
vec4 scene(vec2 frag) {
  vec2 uv = uvOf(frag);
  float aspect = uResolution.x / uResolution.y;
  float period = 3.6 / max(uFrequency, 0.05);
  float clock = uTime / period;
  float strike = floor(clock);
  float age = fract(clock) * period;
  // Two quick pulses, then the afterglow dies away.
  float flash = exp(-age * 7.0) + 0.6 * exp(-pow((age - 0.16) * 18.0, 2.0));
  float y = 1.0 - uv.y;
  float core = 2.0 * uPixelRatio / uResolution.y;
  float light = stroke(abs(uv.x - pathAt(y, strike)) * aspect, core);
  // Branches leave the bolt partway down, lean to one side and fade out.
  for (int i = 0; i < 3; i++) {
    float fi = float(i);
    if (fi >= uBranches) break;
    vec2 h = hash22(vec2(strike, fi + 3.0));
    float fork = 0.2 + 0.5 * h.x;
    float below = y - fork;
    float lean = (h.y > 0.5 ? 1.0 : -1.0) * (0.25 + 0.3 * h.x);
    float x = pathAt(fork, strike) + below * lean + (fbm(vec2(y * 5.0, strike + fi * 3.0), 3) - fbm(vec2(fork * 5.0, strike + fi * 3.0), 3)) * 0.12;
    light += stroke(abs(uv.x - x) * aspect, core * 0.7) * step(0.0, below) * smoothstep(0.3, 0.0, below) * 0.7;
  }
  // The clouds along the top catch the flash.
  float clouds = (fbm(vec2(uv.x * aspect * 2.0, uv.y * 3.0 + strike), 3) * 0.5 + 0.5) * exp(-y * 3.5);
  float amount = (light * flash + clouds * (0.06 + 0.5 * flash)) * uIntensity * uIntro;
  return glow(mix(uColor, vec3(1.0), clamp(light * flash, 0.0, 1.0) * 0.8), amount);
}
"#;

#[component]
pub fn LightningBackground(
    /// The bolt's color, any CSS color.
    #[prop(optional, into)]
    color: Option<String>,
    /// How often lightning strikes: 2 is twice as often.
    #[prop(default = 1.0)]
    frequency: f64,
    /// How many branches split off the bolt, from 0 to 3.
    #[prop(default = 2.0)]
    branches: f64,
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
                ("uColor", color.unwrap_or_else(|| "#c7d2fe".to_string())),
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
            name="lightning-background"
            speed=speed
            still=0.05
            uniforms=vec![
                ("uFrequency", vec![frequency as f32]),
                ("uBranches", vec![branches as f32]),
                ("uIntensity", vec![intensity as f32]),
            ]
        >
            {children.map(|children| children())}
        </BackgroundCanvas>
    }
}
