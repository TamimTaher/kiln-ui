//! A quiet night sky, and now and then one long trail drawn across it and gone.
//! It is a GLSL scene on Background Canvas, drawn only while it's on screen;
//! with reduced motion it holds one still frame.

use super::background_canvas::{BackgroundCanvas, Fade};
use leptos::prelude::*;


const SCENE: &str = r#"
uniform vec3 uColor;
uniform float uFrequency;
uniform float uStars;
uniform float uIntensity;
vec4 scene(vec2 frag) {
  vec2 c = centered(frag);
  vec2 box = 0.5 * uResolution / uPixelRatio;
  // The sky: one small star to a cell, each with its own slow twinkle.
  vec2 g = frag / (uPixelRatio * 22.0);
  vec3 h = hash32(floor(g));
  vec2 d = (fract(g) - 0.5 - (h.xy - 0.5) * 0.8) * 22.0;
  float size = 0.45 + 1.2 * h.z * h.z * h.z;
  float star = exp(-dot(d, d) / (size * size)) * step(0.4, h.z) * (0.65 + 0.35 * sin(uTime * (0.4 + h.x) + h.y * TAU));
  float trails = 0.0;
  float heads = 0.0;
  for (int i = 0; i < 2; i++) {
    float fi = float(i);
    float period = 4.0 / max(uFrequency, 0.05) * (1.0 + 0.37 * fi);
    float clock = uTime / period + fi * 0.5;
    vec3 k = hash32(vec2(floor(clock), fi * 17.0 + 1.0));
    // It starts in the upper part of the sky and falls on a shallow slant, to one side or the other.
    vec2 from = vec2((k.x - 0.5) * 1.6, 0.2 + 0.7 * k.y) * box;
    float slant = 0.35 + 0.5 * k.z;
    vec2 dir = vec2(k.x > 0.5 ? -cos(slant) : cos(slant), -sin(slant));
    // It crosses in the first fifth of its turn; the rest is empty sky.
    float travel = fract(clock) / 0.22;
    vec2 rel = c - (from + dir * 520.0 * travel);
    float back = -dot(rel, dir);
    float side = abs(dot(rel, vec2(-dir.y, dir.x)));
    float life = smoothstep(1.3, 0.9, travel);
    float tail = clamp(1.0 - back / (190.0 * smoothstep(0.0, 0.3, travel) + 1.0), 0.0, 1.0) * step(0.0, back);
    float wide = mix(0.3, 1.2, tail);
    trails += smoothstep(wide + 0.9, wide - 0.3, side) * tail * tail * life;
    heads += exp(-(back * back + side * side) / 10.0) * life;
  }
  vec3 starlight = mix(vec3(0.15), vec3(1.0, 0.97, 0.92), uDark);
  vec4 sky = glow(starlight, star * uStars * uIntro);
  return over(glow(mix(uColor, vec3(1.0), clamp(heads, 0.0, 1.0)), (trails * 0.9 + heads) * uIntensity * uIntro), sky);
}
"#;

#[component]
pub fn ShootingStarsBackground(
    /// The trails' color, any CSS color.
    #[prop(optional, into)]
    color: Option<String>,
    /// How often a star falls: 2 is twice as often.
    #[prop(default = 1.0)]
    frequency: f64,
    /// How strongly the sky's own stars show.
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
    view! {
        <BackgroundCanvas
            class=class
            colors=vec![
                ("uColor", color.unwrap_or_else(|| "#c7d2fe".to_string())),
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
            name="shooting-stars-background"
            speed=speed
            still=0.4
            uniforms=vec![
                ("uFrequency", vec![frequency as f32]),
                ("uStars", vec![stars as f32]),
                ("uIntensity", vec![intensity as f32]),
            ]
        >
            {children.map(|children| children())}
        </BackgroundCanvas>
    }
}
