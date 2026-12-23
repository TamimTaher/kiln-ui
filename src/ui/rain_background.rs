//! Rain falling on a slant in three depths: thin near streaks that streak past,
//! and finer, slower ones behind them. It is a GLSL scene on Background Canvas,
//! drawn only while it's on screen; with reduced motion it holds one still
//! frame.

use super::background_canvas::{BackgroundCanvas, Fade};
use leptos::prelude::*;


const SCENE: &str = r#"
uniform vec3 uColor;
uniform float uSlant;
uniform float uDensity;
uniform float uLength;
uniform float uIntensity;
vec4 scene(vec2 frag) {
  // Turned so that y runs along the fall.
  vec2 p = rotate(-uSlant) * centered(frag);
  float amount = 0.0;
  for (int l = 0; l < 3; l++) {
    float fl = float(l);
    // The first layer is the nearest: longer, faster streaks, further apart.
    float depth = 1.0 - 0.3 * fl;
    float lane = 22.0 * depth / max(uDensity, 0.1);
    vec3 h = hash32(vec2(floor(p.x / lane) + fl * 100.0, 5.0));
    float x = (fract(p.x / lane) - 0.5 - (h.x - 0.5) * 0.7) * lane;
    float period = 260.0 + 300.0 * h.y;
    // The pattern slides down the lane; a streak leads with its lower end and fades up its length.
    float y = mod(p.y + uTime * (900.0 + 500.0 * h.z) * depth + h.y * 999.0, period);
    float len = uLength * 70.0 * depth * (0.5 + h.z);
    float tail = clamp(1.0 - y / len, 0.0, 1.0);
    float wide = 0.6 * depth;
    amount += smoothstep(wide + 0.7, wide - 0.2, abs(x)) * tail * depth * 0.8;
  }
  return glow(uColor, amount * uIntensity * uIntro);
}
"#;

#[component]
pub fn RainBackground(
    /// The rain's color, any CSS color.
    #[prop(optional, into)]
    color: Option<String>,
    /// How far the rain leans from straight down, in degrees.
    #[prop(default = 12.0)]
    slant: f64,
    /// How close together the streaks fall.
    #[prop(default = 1.0)]
    density: f64,
    /// How long the streaks are.
    #[prop(default = 1.0)]
    length: f64,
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
                ("uColor", color.unwrap_or_else(|| "#bfdbfe".to_string())),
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
            name="rain-background"
            speed=speed
            still=5.0
            uniforms=vec![
                ("uSlant", vec![slant.to_radians() as f32]),
                ("uDensity", vec![density as f32]),
                ("uLength", vec![length as f32]),
                ("uIntensity", vec![intensity as f32]),
            ]
        >
            {children.map(|children| children())}
        </BackgroundCanvas>
    }
}
