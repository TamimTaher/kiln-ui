//! A honeycomb drawn in fine lines, with a soft light that passes from cell to
//! cell and gathers under the pointer. It is a GLSL scene on Background Canvas,
//! drawn only while it's on screen; with reduced motion it holds one still
//! frame.

use super::background_canvas::{BackgroundCanvas, Fade};
use leptos::html::Div;
use leptos::prelude::*;
use leptos::wasm_bindgen::{closure::Closure, JsCast};


const SCENE: &str = r#"
uniform vec3 uColor;
uniform float uSize;
uniform float uThickness;
uniform float uIntensity;
// The cell a point is in: xy is the point from the cell's middle, zw names the cell.
vec4 cellAt(vec2 p) {
  const vec2 s = vec2(1.0, 1.7320508);
  vec4 c = floor(vec4(p, p - vec2(0.5, 1.0)) / s.xyxy) + 0.5;
  vec4 h = vec4(p - c.xy * s, p - (c.zw + 0.5) * s);
  return dot(h.xy, h.xy) < dot(h.zw, h.zw) ? vec4(h.xy, c.xy) : vec4(h.zw, c.zw + 0.5);
}
vec4 scene(vec2 frag) {
  const vec2 s = vec2(1.0, 1.7320508);
  float size = max(uSize, 8.0);
  vec4 h = cellAt(centered(frag) / size);
  vec2 q = abs(h.xy);
  // How far this pixel is from the cell's edge, in pixels.
  float edge = (0.5 - max(dot(q, vec2(0.5, 0.8660254)), q.x)) * size;
  float line = 1.0 - smoothstep(uThickness * 0.5 - 0.5, uThickness * 0.5 + 1.0, edge);
  float wave = pow(0.5 + 0.5 * sin(dot(h.zw, vec2(0.7, 1.3)) - uTime * 0.9), 4.0) * 0.16;
  float t = uTime * 0.4 + hash21(h.zw) * 10.0;
  float glint = step(0.93, hash21(h.zw + floor(t) * 0.37)) * sin(fract(t) * PI) * 0.3;
  vec2 away = (h.zw * s * size - (uPointer.xy - 0.5 * uResolution) / uPixelRatio) / (size * 1.6);
  float near = uPointer.z * exp(-dot(away, away)) * 0.5;
  return glow(uColor, (line * 0.45 + wave + glint + near) * uIntensity * uIntro);
}
"#;

#[component]
pub fn HexagonBackground(
    /// The comb's color, any CSS color.
    #[prop(optional, into)]
    color: Option<String>,
    /// The width of a cell, in pixels.
    #[prop(default = 44.0)]
    size: f64,
    /// How thick the lines are, in pixels.
    #[prop(default = 1.0)]
    thickness: f64,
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
            name="hexagon-background"
            speed=speed
            still=3.0
            uniforms=vec![
                ("uSize", vec![size as f32]),
                ("uThickness", vec![thickness as f32]),
                ("uIntensity", vec![intensity as f32]),
            ]
        >
            {children.map(|children| children())}
        </BackgroundCanvas>
    }
}

/// A responsive honeycomb that leaves a trail of fading cells under the mouse.
#[component]
pub fn HexagonTrailBackground(
    /// Distance between the two straight sides of a hexagon, in pixels.
    #[prop(default = 75.0)]
    size: f64,
    /// Gap between neighboring hexagons, in pixels.
    #[prop(default = 3.0)]
    gap: f64,
    /// Color a cell shows when hovered.
    #[prop(optional, into)]
    highlight: Option<String>,
    #[prop(optional, into)] class: String,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    let root = NodeRef::<Div>::new();
    let dimensions = RwSignal::new((0, 0));
    let size = size.clamp(22.0, 200.0);
    let height = size * 2.0 / 3.0_f64.sqrt();
    let gap = gap.clamp(0.0, size / 3.0);
    let pitch_x = size + gap;
    let pitch_y = height * 0.75 + gap * 0.866;

    Effect::new(move |_| {
        let Some(root) = root.get() else { return };
        let measure = {
            let root = root.clone();
            move || {
                let _ = dimensions.try_set((root.client_width(), root.client_height()));
            }
        };
        measure();
        let measure = Closure::<dyn Fn()>::new(measure);
        if let Ok(observer) = web_sys::ResizeObserver::new(measure.as_ref().unchecked_ref()) {
            observer.observe(&root);
            let observed = StoredValue::new_local((observer, measure));
            on_cleanup(move || {
                let _ = observed.try_with_value(|(observer, _)| observer.disconnect());
            });
        }
    });

    let tiles = move || {
        let (width, height) = dimensions.get();
        let columns = (f64::from(width) / pitch_x).ceil() as usize + 1;
        let rows = (f64::from(height) / pitch_y).ceil() as usize + 2;
        (0..rows).flat_map(move |row| (0..columns).map(move |column| (row, column)))
    };
    view! {
        <div
            node_ref=root
            class=format!("relative isolate overflow-hidden bg-background {class}")
            data-slot="hexagon-trail-background"
            style:--hexagon-highlight=highlight
        >
            <div class="absolute inset-0 -z-10" aria-hidden="true">
                <For each=tiles key=|tile| *tile let:tile>
                    <div
                        data-slot="hexagon-trail-cell"
                        class="absolute"
                        style=format!(
                            "width:{size}px;height:{height}px;left:{}px;top:{}px",
                            (tile.1 as f64 + 0.5 * (tile.0 % 2) as f64 - 0.5) * pitch_x,
                            tile.0 as f64 * pitch_y - height * 0.55
                        )
                    ></div>
                </For>
            </div>
            {children.map(|children| children())}
        </div>
    }
}
