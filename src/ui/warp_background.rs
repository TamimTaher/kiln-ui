//! Stars stretched into streaks that fly out from the middle of the box, as
//! space looks at a speed it has no business being crossed at. It is a GLSL
//! scene on Background Canvas, drawn only while it's on screen; with reduced
//! motion it holds one still frame.

use super::background_canvas::{BackgroundCanvas, Fade};
use leptos::prelude::*;

const COLORS: [&str; 3] = ["#ffffff", "#93c5fd", "#c4b5fd"];

const SCENE: &str = r#"
uniform vec3 uColors[8];
uniform int uColorsCount;
uniform float uDensity;
uniform float uStretch;
uniform float uIntensity;
vec4 scene(vec2 frag) {
  float side = min(uResolution.x, uResolution.y);
  float px = side / uPixelRatio;
  vec2 lean = (uPointer.xy / uResolution - 0.5) * uPointer.z;
  vec2 p = fitted(frag) - lean * 0.15;
  float r = length(p);
  float turn = atan(p.y, p.x) / TAU;
  float far = length(uResolution) / side * 0.6;
  vec3 light = vec3(0.0);
  for (int l = 0; l < 3; l++) {
    float fl = float(l);
    // The box is cut into a whole number of wedges; each holds one streak.
    float wedges = floor(60.0 * uDensity * (1.0 + 0.5 * fl));
    float id = floor(turn * wedges);
    vec2 h = hash22(vec2(id, fl * 17.0 + 1.0));
    float t = fract(h.x + uTime * (0.25 + 0.2 * h.y) * (1.0 + 0.4 * fl));
    // It speeds up as it flies out, and its tail grows with it.
    float head = t * t * far;
    float tail = head * (1.0 - min(0.5 * uStretch, 0.95) * t);
    float along = smoothstep(tail, head, r) * step(r, head);
    float across = (fract(turn * wedges) - 0.25 - 0.5 * h.y) * TAU * r / wedges * px;
    light += ramp(uColors, uColorsCount, hash21(vec2(id, fl + 5.0))) * along * exp(-across * across / 1.2) * t;
  }
  float amount = max(light.r, max(light.g, light.b));
  return glow(light / max(amount, 0.0001), amount * 1.4 * uIntensity * uIntro);
}
"#;

#[component]
pub fn WarpBackground(
    /// Two to eight CSS colors the streaks pick from.
    #[prop(optional)]
    colors: Vec<&'static str>,
    /// How many streaks there are.
    #[prop(default = 1.0)]
    density: f64,
    /// How long the streaks are.
    #[prop(default = 1.0)]
    stretch: f64,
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
            name="warp-background"
            speed=speed
            still=3.0
            uniforms=vec![
                ("uDensity", vec![density as f32]),
                ("uStretch", vec![stretch as f32]),
                ("uIntensity", vec![intensity as f32]),
            ]
        >
            {children.map(|children| children())}
        </BackgroundCanvas>
    }
}
