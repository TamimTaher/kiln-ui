//! Shells climb from the bottom of the box and break into rings of sparks that
//! spread, sink and fade, and a press fires one of your own. It is a GLSL scene
//! on Background Canvas, drawn only while it's on screen; with reduced motion
//! it holds one still frame.

use super::background_canvas::{BackgroundCanvas, Fade};
use leptos::prelude::*;

const COLORS: [&str; 5] = ["#f43f5e", "#fbbf24", "#34d399", "#60a5fa", "#c084fc"];

const SCENE: &str = r#"
uniform vec3 uColors[8];
uniform int uColorsCount;
uniform float uFrequency;
uniform float uSize;
uniform float uIntensity;
uniform float uCircle;
uniform vec2 uRocketSpeed;
uniform vec2 uRocketSize;
uniform vec2 uParticleSpeed;
uniform vec2 uParticleSize;
// One burst at `center`, `age` seconds after it broke: sparks fly out, slow, sink and fade.
vec4 burst(vec2 c, vec2 center, float age, float seed, vec3 color) {
  if (age < 0.0 || age > 2.4) return vec4(0.0);
  float fade = 1.0 - age / 2.4;
  float reach = uSize * 150.0 * (1.0 - exp(-age * 2.2));
  float sparks = 0.0;
  int count = uCircle > 0.5 ? 60 : 26;
  vec2 away = c - center;
  if (length(away) > reach * (uCircle > 0.5 ? 2.3 : 1.0) + 26.0 * age * age + 36.0) return vec4(0.0);
  for (int i = 0; i < 60; i++) {
    if (i >= count) break;
    float fi = float(i);
    vec2 h = hash22(vec2(fi, seed));
    float a = (fi + h.x) / float(count) * TAU;
    float pace = mix(1.0, mix(uParticleSpeed.x, uParticleSpeed.y, h.x) / 5.0, uCircle);
    float radius = mix(1.0, mix(uParticleSize.x, uParticleSize.y, h.y) / 4.0, uCircle);
    vec2 at = center + vec2(cos(a), sin(a)) * reach * pace * (0.55 + 0.45 * h.y) - vec2(0.0, 26.0 * age * age);
    vec2 d = c - at;
    sparks += exp(-dot(d, d) / ((3.0 + 6.0 * fade) * radius * radius)) * (0.6 + 0.4 * sin(age * 30.0 + fi * 2.0));
  }
  float amount = sparks * fade * fade + exp(-dot(away, away) / 5000.0) * exp(-age * 9.0);
  return vec4(color * amount, amount);
}
vec4 rocket(vec2 c, vec2 center, vec2 from, float age, float seed, vec3 color) {
  vec2 tunings = hash22(vec2(seed, 2.17));
  float launch = mix(0.7, 4.2 / max(1.0, mix(uRocketSpeed.x, uRocketSpeed.y, tunings.x)), uCircle);
  float width = mix(1.0, mix(uRocketSize.x, uRocketSize.y, tunings.y) / 4.0, uCircle);
  float climb = clamp(age / launch, 0.0, 1.0);
  vec2 gap = c - mix(from, center, 1.0 - (1.0 - climb) * (1.0 - climb));
  float trail = exp(-gap.x * gap.x / (3.0 * width * width)) * exp(-max(-gap.y, 0.0) / 30.0) * step(gap.y, 2.0) * step(age, launch) * 0.7;
  return vec4(color * trail, trail) + burst(c, center, age - launch, seed, color);
}
vec4 scene(vec2 frag) {
  vec2 box = 0.5 * uResolution / uPixelRatio;
  vec2 c = centered(frag);
  vec4 sum = vec4(0.0);
  int n = max(uColorsCount, 1);
  float period = 3.2 / max(uFrequency, 0.05);
  for (int k = 0; k < 4; k++) {
    float fk = float(k);
    float clock = uTime / period + fk * 0.27;
    float shot = floor(clock);
    float age = fract(clock) * period;
    vec3 h = hash32(vec2(shot, fk * 9.0 + 2.0));
    vec2 center = vec2((h.x - 0.5) * 1.5, 0.1 + 0.6 * h.y) * box;
    vec3 color = uColors[int(h.z * 97.0) % n];
    sum += rocket(c, center, vec2(center.x, -box.y), age, shot + fk * 31.0, color);
  }
  // A press aims a rocket in the circle variant; the standard show opens a burst directly.
  for (int i = 0; i < 4; i++) {
    vec4 press = uPulses[i];
    if (press.w < 0.5) continue;
    vec2 at = (press.xy - 0.5 * uResolution) / uPixelRatio;
    float seed = 5.0 + float(i) * 13.0;
    sum += uCircle > 0.5
      ? rocket(c, at, vec2(at.x * 0.54, -box.y), press.z, seed, uColors[i % n])
      : burst(c, at, press.z, seed, uColors[i % n]);
  }
  vec3 color = sum.a > 0.0 ? sum.rgb / sum.a : vec3(0.0);
  return glow(mix(color, vec3(1.0), clamp(sum.a - 1.0, 0.0, 0.5)), sum.a * uIntensity * uIntro);
}
"#;

/// Optional independent rocket and spark controls for the round firework show.
/// Each pair is the lower and upper value, in the order the launch samples them.
#[derive(Clone, Copy)]
pub struct FireworksCircle {
    pub rocket_speed: [f32; 2],
    pub rocket_size: [f32; 2],
    pub particle_speed: [f32; 2],
    pub particle_size: [f32; 2],
}

impl Default for FireworksCircle {
    fn default() -> Self {
        Self {
            rocket_speed: [4.0, 8.0],
            rocket_size: [2.0, 5.0],
            particle_speed: [2.0, 7.0],
            particle_size: [1.0, 5.0],
        }
    }
}

#[component]
pub fn FireworksBackground(
    /// Two to eight CSS colors the bursts take.
    #[prop(optional)]
    colors: Vec<&'static str>,
    /// How often shells go up: 2 is twice as often.
    #[prop(default = 1.0)]
    frequency: f64,
    /// How large a burst grows.
    #[prop(default = 1.0)]
    size: f64,
    /// How strongly it shows over the surface.
    #[prop(default = 1.0)]
    intensity: f64,
    /// Opt into circular bursts and independently configured rockets and sparks.
    #[prop(optional)]
    circle: Option<FireworksCircle>,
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
    let tuning = circle.unwrap_or_default();
    let as_range = |pair: [f32; 2]| pair.map(|value| value.clamp(1.0, 11.0)).to_vec();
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
            touch_press=circle.is_some()
            scene=SCENE
            name="fireworks-background"
            speed=speed
            still=2.2
            uniforms=vec![
                ("uFrequency", vec![frequency as f32]),
                ("uSize", vec![size as f32]),
                ("uIntensity", vec![intensity as f32]),
                ("uCircle", vec![if circle.is_some() { 1.0 } else { 0.0 }]),
                ("uRocketSpeed", as_range(tuning.rocket_speed)),
                ("uRocketSize", as_range(tuning.rocket_size)),
                ("uParticleSpeed", as_range(tuning.particle_speed)),
                ("uParticleSize", as_range(tuning.particle_size)),
            ]
        >
            {children.map(|children| children())}
        </BackgroundCanvas>
    }
}
