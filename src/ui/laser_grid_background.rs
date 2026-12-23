//! Straight beams of colored light crossing the box at different angles, each
//! swinging slowly, brightest where they cross. It is a GLSL scene on
//! Background Canvas, drawn only while it's on screen; with reduced motion it
//! holds one still frame.

use super::background_canvas::{BackgroundCanvas, Fade};
use leptos::prelude::*;

const COLORS: [&str; 3] = ["#ef4444", "#22c55e", "#3b82f6"];

const SCENE: &str = r#"
uniform vec3 uColors[8];
uniform int uColorsCount;
uniform float uCount;
uniform float uIntensity;
vec4 scene(vec2 frag) {
  float px = min(uResolution.x, uResolution.y) / uPixelRatio;
  vec2 p = fitted(frag);
  int n = max(uColorsCount, 1);
  vec3 light = vec3(0.0);
  for (int i = 0; i < 12; i++) {
    float fi = float(i);
    if (fi >= uCount) break;
    vec2 h = hash22(vec2(fi, 7.0));
    // Each beam has its own angle and swings a little around it.
    float angle = h.x * PI + 0.25 * sin(uTime * (0.1 + 0.2 * h.y) + fi);
    float d = abs(dot(p, vec2(-sin(angle), cos(angle))) - (h.y - 0.5) * 0.8) * px;
    float beam = exp(-d * d / 1.5) + 0.3 * exp(-d / 9.0);
    light += uColors[i % n] * beam * (0.85 + 0.15 * sin(uTime * 5.0 + fi * 2.0));
  }
  float amount = max(light.r, max(light.g, light.b));
  return glow(light / max(amount, 0.0001), amount * uIntensity * uIntro);
}
"#;

#[component]
pub fn LaserGridBackground(
    /// Two to eight CSS colors, one for each beam in turn.
    #[prop(optional)]
    colors: Vec<&'static str>,
    /// How many beams there are, from 1 to 12.
    #[prop(default = 7.0)]
    count: f64,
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
            name="laser-grid-background"
            speed=speed
            still=4.0
            uniforms=vec![
                ("uCount", vec![count as f32]),
                ("uIntensity", vec![intensity as f32]),
            ]
        >
            {children.map(|children| children())}
        </BackgroundCanvas>
    }
}
