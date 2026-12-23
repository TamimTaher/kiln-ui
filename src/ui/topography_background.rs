//! The contour lines of an imaginary landscape, every fifth one heavier, slowly
//! redrawing themselves as the land shifts. It is a GLSL scene on Background
//! Canvas, drawn only while it's on screen; with reduced motion it holds one
//! still frame.

use super::background_canvas::{BackgroundCanvas, Fade, PointerSpring};
use leptos::prelude::*;


const SCENE: &str = r#"
uniform vec3 uColor;
uniform float uLines;
uniform float uScale;
uniform float uIntensity;
uniform float uPeak;
uniform float uRelief;
vec4 scene(vec2 frag) {
  vec2 p = fitted(frag) * 1.4 * uScale;
  vec2 away = (frag - uPointer.xy) / (uPixelRatio * 160.0);
  float elevation = mix(1.0, uIntro, uRelief);
  float height = elevation * fbm(p + vec2(uTime * 0.02, uTime * 0.015), 4) + uPointer.z * uPeak * 0.25 * exp(-dot(away, away));
  for (int i = 0; i < 4; i++) {
    vec4 wave = uPulses[i];
    float age = wave.z;
    if (age <= 0.0 || age >= 2.6 || wave.w < 0.5 || uRelief < 0.5) continue;
    float from = length(frag - wave.xy) / uPixelRatio;
    float offset = from - age * 180.0;
    float front = offset / 32.0;
    float back = (offset + 35.0) / 38.0;
    float crest = exp(-front * front) - exp(-back * back);
    height += crest * 0.18 * (1.0 - age / 2.6);
  }
  float v = height * max(uLines, 1.0);
  // How much the height changes across one pixel: lines stay a pixel or so wide on any slope.
  float w = max(fwidth(v), 0.004);
  float line = 1.0 - smoothstep(w * 0.5, w * 1.5, abs(fract(v) - 0.5));
  float fifth = 1.0 - smoothstep(w * 1.2, w * 2.4, abs(fract((v - 0.5) / 5.0 + 0.5) - 0.5) * 5.0);
  return paint(uColor, max(line * 0.5, fifth) * uIntensity * uIntro);
}
"#;

#[component]
pub fn TopographyBackground(
    /// The lines' color, any CSS color.
    #[prop(optional, into)]
    color: Option<String>,
    /// How many contour lines there are between the lowest ground and the highest.
    #[prop(default = 12.0)]
    lines: f64,
    /// The size of the landscape: higher is more hills.
    #[prop(default = 1.0)]
    scale: f64,
    /// How high a hill the pointer raises, relative to the surrounding terrain.
    #[prop(default = 1.0)]
    peak: f64,
    /// Animates the terrain from flat and lets a press send a traveling wave.
    #[prop(optional)]
    relief: bool,
    #[prop(default = PointerSpring { stiffness: 120.0, damping: 20.0 })]
    spring: PointerSpring,
    /// How strongly it shows over the surface.
    #[prop(default = 0.5)]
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
    let color = color.unwrap_or_else(|| "var(--foreground)".to_string());
    let fallback_color = color.clone();
    view! {
        <BackgroundCanvas
            class=class
            colors=vec![
                ("uColor", color),
            ]
            fade=fade
            grain=grain
            interactive=interactive
            pointer_spring=relief.then_some(spring)
            touch_press=relief
            intro_duration=if relief { 1.8 } else { 0.9 }
            fallback_content=Box::new(move || contour_fallback(lines, scale, fallback_color).into_any())
            opacity=opacity
            palettes=vec![
            ]
            paused=paused
            quality=quality
            scene=SCENE
            name="topography-background"
            speed=speed
            still=5.0
            uniforms=vec![
                ("uLines", vec![lines as f32]),
                ("uScale", vec![scale as f32]),
                ("uIntensity", vec![intensity as f32]),
                ("uPeak", vec![peak.clamp(0.0, 4.0) as f32]),
                ("uRelief", vec![if relief { 1.0 } else { 0.0 }]),
            ]
        >
            {children.map(|children| children())}
        </BackgroundCanvas>
    }
}

fn contour_fallback(lines: f64, scale: f64, color: String) -> impl IntoView {
    let count = lines.round().clamp(4.0, 36.0) as usize;
    let scale = scale.clamp(0.2, 4.0);
    let contours = [(295.0, 182.0, 360.0, 230.0), (756.0, 90.0, 210.0, 155.0)]
        .into_iter()
        .flat_map(|(x, y, width, height)| {
            (1..=count).map(move |line| {
                let size = line as f64 / count as f64;
                let points = (0..=96).map(|step| {
                    let angle = step as f64 * std::f64::consts::TAU / 96.0;
                    let shape = 1.0 + 0.1 * (3.0 * angle + size * scale).cos() + 0.08 * (5.0 * angle + size * 3.0).sin();
                    format!("{:.2},{:.2}", x + width * size * angle.cos() * shape, y + height * size * angle.sin() * shape)
                }).collect::<Vec<_>>().join(" ");
                view! {
                    <polygon points=points fill="none"
                        stroke-width=if line % 5 == 0 { "1.55" } else { "0.75" }
                        opacity=if line % 5 == 0 { "0.5" } else { "0.27" }
                    />
                }
            })
        })
        .collect_view();
    view! {
        <svg viewBox="0 0 1000 400" preserveAspectRatio="xMidYMid slice" class="size-full" stroke=color>
            {contours}
        </svg>
    }
}
