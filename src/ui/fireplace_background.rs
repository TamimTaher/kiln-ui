//! A fire along the bottom of the box: tongues of flame that climb, lick
//! sideways and break up, with embers rising out of them. It is a GLSL scene on
//! Background Canvas, drawn only while it's on screen; with reduced motion it
//! holds one still frame.

use super::background_canvas::{BackgroundCanvas, Fade};
use leptos::prelude::*;

const COLORS: [&str; 5] = ["#450a0a", "#b91c1c", "#f97316", "#fde047", "#ffffff"];

const SCENE: &str = r#"
uniform vec3 uColors[8];
uniform int uColorsCount;
uniform float uHeight;
uniform float uScale;
uniform float uIntensity;
vec4 scene(vec2 frag) {
  vec2 uv = uvOf(frag);
  vec2 p = vec2(uv.x * uResolution.x / uResolution.y, uv.y) * uScale * 3.0;
  float t = uTime * 0.9;
  // The pointer fans the fire under it.
  float across = (frag.x - uPointer.x) / (uPixelRatio * 140.0);
  float reach = (uHeight + uPointer.z * 0.25 * exp(-across * across)) * mix(0.6, 1.0, uIntro);
  // Flame is noise that climbs, twisted by a slower noise so the tongues lick sideways.
  float sway = snoise(vec2(p.x * 0.6, p.y * 0.4 - t * 0.4)) * 0.35;
  float body = fbm(vec2(p.x + sway, p.y * 0.7 - t), 4) * 0.5 + 0.5;
  // It is strongest at the bottom and thins out with height.
  float heat = clamp(body * 1.35 - uv.y / max(reach, 0.05) + 0.25, 0.0, 1.0);
  float flame = smoothstep(0.1, 0.9, heat);
  // Embers: one to a cell of a grid that rises, swaying as it goes.
  vec2 g = vec2(frag.x, frag.y - uTime * 60.0 * uPixelRatio) / (uPixelRatio * 46.0);
  vec3 h = hash32(floor(g));
  vec2 d = (fract(g) - 0.5 - (h.xy - 0.5) * 0.7 - vec2(0.12 * sin(uTime * 2.0 + h.z * TAU), 0.0)) * 46.0;
  float ember = exp(-dot(d, d) / 2.2) * step(0.82, h.z) * smoothstep(reach * 1.6, 0.0, uv.y) * (0.6 + 0.4 * sin(uTime * 5.0 + h.x * TAU));
  vec4 fire = glow(ramp(uColors, uColorsCount, heat), flame * (0.4 + 0.9 * heat) * uIntensity);
  return over(glow(ramp(uColors, uColorsCount, 0.6), ember * uIntensity * uIntro), fire);
}
"#;

#[component]
pub fn FireplaceBackground(
    /// Two to eight CSS colors, from the cool tips of the flame to its heart.
    #[prop(optional)]
    colors: Vec<&'static str>,
    /// How far up the box the flames reach, from 0 to 1.
    #[prop(default = 0.55)]
    height: f64,
    /// The size of the flames: higher is finer.
    #[prop(default = 1.0)]
    scale: f64,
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
            name="fireplace-background"
            speed=speed
            still=3.0
            uniforms=vec![
                ("uHeight", vec![height as f32]),
                ("uScale", vec![scale as f32]),
                ("uIntensity", vec![intensity as f32]),
            ]
        >
            {children.map(|children| children())}
        </BackgroundCanvas>
    }
}
