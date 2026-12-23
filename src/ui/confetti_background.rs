//! Paper confetti falling without end: small rectangles in your colors that
//! spin, flip over and drift as they come down. It is a GLSL scene on
//! Background Canvas, drawn only while it's on screen; with reduced motion it
//! holds one still frame.

use super::background_canvas::{BackgroundCanvas, Fade};
use leptos::prelude::*;

const COLORS: [&str; 5] = ["#f43f5e", "#f59e0b", "#10b981", "#3b82f6", "#a855f7"];

const SCENE: &str = r#"
uniform vec3 uColors[8];
uniform int uColorsCount;
uniform float uCount;
uniform float uSize;
uniform float uIntensity;
vec4 scene(vec2 frag) {
  vec2 c = centered(frag);
  vec4 sum = vec4(0.0);
  int n = max(uColorsCount, 1);
  for (int l = 0; l < 3; l++) {
    float fl = float(l);
    // Nearer layers are larger and fall faster.
    float depth = 1.0 - 0.25 * fl;
    float cell = 90.0 * depth / sqrt(max(uCount, 0.1));
    vec2 p = c / cell + fl * 9.1;
    p.y += uTime * (0.9 + 0.5 * depth) * 0.6;
    vec2 base = floor(p);
    for (int j = -1; j <= 1; j++) {
      for (int i = -1; i <= 1; i++) {
        vec2 id = base + vec2(i, j);
        vec3 h = hash32(id + fl * 57.0);
        if (h.z < 0.4) continue;
        vec2 at = id + 0.5 + (h.xy - 0.5) * 0.7 + vec2(0.15 * sin(uTime * (1.0 + h.x) + h.y * TAU), 0.0);
        // A piece of paper tumbles: it spins in the plane and flips over, so its width comes and goes.
        vec2 d = rotate(uTime * (1.0 + 2.0 * h.x) * (h.y > 0.5 ? 1.0 : -1.0) + h.z * TAU) * (p - at);
        float flip = cos(uTime * (2.0 + 3.0 * h.y) + h.x * TAU);
        vec2 size = uSize * vec2(0.16, 0.09) * vec2(1.0, max(abs(flip), 0.12));
        float aa = 1.2 / cell;
        float piece = smoothstep(size.x + aa, size.x - aa, abs(d.x)) * smoothstep(size.y + aa, size.y - aa, abs(d.y));
        // Its back is a shade darker.
        vec3 color = uColors[int(h.z * 97.0) % n] * (flip > 0.0 ? 1.0 : 0.72);
        sum = over(paint(color, piece * depth), sum);
      }
    }
  }
  return sum * uIntensity * uIntro;
}
"#;

#[component]
pub fn ConfettiBackground(
    /// Two to eight CSS colors the pieces take.
    #[prop(optional)]
    colors: Vec<&'static str>,
    /// How many pieces there are: 2 packs twice as many in.
    #[prop(default = 1.0)]
    count: f64,
    /// The pieces' size.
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
            name="confetti-background"
            speed=speed
            still=5.0
            uniforms=vec![
                ("uCount", vec![count as f32]),
                ("uSize", vec![size as f32]),
                ("uIntensity", vec![intensity as f32]),
            ]
        >
            {children.map(|children| children())}
        </BackgroundCanvas>
    }
}
