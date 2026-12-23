//! A line drawn between two elements, with a light that runs along it from
//! one to the other, again and again. The line is measured from the
//! elements' centers and again whenever the container or either end changes
//! size. The light is a dash of the line moved by a CSS animation; with
//! reduced motion it stays off and the line holds still.

use super::class::merge;
use leptos::prelude::*;
use leptos::svg::Svg;
use leptos::wasm_bindgen::{closure::Closure, JsCast};

const STYLE: &str = "@keyframes animated-beam{0%{stroke-dashoffset:var(--animated-beam-length)}100%{stroke-dashoffset:calc(var(--animated-beam-length) - 1.45px)}}@keyframes animated-beam-reverse{0%{stroke-dashoffset:-1px}100%{stroke-dashoffset:.45px}}";

/// The light, tail first: each layer a dash of the line (as a share of its
/// length), all ending at the head, so the shortest, brightest one is the
/// head and the longer, fainter ones its tail.
const LAYERS: [(&str, f64, f64); 3] = [
    ("var(--animated-beam-from)", 0.4, 0.3),
    ("color-mix(in oklab, var(--animated-beam-from), var(--animated-beam-to))", 0.24, 0.6),
    ("var(--animated-beam-to)", 0.1, 1.0),
];

/// The beam. Put it, and both ends, in one positioned container, the beam
/// as the container's direct child, and pass the ends' ids.
#[component]
pub fn AnimatedBeam(
    /// The `id` of the element the line starts at, from its center.
    #[prop(into)]
    from: String,
    /// The `id` of the element the line ends at.
    #[prop(into)]
    to: String,
    /// How far the line bends, in pixels: positive bows it up, negative down.
    #[prop(optional)]
    curvature: f64,
    /// Whether the light runs from `to` back to `from`.
    #[prop(optional)]
    reverse: bool,
    /// Seconds for one run from end to end.
    #[prop(default = 5.0)]
    duration: f64,
    /// Seconds the light waits before its first run.
    #[prop(optional)]
    delay: f64,
    /// The line's color under the light, any CSS color.
    #[prop(optional, into)]
    path_color: Option<String>,
    #[prop(default = 2.0)] path_width: f64,
    #[prop(default = 0.2)] path_opacity: f64,
    /// The light's tail and head colors.
    #[prop(optional, into)]
    gradient_start_color: Option<String>,
    #[prop(optional, into)] gradient_stop_color: Option<String>,
    /// Nudges of the line's ends, in pixels.
    #[prop(optional)]
    start_x_offset: f64,
    #[prop(optional)] start_y_offset: f64,
    #[prop(optional)] end_x_offset: f64,
    #[prop(optional)] end_y_offset: f64,
    #[prop(optional, into)] class: String,
) -> impl IntoView {
    let svg = NodeRef::<Svg>::new();
    // The line and the container's size: none until measured.
    let beam = RwSignal::new((String::new(), 0.0, 0.0));
    Effect::new(move |_| {
        let Some(el) = svg.get() else { return };
        let Some(container) = el.parent_element() else { return };
        let ends: Vec<web_sys::Element> = [&from, &to].iter().filter_map(|id| container.query_selector(&format!("#{id}")).ok().flatten()).collect();
        let (from, to) = (from.clone(), to.clone());
        let measure = {
            let container = container.clone();
            move || {
                let find = |id: &str| container.query_selector(&format!("#{id}")).ok().flatten();
                let (Some(a), Some(b)) = (find(&from), find(&to)) else {
                    beam.set((String::new(), 0.0, 0.0));
                    return;
                };
                // From the container's padding box, where the beam's box sits.
                let r = container.get_bounding_client_rect();
                let (left, top) = (r.left() + container.client_left() as f64, r.top() + container.client_top() as f64);
                let (ra, rb) = (a.get_bounding_client_rect(), b.get_bounding_client_rect());
                let sx = ra.left() - left + ra.width() / 2.0 + start_x_offset;
                let sy = ra.top() - top + ra.height() / 2.0 + start_y_offset;
                let ex = rb.left() - left + rb.width() / 2.0 + end_x_offset;
                let ey = rb.top() - top + rb.height() / 2.0 + end_y_offset;
                let d = format!("M {sx},{sy} Q {},{} {ex},{ey}", (sx + ex) / 2.0, sy - curvature);
                let next = (d, container.client_width() as f64, container.client_height() as f64);
                if beam.with_untracked(|b| *b != next) {
                    beam.set(next);
                }
            }
        };
        let callback = Closure::<dyn Fn()>::new(measure.clone());
        if let Ok(observer) = web_sys::ResizeObserver::new(callback.as_ref().unchecked_ref()) {
            observer.observe(&container);
            for end in &ends {
                observer.observe(end);
            }
            let observer = StoredValue::new_local(observer);
            on_cleanup(move || observer.with_value(|o| o.disconnect()));
        }
        callback.forget();
        measure();
    });
    let style = format!(
        "--animated-beam-delay:{delay}s;--animated-beam-duration:{duration}s;{}{}{}",
        gradient_start_color.map(|c| format!("--animated-beam-from:{c};")).unwrap_or_default(),
        path_color.map(|c| format!("--animated-beam-path:{c};")).unwrap_or_default(),
        gradient_stop_color.map(|c| format!("--animated-beam-to:{c};")).unwrap_or_default(),
    );
    let animation = if reverse { "motion-safe:[animation:animated-beam-reverse_var(--animated-beam-duration)_ease-in-out_var(--animated-beam-delay)_infinite_backwards]" } else { "motion-safe:[animation:animated-beam_var(--animated-beam-duration)_ease-in-out_var(--animated-beam-delay)_infinite_backwards]" };
    view! {
        <svg
            node_ref=svg
            aria-hidden="true"
            class=merge("pointer-events-none absolute inset-0 size-full overflow-visible [--animated-beam-from:var(--primary)] [--animated-beam-path:var(--muted-foreground)] [--animated-beam-to:var(--primary)]", &class)
            data-slot="animated-beam"
            fill="none"
            style=style
            viewBox=move || beam.with(|(_, w, h)| format!("0 0 {w} {h}"))
        >
            <style>{STYLE}</style>
            {move || {
                let d = beam.with(|b| b.0.clone());
                (!d.is_empty()).then(|| view! {
                    <path d=d.clone() data-slot="animated-beam-path" stroke-linecap="round" stroke-opacity=path_opacity stroke-width=path_width style="stroke:var(--animated-beam-path)" />
                    {LAYERS
                        .map(|(color, length, opacity)| view! {
                            <path
                                class=format!("[stroke-dasharray:var(--animated-beam-length)_3px] [stroke-dashoffset:2px] motion-reduce:hidden {animation}")
                                d=d.clone()
                                data-slot="animated-beam-light"
                                pathLength="1"
                                stroke-linecap="round"
                                stroke-opacity=opacity
                                stroke-width=path_width
                                style=format!("--animated-beam-length:{length}px;stroke:{color}")
                            />
                        })
                        .collect_view()}
                })
            }}
        </svg>
    }
}
