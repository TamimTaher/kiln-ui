//! A double helix lying across the box: two strands winding round each other,
//! joined by rungs, turning slowly on its axis. It is a GLSL scene on
//! Background Canvas, drawn only while it's on screen; with reduced motion it
//! holds one still frame.

use super::background_canvas::{BackgroundCanvas, Fade};
use leptos::prelude::*;

const COLORS: [&str; 2] = ["#22d3ee", "#e879f9"];

const SCENE: &str = r#"
uniform vec3 uColors[8];
uniform int uColorsCount;
uniform float uAngle;
uniform float uSize;
uniform float uIntensity;
vec4 scene(vec2 frag) {
  float size = max(uSize, 0.1);
  vec2 p = rotate(uAngle) * fitted(frag) / size;
  float aa = 1.5 / (min(uResolution.x, uResolution.y) * size);
  float turned = uTime * 0.8 + (uPointer.x / uResolution.x - 0.5) * uPointer.z * 3.0;
  float phase = p.x * 7.0 + turned;
  float reach = 0.16 * mix(0.3, 1.0, uIntro);
  float y = reach * sin(phase);
  // Which strand is toward you here: 1 the first, -1 the second.
  float depth = cos(phase);
  // Distance is measured across the strand, so steep parts are as thick as flat ones.
  float across = sqrt(1.0 + pow(reach * 7.0 * cos(phase), 2.0));
  vec3 first = ramp(uColors, uColorsCount, 0.0);
  vec3 second = ramp(uColors, uColorsCount, 1.0);
  float w1 = 0.014 * (1.0 + 0.35 * depth);
  float w2 = 0.014 * (1.0 - 0.35 * depth);
  vec4 one = paint(first, smoothstep(w1 + aa, w1 - aa, abs(p.y - y) / across) * (0.7 + 0.3 * depth));
  vec4 two = paint(second, smoothstep(w2 + aa, w2 - aa, abs(p.y + y) / across) * (0.7 - 0.3 * depth));
  // Rungs at even steps, each half in its own strand's color.
  float u = p.x * 14.0;
  float at = reach * sin((floor(u) + 0.5) / 14.0 * 7.0 + turned);
  float rung = smoothstep(0.006 + aa, 0.006 - aa, abs(fract(u) - 0.5) / 14.0) * step(abs(p.y), abs(at));
  vec4 pairs = paint(p.y * at > 0.0 ? first : second, rung * 0.55);
  vec4 sum = depth > 0.0 ? over(one, over(pairs, two)) : over(two, over(pairs, one));
  return sum * uIntensity * uIntro;
}
"#;

#[component]
pub fn DnaBackground(
    /// Two to eight CSS colors: the first strand takes the first and the second strand the last.
    #[prop(optional)]
    colors: Vec<&'static str>,
    /// How far the helix is turned from lying flat, in degrees.
    #[prop(default = 0.0)]
    angle: f64,
    /// How large the helix is.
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
            name="dna-background"
            speed=speed
            still=3.0
            uniforms=vec![
                ("uAngle", vec![angle.to_radians() as f32]),
                ("uSize", vec![size as f32]),
                ("uIntensity", vec![intensity as f32]),
            ]
        >
            {children.map(|children| children())}
        </BackgroundCanvas>
    }
}
