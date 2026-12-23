//! A beam of white light enters a glass triangle and leaves it as a fan of the
//! spectrum. It is a GLSL scene on Background Canvas, drawn only while it's on
//! screen; with reduced motion it holds one still frame.

use super::background_canvas::{BackgroundCanvas, Fade};
use leptos::prelude::*;


const SCENE: &str = r#"
uniform vec3 uColor;
uniform float uSize;
uniform float uSpread;
uniform float uIntensity;
// How far a point is from a triangle with sides of 2r: negative inside.
float triangle(vec2 p, float r) {
  const float k = 1.7320508;
  p.x = abs(p.x) - r;
  p.y = p.y + r / k;
  if (p.x + k * p.y > 0.0) p = vec2(p.x - k * p.y, -k * p.x - p.y) / 2.0;
  p.x -= clamp(p.x, -2.0 * r, 0.0);
  return -length(p) * sign(p.y);
}
float segment(vec2 p, vec2 a, vec2 b) {
  vec2 pa = p - a, ba = b - a;
  return length(pa - ba * clamp(dot(pa, ba) / dot(ba, ba), 0.0, 1.0));
}
vec4 scene(vec2 frag) {
  float px = min(uResolution.x, uResolution.y) / uPixelRatio;
  vec2 p = fitted(frag);
  float lean = (uPointer.y / uResolution.y - 0.5) * uPointer.z;
  float r = 0.2 * uSize;
  float sd = triangle(p, r);
  // The middles of the left and right faces: where the beam goes in, and where it comes out.
  vec2 enter = vec2(-0.5 * r, 0.2887 * r);
  vec2 leave = vec2(0.5 * r, 0.2887 * r);
  float glass = exp(-pow(abs(sd) * px / 1.2, 2.0)) * 0.6 + smoothstep(0.0, -0.01, sd) * 0.05;
  float d = segment(p, enter + vec2(-4.0, -1.1), enter) * px;
  float beam = exp(-d * d / 2.5) + 0.25 * exp(-d / 10.0);
  d = segment(p, enter, leave) * px;
  beam += 0.35 * exp(-d * d / 8.0);
  vec3 light = uColor * (glass + beam);
  // The fan: each direction out of the far face is one color of the spectrum.
  vec2 q = p - leave;
  float open = 0.5 * uSpread;
  float t = (0.08 + lean * 0.2 - atan(q.y, q.x)) / open;
  float fan = smoothstep(0.0, 0.08, t) * smoothstep(1.0, 0.92, t) * step(0.0, q.x) * smoothstep(0.0, 0.01, sd);
  fan *= exp(-length(q) * 0.9) * smoothstep(uIntro * 2.0, uIntro * 1.5, length(q)) * (0.9 + 0.1 * sin(t * 40.0 - uTime * 1.5));
  float hue = mix(0.45, 5.3, clamp(t, 0.0, 1.0));
  light += fromOklab(vec3(0.78, 0.17 * cos(hue), 0.17 * sin(hue))) * fan;
  float amount = max(light.r, max(light.g, light.b));
  return glow(light / max(amount, 0.0001), amount * uIntensity * uIntro);
}
"#;

#[component]
pub fn PrismBackground(
    /// The color of the incoming beam and the glass, any CSS color.
    #[prop(optional, into)]
    color: Option<String>,
    /// How large the triangle is.
    #[prop(default = 1.0)]
    size: f64,
    /// How wide the fan of colors opens.
    #[prop(default = 1.0)]
    spread: f64,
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
                ("uColor", color.unwrap_or_else(|| "var(--foreground)".to_string())),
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
            name="prism-background"
            speed=speed
            still=3.0
            uniforms=vec![
                ("uSize", vec![size as f32]),
                ("uSpread", vec![spread as f32]),
                ("uIntensity", vec![intensity as f32]),
            ]
        >
            {children.map(|children| children())}
        </BackgroundCanvas>
    }
}
