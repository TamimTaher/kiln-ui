//! Soft blobs of color float around the box and melt into each other, and one
//! more follows the pointer. It is a GLSL scene on Background Canvas, drawn
//! only while it's on screen; with reduced motion it holds one still frame.

use super::background_canvas::{observed_background, BackgroundCanvas, Fade};
use leptos::html::Div;
use leptos::prelude::*;

const COLORS: [&str; 4] = ["#6366f1", "#ec4899", "#f59e0b", "#22d3ee"];

const SCENE: &str = r#"
uniform vec3 uColors[8];
uniform int uColorsCount;
uniform float uBlobs;
uniform float uSize;
uniform float uIntensity;
vec4 scene(vec2 frag) {
  float side = min(uResolution.x, uResolution.y);
  vec2 box = uResolution / side;
  vec2 p = fitted(frag);
  vec3 sum = vec3(0.0);
  float total = 0.0;
  int n = max(uColorsCount, 1);
  for (int i = 0; i < 8; i++) {
    float fi = float(i);
    if (fi >= uBlobs) break;
    // Each blob floats on its own slow loop inside the box.
    vec2 at = 0.42 * box * vec2(sin(uTime * (0.11 + 0.031 * fi) + fi * 2.4), cos(uTime * (0.09 + 0.027 * fi) + fi * 1.7));
    vec2 d = p - at;
    float w = exp(-dot(d, d) / (uSize * uSize * (0.05 + 0.02 * fract(fi * 0.618))));
    sum += toOklab(uColors[i % n]) * w;
    total += w;
  }
  // One more follows the pointer, in the first color.
  vec2 to = p - (uPointer.xy - 0.5 * uResolution) / side;
  float near = uPointer.z * exp(-dot(to, to) / (uSize * uSize * 0.04));
  sum += toOklab(uColors[0]) * near;
  total += near;
  vec3 color = fromOklab(sum / max(total, 1e-4));
  return paint(color, (1.0 - exp(-total * 1.6)) * uIntensity * uIntro);
}
"#;

#[component]
pub fn GradientAnimationBackground(
    /// Two to eight CSS colors, given to the blobs in turn.
    #[prop(optional)]
    colors: Vec<&'static str>,
    /// How many blobs float, from 1 to 8.
    #[prop(default = 5.0)]
    blobs: f64,
    /// The blobs' size.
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
            name="gradient-animation-background"
            speed=speed
            still=5.0
            uniforms=vec![
                ("uBlobs", vec![blobs as f32]),
                ("uSize", vec![size as f32]),
                ("uIntensity", vec![intensity as f32]),
            ]
        >
            {children.map(|children| children())}
        </BackgroundCanvas>
    }
}

/// A broad gradient travels behind the content on a reversible loop.
#[component]
pub fn TravelingGradientBackground(
    /// CSS gradient for the traveling layer.
    #[prop(into, default = "linear-gradient(115deg,#38266d 12%,#d36c65 38%,#d8ad72 54%,#167a91 78%,#262a58 100%)".into())]
    gradient: String,
    /// Seconds for a complete trip out and back.
    #[prop(default = 15.0)]
    duration: f64,
    #[prop(default = Signal::stored(false), into)]
    paused: Signal<bool>,
    #[prop(optional, into)] class: String,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    let paused = super::background_canvas::with_preview_pause(paused);
    let root = NodeRef::<Div>::new();
    let on_screen = observed_background(root, "0px");
    let hidden = RwSignal::new(document().hidden());
    let visibility = window_event_listener_untyped("visibilitychange", move |_| {
        let _ = hidden.try_set(document().hidden());
    });
    on_cleanup(move || visibility.remove());

    view! {
        <div
            node_ref=root
            class=format!("relative isolate overflow-hidden bg-background {class}")
            data-slot="traveling-gradient-background"
            data-running=move || (on_screen.get() && !hidden.get() && !paused.get()).then_some("")
            style:--travel-duration=format!("{}s", duration.clamp(1.0, 120.0))
        >
            <div
                class="pointer-events-none absolute -z-10"
                data-slot="traveling-gradient-layer"
                aria-hidden="true"
                style:background=gradient
            ></div>
            {children.map(|children| children())}
        </div>
    }
}
