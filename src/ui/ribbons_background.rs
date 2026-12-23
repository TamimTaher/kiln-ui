//! Ribbons of color wave across the box and turn as they go, wide and bright
//! face on, thin as a line edge on. It is a GLSL scene on Background Canvas,
//! drawn only while it's on screen; with reduced motion it holds one still
//! frame.

use super::background_canvas::{BackgroundCanvas, Fade};
use leptos::prelude::*;

const COLORS: [&str; 5] = ["#f43f5e", "#f59e0b", "#10b981", "#3b82f6", "#8b5cf6"];

const SCENE: &str = r#"
uniform vec3 uColors[8];
uniform int uColorsCount;
uniform float uCount;
uniform float uWidth;
uniform float uTwist;
uniform float uIntensity;
vec4 scene(vec2 frag) {
  float side = min(uResolution.x, uResolution.y);
  vec2 box = uResolution / side;
  vec2 p = fitted(frag);
  float lean = (uPointer.y / uResolution.y - 0.5) * uPointer.z;
  float x = p.x / box.x;
  float aa = 1.5 / side;
  vec4 sum = vec4(0.0);
  int n = max(uColorsCount, 1);
  for (int i = 0; i < 8; i++) {
    float fi = float(i);
    if (fi >= uCount) break;
    // The ribbon's middle line waves across the box, each at its own pace.
    float mid = (fract(fi * 0.618 + 0.2) - 0.5) * 0.7 * box.y + 0.12 * sin(x * 3.1 + uTime * (0.25 + 0.05 * fi) + fi * 2.0) + 0.05 * sin(x * 7.3 - uTime * 0.3 + fi) + lean * 0.08;
    // It turns as it goes: face on it is wide and bright, edge on it thins to a line.
    float turn = cos(x * 4.0 * uTwist + uTime * 0.4 + fi * 1.3);
    float wide = uWidth * 0.06 * (0.15 + 0.85 * abs(turn));
    float body = smoothstep(wide + aa, wide - aa, abs(p.y - mid));
    vec3 color = uColors[i % n] * mix(0.6, 1.0, 0.5 + 0.5 * turn);
    // A soft highlight along its length.
    color += 0.25 * smoothstep(wide * 0.6, 0.0, abs(p.y - mid + wide * 0.3));
    float reveal = smoothstep(0.0, 0.25, uIntro * 1.3 - (x * 0.5 + 0.5));
    sum = over(paint(min(color, 1.0), body * 0.9 * reveal), sum);
  }
  return sum * uIntensity;
}
"#;

#[component]
pub fn RibbonsBackground(
    /// Two to eight CSS colors, one for each ribbon in turn.
    #[prop(optional)]
    colors: Vec<&'static str>,
    /// How many ribbons there are, from 1 to 8.
    #[prop(default = 5.0)]
    count: f64,
    /// How wide a ribbon is, face on.
    #[prop(default = 1.0)]
    width: f64,
    /// How often a ribbon turns over along its length.
    #[prop(default = 1.0)]
    twist: f64,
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
    let colors = if colors.is_empty() { COLORS.to_vec() } else { colors };
    view! {
        <BackgroundCanvas
            class=class
            colors=vec![
            ]
            fade=fade
            grain=grain
            interactive=interactive
            opacity=opacity
            palettes=vec![
                ("uColors", colors.iter().map(|color| color.to_string()).collect()),
            ]
            paused=paused
            quality=quality
            scene=SCENE
            name="ribbons-background"
            speed=speed
            still=5.0
            uniforms=vec![
                ("uCount", vec![count as f32]),
                ("uWidth", vec![width as f32]),
                ("uTwist", vec![twist as f32]),
                ("uIntensity", vec![intensity as f32]),
            ]
        >
            {children.map(|children| children())}
        </BackgroundCanvas>
    }
}
