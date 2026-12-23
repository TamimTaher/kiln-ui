//! A night sky in depth, behind whatever you put inside it. Five layers of
//! stars drift at their own pace, twinkle and vary in size, brightness and
//! warmth, over slow clouds of haze; `warp` turns the drift into a flight
//! through them. Stars are light on a dark surface and dark on a light one, and
//! the layers lean with the pointer.

use super::background_canvas::{BackgroundCanvas, Fade, PointerSpring};
use leptos::prelude::*;

pub use super::gravity_stars_background::{GravityStarsBackground, StarCollision, StarGlow, StarGravity};

const HAZE_COLORS: [&str; 2] = ["#5a4dff", "#1f8fff"];

const SCENE: &str = r#"
uniform vec3 uColor;
uniform vec3 uHazeColors[8];
uniform int uHazeColorsCount;
uniform float uDensity;
uniform float uDepth;
uniform float uDirection;
uniform float uGlow;
uniform float uHaze;
uniform float uIntensity;
uniform float uSize;
uniform float uTwinkle;
uniform float uWarmth;
uniform float uWarp;
// The star color in OKLab, kept off the surface: too close to it, its lightness flips.
vec3 legible(vec3 c) {
  vec3 lab = toOklab(c);
  float ground = toOklab(uSurface).x;
  lab.x = mix(lab.x, ground > 0.5 ? 0.2 : 0.97, smoothstep(0.22, 0.1, abs(lab.x - ground)));
  return lab;
}
// One layer of stars. p is in cells, z runs 0 (far) to 1 (near), px is a cell in device pixels.
// A star reaches at most half a cell, so the four nearest cells are all that can touch a pixel.
vec4 stars(vec2 p, float z, float px, float seed, float crowd, mat2 turn, mat3 tones) {
  vec4 sum = vec4(0);
  vec2 base = floor(p - 0.5);
  for (int j = 0; j < 2; j++) {
    for (int i = 0; i < 2; i++) {
      vec2 cell = base + vec2(i, j);
      vec3 h = hash32(cell + seed);
      // A star shows within half a cell of itself: past that, it's skipped before the costly part.
      vec2 gap = p - cell - h.xy;
      if (dot(gap, gap) > 0.25) continue;
      // Back to the screen's axes, in device pixels.
      vec2 d = (gap * turn) * px;
      float dist = length(d);
      // Few bright, many dim.
      float mag = h.z * h.z * h.z;
      float r = uSize * uPixelRatio * mix(0.6, 1.1, z) * (0.7 + 1.5 * mag);
      // A star thinner than a device pixel keeps its light in a wider, dimmer dot.
      float rr = max(r, 0.85);
      // The brightest carry a halo and a thin cross of light.
      float bright = smoothstep(0.4, 1.0, mag) * uGlow;
      // Past its core, and its halo when it has one, nothing of it reaches this pixel.
      if (dist > rr * (bright > 0.0 ? 30.0 : 3.0)) continue;
      vec3 k = hash32(cell * 1.31 + seed + 17.3);
      if (k.z > 0.86) continue;
      float beat = sin(uTime * (0.5 + 1.9 * k.x) + k.y * TAU) * sin(uTime * (0.23 + 0.6 * k.y) + k.x * TAU);
      float b = (0.5 + 0.5 * mag) * (1.0 - uTwinkle * 0.8 * (0.5 + 0.5 * beat)) * (r / rr);
      float core = exp(-dist * dist / (rr * rr));
      float halo = mix(0.25, 0.45, uDark) * exp(-dist / (rr * 2.6));
      float arms = mix(0.3, 0.6, uDark) * exp(-min(abs(d.x), abs(d.y)) / (rr * 0.4) - dist / (rr * 5.0));
      float amount = (core + bright * (halo + arms)) * b * smoothstep(0.5, 0.32, dist / px) * smoothstep(crowd + 0.07, crowd - 0.07, k.z);
      // Most stars keep the base color; some lean blue, some amber.
      float t = fract(k.z * 31.7) * 2.0 - 1.0;
      vec3 tone = mix(tones[0], t > 0.0 ? tones[2] : tones[1], smoothstep(0.2, 1.0, abs(t)) * uWarmth);
      sum += vec4(tone * amount, amount);
    }
  }
  return sum;
}
vec4 scene(vec2 frag) {
  // The sky settles outward as it first shows.
  vec2 p = centered(frag) * mix(1.05, 1.0, uIntro);
  vec2 lean = (uPointer.xy / uResolution - 0.5) * uPointer.z;
  vec2 way = vec2(cos(uDirection), sin(uDirection));
  float drift = uTime * (1.0 - 0.85 * uWarp);
  // The haze: slow clouds in two tones, thicker along a diagonal.
  vec2 hp = fitted(frag) - lean * 0.012 * uDepth - way * drift * 0.004;
  float cloud = fbm(hp * 1.3 + vec2(3.1, 1.7), 3) * 0.5 + 0.5;
  float lane = exp(-pow(dot(hp, vec2(-0.42, 0.91)) * 2.4, 2.0));
  float mist = smoothstep(0.4, 1.15, cloud + lane * 0.5);
  float turn = smoothstep(0.25, 0.75, fbm(hp * 0.9 - vec2(7.3, 2.9), 2) * 0.5 + 0.5);
  vec4 haze = glow(ramp(uHazeColors, uHazeColorsCount, turn), mist * uHaze * uIntensity * uIntro * mix(0.2, 0.3, uDark));
  // The three tones a star can take: the base, a cool one and a warm one.
  vec3 lab = legible(uColor);
  float tinted = mix(lab.x, mix(0.5, 0.86, uDark), 0.7);
  mat3 tones = mat3(fromOklab(lab), fromOklab(vec3(tinted, lab.yz + vec2(-0.03, -0.14))), fromOklab(vec3(tinted, lab.yz + vec2(0.06, 0.12))));
  vec4 sum = vec4(0);
  float spread = clamp(uDepth, 0.0, 1.0);
  float pack = inversesqrt(max(uDensity, 0.05));
  for (int l = 0; l < 5; l++) {
    float fl = float(l);
    // Flying through: each layer comes closer, fades out near and returns far.
    float rest = (fl + 0.5) / 5.0;
    float z = fract(rest + uTime * 0.02 * uWarp);
    float cell = 30.0 * pow(4.6, z) * pack;
    float home = 30.0 * pow(4.6, rest) * pack;
    // Near layers travel faster, and lean further with the pointer.
    float pace = 4.5 * mix(1.0 / home, 1.0 / (64.0 * pack), spread);
    mat2 spin = rotate(fl * 0.71 + 0.4);
    vec2 q = spin * ((p - lean * 26.0 * uDepth * (0.15 + z)) / cell - way * drift * pace) + fl * 13.7;
    float fade = smoothstep(0.0, 0.1, z) * smoothstep(1.0, 0.9, z);
    // More of the faint far stars where the haze is thick.
    float crowd = mix(mix(0.4, 0.9, mist), 0.72, z);
    sum += stars(q, z, cell * uPixelRatio, fl * 37.0, crowd, spin, tones) * fade * mix(0.7, 1.0, z);
  }
  vec3 color = sum.a > 0.0 ? sum.rgb / sum.a : vec3(0);
  vec4 sky = glow(color, sum.a * uIntensity * uIntro * mix(1.2, 1.0, uDark));
  return over(sky, haze);
}
"#;

#[component]
pub fn StarfieldBackground(
    /// The stars' color, any CSS color. The default follows your theme.
    #[prop(optional, into)]
    color: Option<String>,
    /// How many stars there are: 2 packs twice as many into the same box.
    #[prop(default = 1.0)]
    density: f64,
    /// How far apart the layers feel, from 0 (a flat sky) to 1.
    #[prop(default = 0.7)]
    depth: f64,
    /// The way the stars drift, in degrees: 0 is to the right, 90 up.
    #[prop(default = 160.0)]
    direction: f64,
    /// How much of a halo and how long a cross of light the brightest stars carry, from 0 to 1.
    #[prop(default = 0.5)]
    glow: f64,
    /// How strongly the clouds of haze behind the stars show, from 0 to 1.
    #[prop(default = 0.5)]
    haze: f64,
    /// One to four CSS colors the haze runs through, from one cloud to the next.
    #[prop(optional)]
    haze_colors: Vec<&'static str>,
    /// How bright the stars and the haze are.
    #[prop(default = 1.0)]
    intensity: f64,
    /// The stars' size, as a multiplier: 1 keeps the smallest about a pixel wide.
    #[prop(default = 1.0)]
    size: f64,
    /// How much the stars twinkle, from 0 (steady) to 1.
    #[prop(default = 0.5)]
    twinkle: f64,
    /// How much the stars vary in color, from 0 to 1 (blue and amber ones among them).
    #[prop(default = 0.6)]
    warmth: f64,
    /// How much you fly through the stars instead of watching them drift, from 0 to 1.
    #[prop(default = 0.0)]
    warp: f64,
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
    let haze_colors = if haze_colors.is_empty() { HAZE_COLORS.to_vec() } else { haze_colors };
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
                ("uHazeColors", haze_colors.iter().map(|color| color.to_string()).collect()),
            ]
            paused=paused
            quality=quality
            scene=SCENE
            name="starfield-background"
            speed=speed
            still=8.0
            uniforms=vec![
                ("uDensity", vec![density as f32]),
                ("uDepth", vec![depth as f32]),
                ("uDirection", vec![direction.to_radians() as f32]),
                ("uGlow", vec![glow as f32]),
                ("uHaze", vec![haze as f32]),
                ("uIntensity", vec![intensity as f32]),
                ("uSize", vec![size as f32]),
                ("uTwinkle", vec![twinkle as f32]),
                ("uWarmth", vec![warmth as f32]),
                ("uWarp", vec![warp as f32]),
            ]
        >
            {children.map(|children| children())}
        </BackgroundCanvas>
    }
}

const PARALLAX_STARS: &str = r#"
uniform vec3 uStar;
uniform float uFactor;
uniform float uDuration;
vec4 scene(vec2 frag) {
  vec2 screen = frag / uPixelRatio;
  vec2 shift = (uPointer.xy - 0.5 * uResolution) / uPixelRatio * uFactor * uPointer.z;
  float glow = 0.0;
  for (int i = 0; i < 3; i++) {
    float layer = float(i) + 1.0;
    float space = mix(43.0, 89.0, (layer - 1.0) / 2.0);
    // The larger stars move at one-half and one-third of the small stars' rate.
    float climb = uTime * 2000.0 / (uDuration * layer);
    vec2 q = (screen + shift * (0.54 + layer * 0.25) - vec2(0.0, climb)) / space;
    vec2 id = floor(q);
    vec3 point = hash32(id + layer * 27.3);
    vec2 delta = (fract(q) - mix(vec2(0.08), vec2(0.92), point.xy)) * space;
    float radius = layer * 0.5;
    glow += (1.0 - smoothstep(radius - 0.33, radius + 0.66, length(delta))) * (0.32 + point.z * 0.67);
  }
  return paint(uStar, glow * uIntro);
}
"#;

/// Three sizes of stars scroll upward at different paces and lean away from the pointer.
#[component]
pub fn ParallaxStarsBackground(
    #[prop(optional, into)] color: Option<String>,
    /// Distance the view leans as a fraction of the pointer's distance from center.
    #[prop(default = 0.05)] factor: f64,
    /// Seconds for the fastest layer to travel 2000 CSS pixels.
    #[prop(default = 50.0)] duration: f64,
    #[prop(default = PointerSpring { stiffness: 50.0, damping: 20.0 })]
    spring: PointerSpring,
    #[prop(default = true)] pointer_events: bool,
    #[prop(default = Signal::stored(false), into)]
    paused: Signal<bool>,
    #[prop(optional, into)] class: String,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    view! {
        <BackgroundCanvas class=class name="parallax-stars-background" paused=paused
            scene=PARALLAX_STARS interactive=pointer_events pointer_spring=Some(spring) touch_press=pointer_events
            fallback="radial-gradient(circle at center,currentColor 0.7px,transparent 1.3px) 0 0 / 29px 37px"
            colors=vec![("uStar", color.unwrap_or_else(|| "currentColor".to_string()))]
            uniforms=vec![("uFactor", vec![factor.clamp(0.0, 0.25) as f32]), ("uDuration", vec![duration.clamp(3.0, 200.0) as f32])]
        >
            {children.map(|children| children())}
        </BackgroundCanvas>
    }
}
