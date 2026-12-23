//! A meteor shower: short bright streaks fall on parallel paths, a few at a
//! time, each a hot head with a thinning tail. It is a GLSL scene on Background
//! Canvas, drawn only while it's on screen; with reduced motion it holds one
//! still frame.

use super::background_canvas::{BackgroundCanvas, Fade};
use leptos::prelude::*;


const SCENE: &str = r#"
uniform vec3 uColor;
uniform float uAngle;
uniform float uDensity;
uniform float uLength;
uniform float uIntensity;
vec4 scene(vec2 frag) {
  vec2 c = centered(frag);
  vec2 dir = vec2(cos(uAngle), sin(uAngle));
  float along = dot(c, dir);
  float across = dot(c, vec2(-dir.y, dir.x));
  float lane = 34.0;
  float tails = 0.0;
  float heads = 0.0;
  for (int i = -1; i <= 1; i++) {
    float id = floor(across / lane) + float(i);
    vec3 h = hash32(vec2(id, 3.7));
    // Only a share of the lanes carry a meteor.
    if (h.x > uDensity * 0.55) continue;
    float d = abs(across - (id + 0.5 + (h.y - 0.5) * 0.7) * lane);
    float period = 1400.0 + 1600.0 * h.z;
    float head = mod(uTime * (420.0 + 380.0 * h.y) + h.z * 5000.0, period) - period * 0.5;
    float back = head - along;
    float len = uLength * (160.0 + 220.0 * fract(h.x * 7.0));
    float tail = clamp(1.0 - back / len, 0.0, 1.0) * step(0.0, back);
    float wide = mix(0.3, 1.3, tail);
    tails += smoothstep(wide + 0.9, wide - 0.3, d) * tail * tail;
    heads += exp(-(back * back + d * d) / 14.0);
  }
  return glow(mix(uColor, vec3(1.0), clamp(heads, 0.0, 1.0)), (tails * 0.8 + heads) * uIntensity * uIntro);
}
"#;

#[component]
pub fn MeteorsBackground(
    /// The tails' color, any CSS color.
    #[prop(optional, into)]
    color: Option<String>,
    /// The way they fall, in degrees: 0 is to the right, 270 straight down.
    #[prop(default = 215.0)]
    angle: f64,
    /// How many lanes carry a meteor.
    #[prop(default = 1.0)]
    density: f64,
    /// How long the tails are.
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
                ("uColor", color.unwrap_or_else(|| "#a5b4fc".to_string())),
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
            name="meteors-background"
            speed=speed
            still=5.0
            uniforms=vec![
                ("uAngle", vec![angle.to_radians() as f32]),
                ("uDensity", vec![density as f32]),
                ("uLength", vec![length as f32]),
                ("uIntensity", vec![intensity as f32]),
            ]
        >
            {children.map(|children| children())}
        </BackgroundCanvas>
    }
}
