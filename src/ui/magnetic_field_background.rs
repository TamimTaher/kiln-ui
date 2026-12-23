//! The lines of force between two poles, drawn as fine curves that arc from one
//! to the other, with light traveling along them. It is a GLSL scene on
//! Background Canvas, drawn only while it's on screen; with reduced motion it
//! holds one still frame.

use super::background_canvas::{BackgroundCanvas, Fade};
use leptos::prelude::*;


const SCENE: &str = r#"
uniform vec3 uColor;
uniform float uLines;
uniform float uIntensity;
vec4 scene(vec2 frag) {
  float side = min(uResolution.x, uResolution.y);
  vec2 p = fitted(frag);
  vec2 home = 0.28 * vec2(cos(uTime * 0.15), sin(uTime * 0.15));
  vec2 north = mix(home, (uPointer.xy - 0.5 * uResolution) / side, uPointer.z);
  vec2 a = p - north, b = p + home;
  float ra = max(dot(a, a), 0.00001), rb = max(dot(b, b), 0.00001);
  float count = clamp(floor(uLines + 0.5), 4.0, 64.0);
  // A line of force keeps the same difference between the two poles' bearings.
  float v = (atan(a.y, a.x) - atan(b.y, b.x)) / TAU * count;
  // How fast that changes across one pixel, worked out by hand so no seam shows.
  float w = length(vec2(-a.y / ra + b.y / rb, a.x / ra - b.x / rb)) / TAU * count / side * 1.5;
  float line = smoothstep(w, 0.0, abs(fract(v) - 0.5)) * (1.0 - smoothstep(0.12, 0.4, w));
  // Light travels along the lines, from the first pole to the second.
  float travel = 0.45 + 0.55 * pow(0.5 + 0.5 * sin(4.0 * log(ra / rb) + uTime * 2.0), 3.0);
  float poles = exp(-ra * 900.0) + exp(-rb * 900.0);
  return glow(uColor, (line * travel * 0.8 + poles) * uIntensity * uIntro);
}
"#;

#[component]
pub fn MagneticFieldBackground(
    /// The lines' color, any CSS color.
    #[prop(optional, into)]
    color: Option<String>,
    /// How many lines leave a pole, from 4 to 64.
    #[prop(default = 24.0)]
    lines: f64,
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
            name="magnetic-field-background"
            speed=speed
            still=4.0
            uniforms=vec![
                ("uLines", vec![lines as f32]),
                ("uIntensity", vec![intensity as f32]),
            ]
        >
            {children.map(|children| children())}
        </BackgroundCanvas>
    }
}
