//! A total eclipse: a black disc, a thin ring of fire, streamers of corona
//! reaching out, and one bead of sun creeping round its edge. It is a GLSL
//! scene on Background Canvas, drawn only while it's on screen; with reduced
//! motion it holds one still frame.

use super::background_canvas::{BackgroundCanvas, Fade};
use leptos::prelude::*;


const SCENE: &str = r#"
uniform vec3 uColor;
uniform float uSize;
uniform float uCorona;
uniform float uIntensity;
vec4 scene(vec2 frag) {
  vec2 lean = (uPointer.xy / uResolution - 0.5) * uPointer.z;
  vec2 p = fitted(frag) - lean * 0.04;
  float r = length(p);
  float a = atan(p.y, p.x);
  float disc = 0.2 * uSize;
  float beyond = max(r - disc, 0.0);
  // The corona: streamers that reach out unevenly and shift very slowly.
  float streamers = 0.55 + 0.45 * fbm(vec2(cos(a), sin(a)) * 2.4 + vec2(uTime * 0.03, beyond * 2.0 - uTime * 0.04), 4);
  float corona = exp(-beyond * 7.0 / max(uCorona, 0.05)) * streamers;
  float rim = exp(-beyond * beyond * 9000.0);
  // The moon is a hair off-center, so one side shows a bead of the sun.
  float turn = uTime * 0.05 + 0.8;
  vec2 gap = p - disc * vec2(cos(turn), sin(turn));
  float bead = exp(-dot(gap, gap) * 1800.0);
  float aa = 1.5 / min(uResolution.x, uResolution.y);
  float moon = smoothstep(disc + aa, disc - aa, r);
  float light = (corona * 0.85 + rim * 0.7 + bead * 1.6) * (1.0 - moon) * uIntro;
  vec4 sun = glow(mix(uColor, vec3(1.0), clamp(rim + bead, 0.0, 1.0) * 0.75), light * uIntensity);
  return over(paint(vec3(0.015, 0.015, 0.03), moon * uIntro), sun);
}
"#;

#[component]
pub fn EclipseBackground(
    /// The corona's color, any CSS color.
    #[prop(optional, into)]
    color: Option<String>,
    /// The disc's size.
    #[prop(default = 1.0)]
    size: f64,
    /// How far the streamers reach.
    #[prop(default = 1.0)]
    corona: f64,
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
                ("uColor", color.unwrap_or_else(|| "#ffd9a0".to_string())),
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
            name="eclipse-background"
            speed=speed
            still=8.0
            uniforms=vec![
                ("uSize", vec![size as f32]),
                ("uCorona", vec![corona as f32]),
                ("uIntensity", vec![intensity as f32]),
            ]
        >
            {children.map(|children| children())}
        </BackgroundCanvas>
    }
}
