//! Bubbles rise through the box, wobbling as they go: thin walls, a small
//! highlight, nothing inside. It is a GLSL scene on Background Canvas, drawn
//! only while it's on screen; with reduced motion it holds one still frame.

use super::background_canvas::{BackgroundCanvas, Fade, PointerSpring};
use leptos::prelude::*;


const SCENE: &str = r#"
uniform vec3 uColor;
uniform float uCount;
uniform float uSize;
uniform float uIntensity;
vec4 scene(vec2 frag) {
  vec2 c = centered(frag);
  float walls = 0.0;
  float shine = 0.0;
  for (int l = 0; l < 2; l++) {
    float fl = float(l);
    float cell = (150.0 - 50.0 * fl) / sqrt(max(uCount, 0.1));
    vec2 p = c / cell + fl * 13.7;
    p.y -= uTime * (0.18 + 0.1 * fl);
    vec2 base = floor(p);
    for (int j = -1; j <= 1; j++) {
      for (int i = -1; i <= 1; i++) {
        vec2 id = base + vec2(i, j);
        vec3 h = hash32(id + fl * 31.0);
        if (h.z < 0.35) continue;
        // It wobbles from side to side as it rises.
        vec2 at = id + 0.5 + vec2((h.x - 0.5) * 0.6 + 0.1 * sin(uTime * (0.8 + h.y) + h.x * TAU), (h.y - 0.5) * 0.6);
        float r = uSize * (0.1 + 0.2 * h.z * h.z);
        vec2 d = p - at;
        float dist = length(d);
        float aa = 1.5 / cell;
        float film = smoothstep(r + aa, r - aa, dist);
        // A thin wall, thicker toward the bottom, and a small highlight up and to the left.
        walls += film * (0.06 + smoothstep(r * 0.72, r, dist) * (0.6 + 0.4 * smoothstep(-r, r, -d.y)));
        vec2 spot = d - r * vec2(-0.38, 0.4);
        shine += film * exp(-dot(spot, spot) / (r * r * 0.03));
      }
    }
  }
  vec3 color = mix(uColor, vec3(1.0), clamp(shine, 0.0, 1.0) * 0.8);
  return glow(color, (walls + shine * 0.8) * uIntensity * uIntro);
}
"#;

#[component]
pub fn BubblesBackground(
    /// The bubbles' color, any CSS color.
    #[prop(optional, into)]
    color: Option<String>,
    /// How many bubbles there are: 2 packs twice as many in.
    #[prop(default = 1.0)]
    count: f64,
    /// The bubbles' size.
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
    view! {
        <BackgroundCanvas
            class=class
            colors=vec![
                ("uColor", color.unwrap_or_else(|| "#7dd3fc".to_string())),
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
            name="bubbles-background"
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

const GRADIENT_BUBBLES: &str = r#"
uniform vec3 uPalette[8];
uniform int uPaletteCount;
uniform float uInteractive;
vec2 bubbleAt(int i, vec2 box) {
  if (i == 0) return vec2(-0.2 * box.x, 90.0 * sin(uTime * TAU / 30.0));
  if (i == 1) return vec2(95.0 * sin(uTime * TAU / 40.0), 0.27 * box.y);
  float n = float(i);
  float time = uTime * TAU / (i == 3 ? -40.0 : 20.0) + n * 1.61;
  return box * vec2(0.13 * cos(n) + 0.32 * cos(time), 0.12 * sin(n) + 0.35 * sin(time));
}
vec4 scene(vec2 frag) {
  vec2 box = uResolution / uPixelRatio;
  vec2 point = centered(frag);
  float spread = max(min(box.x, box.y), 150.0);
  vec3 tint = vec3(0.0);
  float amount = 0.0;
  int colors = max(uPaletteCount, 1);
  for (int i = 0; i < 6; i++) {
    if (i == 5 && uInteractive < 0.5) break;
    vec2 at = i == 5 ? (uPointer.xy - uResolution * 0.5) / uPixelRatio * uPointer.z : bubbleAt(i, box);
    vec2 d = (point - at) / spread;
    float weight = exp(-dot(d, d) * (i == 5 ? 13.0 : 10.0));
    tint += uPalette[i % colors] * weight;
    amount += weight;
  }
  vec3 color = tint / max(amount, 1e-4);
  return paint(color, (1.0 - exp(-amount * 1.3)) * uIntro);
}
"#;

/// Slow color orbits with an optional pointer-following bubble.
#[component]
pub fn GradientBubblesBackground(
    /// Palette for the five orbiting bubbles and the pointer bubble.
    #[prop(default = vec!["#3a7bf3", "#d275eb", "#34bfc5", "#ee6f7e", "#e0b45f", "#9764e9"])]
    colors: Vec<&'static str>,
    #[prop(optional)]
    interactive: bool,
    #[prop(default = PointerSpring { stiffness: 100.0, damping: 20.0 })]
    spring: PointerSpring,
    #[prop(default = Signal::stored(false), into)]
    paused: Signal<bool>,
    #[prop(optional, into)] class: String,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    let colors: Vec<_> = colors.into_iter().map(str::to_owned).collect();
    view! {
        <BackgroundCanvas class=class name="gradient-bubbles-background"
            scene=GRADIENT_BUBBLES paused=paused interactive=interactive pointer_spring=Some(spring) touch_press=true
            fallback="radial-gradient(ellipse at 26% 34%,#6c72dd,transparent 62%),radial-gradient(ellipse at 76% 65%,#c377bc,transparent 68%)"
            palettes=vec![("uPalette", if colors.is_empty() { vec!["#3a7bf3".to_string()] } else { colors })]
            uniforms=vec![("uInteractive", vec![if interactive { 1.0 } else { 0.0 }])]
        >
            {children.map(|children| children())}
        </BackgroundCanvas>
    }
}
