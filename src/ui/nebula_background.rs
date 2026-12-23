//! Clouds of glowing gas in two or three colors, cut by dark lanes of dust,
//! with a scatter of stars in front. It is a GLSL scene on Background Canvas,
//! drawn only while it's on screen; with reduced motion it holds one still
//! frame.

use super::background_canvas::{BackgroundCanvas, Fade};
use leptos::prelude::*;

const COLORS: [&str; 3] = ["#f472b6", "#818cf8", "#22d3ee"];

const SCENE: &str = r#"
uniform vec3 uColors[8];
uniform int uColorsCount;
uniform float uScale;
uniform float uStars;
uniform float uIntensity;
vec4 scene(vec2 frag) {
  vec2 lean = (uPointer.xy / uResolution - 0.5) * uPointer.z;
  vec2 p = fitted(frag) * uScale - lean * 0.05;
  float t = uTime * 0.015;
  vec2 q = p + 0.5 * vec2(fbm(p * 1.2 + vec2(t, 0.0), 4), fbm(p * 1.2 + vec2(3.7, t), 4));
  float gas = fbm(q * 1.6 + vec2(-t, t * 0.5), 5) * 0.5 + 0.5;
  float veil = smoothstep(0.35, 0.9, gas);
  // Dark lanes of dust cut through the bright gas.
  float dust = smoothstep(0.55, 0.3, fbm(q * 2.3 + 11.0, 4) * 0.5 + 0.5);
  float hue = fbm(q * 0.8 - 5.0, 3) * 0.5 + 0.5;
  vec4 cloud = glow(ramp(uColors, uColorsCount, hue), veil * (1.0 - 0.6 * dust) * 0.8 * uIntensity * uIntro);
  // Stars in front, which slide further with the pointer than the gas does.
  vec2 g = (frag - lean * 14.0 * uPixelRatio) / (uPixelRatio * 26.0);
  vec3 h = hash32(floor(g));
  vec2 d = (fract(g) - 0.5 - (h.xy - 0.5) * 0.8) * 26.0;
  float size = 0.5 + 1.6 * h.z * h.z * h.z;
  float star = exp(-dot(d, d) / (size * size)) * step(0.45, h.z) * (0.7 + 0.3 * sin(uTime * (0.6 + h.x) + h.y * TAU));
  vec3 starlight = mix(vec3(0.15), vec3(1.0, 0.97, 0.92), uDark);
  return over(glow(starlight, star * uStars * uIntro), cloud);
}
"#;

#[component]
pub fn NebulaBackground(
    /// Two to eight CSS colors the gas runs through, from one cloud to the next.
    #[prop(optional)]
    colors: Vec<&'static str>,
    /// The size of the clouds: higher is finer.
    #[prop(default = 1.0)]
    scale: f64,
    /// How strongly the stars in front show.
    #[prop(default = 1.0)]
    stars: f64,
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
            name="nebula-background"
            speed=speed
            still=12.0
            uniforms=vec![
                ("uScale", vec![scale as f32]),
                ("uStars", vec![stars as f32]),
                ("uIntensity", vec![intensity as f32]),
            ]
        >
            {children.map(|children| children())}
        </BackgroundCanvas>
    }
}
