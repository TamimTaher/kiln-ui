//! A wire globe turning in the middle of the box: lines of longitude and
//! latitude, bright on the near side and faint on the far one. It is a GLSL
//! scene on Background Canvas, drawn only while it's on screen; with reduced
//! motion it holds one still frame.

use super::background_canvas::{BackgroundCanvas, Fade};
use leptos::prelude::*;


const SCENE: &str = r#"
uniform vec3 uColor;
uniform float uLines;
uniform float uSize;
uniform float uIntensity;
// Whether a point of the globe is on one of its lines.
float gridOn(vec3 n, float count) {
  float a = abs(sin(atan(n.x, n.z) * count * 0.5));
  float b = abs(sin(asin(clamp(n.y, -1.0, 1.0)) * count * 0.5));
  return max(1.0 - smoothstep(0.0, 1.5 * fwidth(a), a), 1.0 - smoothstep(0.0, 1.5 * fwidth(b), b));
}
vec3 turnedBy(vec3 n, float spin, float tilt) {
  n.yz = rotate(tilt) * n.yz;
  n.xz = rotate(spin) * n.xz;
  return n;
}
vec4 scene(vec2 frag) {
  vec2 lean = (uPointer.xy / uResolution - 0.5) * uPointer.z;
  float radius = 0.34 * uSize * mix(0.7, 1.0, uIntro);
  vec2 s = fitted(frag) / radius;
  float r = length(s);
  float z = sqrt(max(1.0 - r * r, 0.0));
  float count = clamp(floor(uLines + 0.5), 4.0, 48.0);
  float spin = uTime * 0.3 + lean.x * 2.0;
  float tilt = 0.4 - lean.y;
  float near = gridOn(turnedBy(vec3(s, z), spin, tilt), count);
  float back = gridOn(turnedBy(vec3(s, -z), spin, tilt), count);
  float disc = smoothstep(1.0, 0.985, r);
  float rim = exp(-pow((r - 1.0) * 60.0, 2.0)) * 0.5;
  return glow(uColor, ((near * 0.9 + back * 0.2) * disc + rim) * uIntensity * uIntro);
}
"#;

#[component]
pub fn SphereBackground(
    /// The lines' color, any CSS color.
    #[prop(optional, into)]
    color: Option<String>,
    /// How many lines of longitude there are, from 4 to 48.
    #[prop(default = 16.0)]
    lines: f64,
    /// How large the globe is.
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
                ("uColor", color.unwrap_or_else(|| "var(--primary)".to_string())),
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
            name="sphere-background"
            speed=speed
            still=3.0
            uniforms=vec![
                ("uLines", vec![lines as f32]),
                ("uSize", vec![size as f32]),
                ("uIntensity", vec![intensity as f32]),
            ]
        >
            {children.map(|children| children())}
        </BackgroundCanvas>
    }
}
