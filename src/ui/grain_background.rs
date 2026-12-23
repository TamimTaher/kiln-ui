//! Film grain: fine specks that change many times a second, a few strong and
//! most faint, laid over whatever is behind. It is a GLSL scene on Background
//! Canvas, drawn only while it's on screen; with reduced motion it holds one
//! still frame.

use super::background_canvas::{BackgroundCanvas, Fade};
use leptos::prelude::*;


const SCENE: &str = r#"
uniform vec3 uColor;
uniform float uSize;
uniform float uIntensity;
vec4 scene(vec2 frag) {
  float size = max(uSize, 0.5);
  vec2 cell = floor(frag / uPixelRatio / size);
  // A new frame of film twelve times a second.
  float frame = floor(uTime * 12.0);
  float speck = hash21(cell + frame * vec2(7.3, 3.1));
  float cloud = 0.7 + 0.3 * vnoise(cell * size / 180.0 + frame * 0.37);
  return paint(uColor, speck * speck * cloud * uIntensity * uIntro);
}
"#;

#[component]
pub fn GrainBackground(
    /// The specks' color, any CSS color.
    #[prop(optional, into)]
    color: Option<String>,
    /// The width of a speck, in pixels.
    #[prop(default = 1.0)]
    size: f64,
    /// How strongly the grain shows, from 0 to 1.
    #[prop(default = 0.25)]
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
                ("uColor", color.unwrap_or_else(|| "var(--foreground)".to_string())),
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
            name="grain-background"
            speed=speed
            still=1.0
            uniforms=vec![
                ("uSize", vec![size as f32]),
                ("uIntensity", vec![intensity as f32]),
            ]
        >
            {children.map(|children| children())}
        </BackgroundCanvas>
    }
}
