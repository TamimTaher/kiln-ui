//! Slats of color side by side, each turning slowly so the light across it
//! widens and narrows, like blinds lit from behind. It is a GLSL scene on
//! Background Canvas, drawn only while it's on screen; with reduced motion it
//! holds one still frame.

use super::background_canvas::{BackgroundCanvas, Fade};
use leptos::prelude::*;

const COLORS: [&str; 4] = ["#f97316", "#ec4899", "#8b5cf6", "#3b82f6"];

const SCENE: &str = r#"
uniform vec3 uColors[8];
uniform int uColorsCount;
uniform float uAngle;
uniform float uCount;
uniform float uIntensity;
vec4 scene(vec2 frag) {
  vec2 p = rotate(uAngle) * fitted(frag);
  float x = p.x * uCount;
  float id = floor(x);
  float f = fract(x);
  // Each slat turns on its own slow cycle, and all of them lean with the pointer.
  float lean = (uPointer.x / uResolution.x - 0.5) * 2.0 * uPointer.z;
  float turn = 0.5 + 0.5 * sin(uTime * 0.35 + id * 0.5 + lean * 2.0);
  // A slat is lit along one edge; how far the light reaches across it follows its turn.
  float lit = pow(1.0 - f, mix(0.5, 3.0, turn));
  float seam = smoothstep(0.0, 0.03, f) * smoothstep(1.0, 0.97, f);
  vec3 color = loopRamp(uColors, uColorsCount, p.y * 0.35 + id * 0.045 + uTime * 0.01);
  float opening = smoothstep(0.0, 1.0, uIntro * 1.5 - abs(p.x) * 0.5);
  return paint(color * mix(0.55, 1.0, lit), (0.35 + 0.65 * lit) * seam * uIntensity * opening);
}
"#;

#[component]
pub fn BlindsBackground(
    /// Two to eight CSS colors the scene runs through.
    #[prop(optional)]
    colors: Vec<&'static str>,
    /// The slats' tilt, in degrees.
    #[prop(default = 20.0)]
    angle: f64,
    /// How many slats cross the shorter side of the box.
    #[prop(default = 14.0)]
    count: f64,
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
            name="blinds-background"
            speed=speed
            still=5.0
            uniforms=vec![
                ("uAngle", vec![angle.to_radians() as f32]),
                ("uCount", vec![count as f32]),
                ("uIntensity", vec![intensity as f32]),
            ]
        >
            {children.map(|children| children())}
        </BackgroundCanvas>
    }
}
