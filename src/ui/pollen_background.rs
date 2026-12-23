//! Motes drifting on a breeze, bright where they cross a shaft of sunlight and
//! nearly invisible outside it. It is a GLSL scene on Background Canvas, drawn
//! only while it's on screen; with reduced motion it holds one still frame.

use super::background_canvas::{BackgroundCanvas, Fade};
use leptos::prelude::*;


const SCENE: &str = r#"
uniform vec3 uColor;
uniform float uCount;
uniform float uBeam;
uniform float uIntensity;
vec4 scene(vec2 frag) {
  vec2 uv = uvOf(frag);
  vec2 c = centered(frag);
  // A shaft of light falls across the box from the upper left, uneven along its width.
  float shaft = dot(uv - vec2(0.3, 1.0), normalize(vec2(0.8, 0.6)));
  float beam = exp(-shaft * shaft * 9.0) * (0.75 + 0.25 * snoise(vec2(shaft * 6.0, uTime * 0.05)));
  float specks = 0.0;
  for (int l = 0; l < 3; l++) {
    float fl = float(l);
    float cell = (70.0 + 40.0 * fl) / sqrt(max(uCount, 0.1));
    // Each layer drifts on the breeze, nearer ones faster.
    vec2 p = c / cell + fl * 21.3 + vec2(uTime * 0.03, uTime * 0.012) * (1.0 + fl);
    vec3 h = hash32(floor(p) + fl * 7.0);
    vec2 at = (h.xy - 0.5) * 0.6 + 0.1 * vec2(sin(uTime * 0.5 + h.z * TAU), cos(uTime * 0.4 + h.x * TAU));
    float d = length(fract(p) - 0.5 - at) * cell;
    float r = 1.0 + 2.2 * fl * h.z;
    specks += exp(-d * d / (r * r)) * (0.4 + 0.6 * h.z) / (1.0 + fl * 0.6);
  }
  float lit = mix(1.0, 0.12 + 0.88 * beam, clamp(uBeam, 0.0, 1.0));
  return glow(uColor, (specks * lit + beam * uBeam * 0.1) * uIntensity * uIntro);
}
"#;

#[component]
pub fn PollenBackground(
    /// The light's and the motes' color, any CSS color.
    #[prop(optional, into)]
    color: Option<String>,
    /// How many motes there are: 2 packs twice as many in.
    #[prop(default = 1.0)]
    count: f64,
    /// How strong the shaft of light is; 0 lights the motes evenly.
    #[prop(default = 1.0)]
    beam: f64,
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
                ("uColor", color.unwrap_or_else(|| "#fde68a".to_string())),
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
            name="pollen-background"
            speed=speed
            still=5.0
            uniforms=vec![
                ("uCount", vec![count as f32]),
                ("uBeam", vec![beam as f32]),
                ("uIntensity", vec![intensity as f32]),
            ]
        >
            {children.map(|children| children())}
        </BackgroundCanvas>
    }
}
