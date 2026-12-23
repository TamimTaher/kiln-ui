//! A small solar system: hairline orbits around a warm star, each with a planet
//! that leaves a fading arc behind it. It is a GLSL scene on Background Canvas,
//! drawn only while it's on screen; with reduced motion it holds one still
//! frame.

use super::background_canvas::{BackgroundCanvas, Fade};
use leptos::prelude::*;

const COLORS: [&str; 5] = ["#fbbf24", "#34d399", "#60a5fa", "#f472b6", "#a78bfa"];

const SCENE: &str = r#"
uniform vec3 uColors[8];
uniform int uColorsCount;
uniform float uCount;
uniform float uTilt;
uniform float uIntensity;
vec4 scene(vec2 frag) {
  vec2 lean = (uPointer.xy / uResolution - 0.5) * uPointer.z;
  vec2 p = rotate(-0.25) * (fitted(frag) - lean * 0.03);
  float squash = max(1.0 - 0.8 * uTilt, 0.08);
  vec2 q = vec2(p.x, p.y / squash);
  float r = length(q);
  float a = atan(q.y, q.x);
  float hair = fwidth(r) * 1.2;
  float lines = 0.0;
  vec4 planets = vec4(0.0);
  int n = max(uColorsCount, 1);
  for (int i = 0; i < 8; i++) {
    float fi = float(i);
    if (fi >= uCount) break;
    float orbit = 0.12 + 0.07 * fi;
    // Inner planets go round faster than outer ones.
    float at = uTime * 0.5 / (1.0 + fi * 0.7) + fi * 2.1;
    // The orbit is a hairline, brighter just behind its planet.
    float behind = mod(at - a, TAU) / TAU;
    lines += smoothstep(hair, 0.0, abs(r - orbit)) * (0.25 + 0.75 * pow(1.0 - behind, 6.0)) * step(orbit, uIntro * 0.8);
    float size = 0.006 + 0.004 * fract(fi * 0.618);
    float d = length(p - vec2(orbit * cos(at), orbit * sin(at) * squash));
    float amount = exp(-d * d / (size * size)) + 0.3 * exp(-d / (size * 4.0));
    planets += vec4(uColors[i % n] * amount, amount);
  }
  float star = exp(-dot(p, p) * 900.0) + 0.25 * exp(-length(p) * 14.0);
  vec3 color = planets.a > 0.0 ? planets.rgb / planets.a : vec3(0.0);
  vec4 light = over(glow(color, planets.a * uIntensity * uIntro), glow(vec3(1.0, 0.86, 0.6), star * uIntensity * uIntro));
  return over(light, paint(vec3(uDark), lines * 0.35 * uIntensity));
}
"#;

#[component]
pub fn OrbitsBackground(
    /// Two to eight CSS colors, one for each planet in turn.
    #[prop(optional)]
    colors: Vec<&'static str>,
    /// How many orbits there are, from 1 to 8.
    #[prop(default = 5.0)]
    count: f64,
    /// How far the system is tilted away, from 0 (seen from above) to 1.
    #[prop(default = 0.6)]
    tilt: f64,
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
            name="orbits-background"
            speed=speed
            still=6.0
            uniforms=vec![
                ("uCount", vec![count as f32]),
                ("uTilt", vec![tilt as f32]),
                ("uIntensity", vec![intensity as f32]),
            ]
        >
            {children.map(|children| children())}
        </BackgroundCanvas>
    }
}
