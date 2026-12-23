//! Snow falling in four depths: large soft flakes close by, a fine dust of them
//! far off, all swaying as they come down. It is a GLSL scene on Background
//! Canvas, drawn only while it's on screen; with reduced motion it holds one
//! still frame.

use super::background_canvas::{BackgroundCanvas, Fade};
use leptos::prelude::*;


const SCENE: &str = r#"
uniform vec3 uColor;
uniform float uCount;
uniform float uWind;
uniform float uSize;
uniform float uIntensity;
vec4 scene(vec2 frag) {
  vec2 c = centered(frag);
  float flakes = 0.0;
  for (int l = 0; l < 4; l++) {
    float fl = float(l);
    // The first layer is the nearest: larger flakes that fall faster and are blown further.
    float depth = 1.0 - 0.2 * fl;
    float cell = 80.0 * depth / sqrt(max(uCount, 0.1));
    vec2 p = c / cell + fl * 17.1;
    p.y += uTime * (0.35 + 0.35 * depth);
    p.x -= uTime * uWind * 0.25 * depth;
    vec2 base = floor(p - 0.5);
    for (int j = 0; j < 2; j++) {
      for (int i = 0; i < 2; i++) {
        vec2 id = base + vec2(i, j);
        vec3 h = hash32(id + fl * 43.0);
        // A flake sways as it falls.
        vec2 at = id + 0.5 + (h.xy - 0.5) * 0.6 + vec2(0.18 * sin(uTime * (0.6 + h.z) + h.x * TAU), 0.0);
        float d = length(p - at) * cell;
        float r = uSize * (0.8 + 2.2 * h.z * depth);
        flakes += exp(-d * d / (r * r)) * (0.35 + 0.65 * depth);
      }
    }
  }
  // White on white would vanish: on a light surface the flakes are a soft blue-grey.
  vec3 color = mix(vec3(0.6, 0.68, 0.8), uColor, uDark);
  return glow(color, flakes * uIntensity * uIntro);
}
"#;

#[component]
pub fn SnowBackground(
    /// The flakes' color on a dark surface, any CSS color.
    #[prop(optional, into)]
    color: Option<String>,
    /// How many flakes there are: 2 packs twice as many in.
    #[prop(default = 1.0)]
    count: f64,
    /// How hard the wind pushes the fall sideways; negative blows the other way.
    #[prop(default = 0.0)]
    wind: f64,
    /// The flakes' size.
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
                ("uColor", color.unwrap_or_else(|| "#ffffff".to_string())),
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
            name="snow-background"
            speed=speed
            still=5.0
            uniforms=vec![
                ("uCount", vec![count as f32]),
                ("uWind", vec![wind as f32]),
                ("uSize", vec![size as f32]),
                ("uIntensity", vec![intensity as f32]),
            ]
        >
            {children.map(|children| children())}
        </BackgroundCanvas>
    }
}
