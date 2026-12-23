//! Sparklines: small line, area and bar charts for table cells and stat
//! cards. No axes and no tooltip: you read the hovered point from a signal
//! and show it where you want.

// The docs site doesn't use every prop.
#![allow(dead_code)]

use super::charts::{area_path, chart_style, line_path, next_id, Curve};
use super::class::merge;
use leptos::html::Div;
use leptos::prelude::*;
use leptos::wasm_bindgen::{closure::Closure, JsCast};

/// The line at the hovered point.
#[derive(Clone, Copy, PartialEq, Default, Debug)]
pub enum Crosshair {
    #[default]
    Dashed,
    Solid,
    /// A line that fades at both ends.
    Gradient,
    None,
}

/// How an area sparkline is filled.
#[derive(Clone, Copy, PartialEq, Default, Debug)]
pub enum SparkFill {
    /// The color fading to nothing at the baseline.
    #[default]
    Gradient,
    Solid,
}

#[derive(Clone, Copy, PartialEq)]
enum Shape {
    Line,
    Area,
    Bar,
}

/// What every sparkline takes, gathered for the one function that draws them.
struct Spark {
    data: Signal<Vec<f64>>,
    width: Option<f64>,
    height: f64,
    color: String,
    stroke_width: f64,
    curve: Curve,
    end_dot: bool,
    fill: SparkFill,
    fill_opacity: f64,
    bar_gap: f64,
    bar_radius: f64,
    inactive_opacity: f64,
    padding: f64,
    y_domain: Option<(f64, f64)>,
    crosshair: Crosshair,
    dot: bool,
    hover_transition: bool,
    interactive: bool,
    hover_index: Option<RwSignal<Option<usize>>>,
    on_hover_change: Option<Callback<Option<usize>>>,
    animate: bool,
    animation_duration: f64,
    aria_label: String,
    class: String,
}

fn draw(shape: Shape, spark: Spark) -> impl IntoView {
    let Spark { data, width, height, color, stroke_width, curve, end_dot, fill, fill_opacity, bar_gap, bar_radius, inactive_opacity, padding, y_domain, crosshair, dot, hover_transition, interactive, hover_index, on_hover_change, animate, animation_duration, aria_label, class } = spark;
    chart_style();
    let id = next_id();
    let measured = RwSignal::new(width.unwrap_or(120.0));
    let root = NodeRef::<Div>::new();
    if width.is_none() {
        // Without a width the sparkline fills its parent and follows it.
        Effect::new(move |_| {
            let Some(el) = root.get() else { return };
            let measure = {
                let el = el.clone();
                move || {
                    let now = f64::from(el.client_width());
                    if now > 0.0 {
                        let _ = measured.try_set(now);
                    }
                }
            };
            measure();
            let callback = Closure::<dyn Fn()>::new(measure);
            if let Ok(observer) = web_sys::ResizeObserver::new(callback.as_ref().unchecked_ref()) {
                observer.observe(&el);
                let observer = StoredValue::new_local(observer);
                on_cleanup(move || observer.with_value(|o| o.disconnect()));
            }
            callback.forget();
        });
    }
    let hover = hover_index.unwrap_or_else(|| RwSignal::new(None));
    // Each point's place, and the y of zero for bars.
    let layout = Memo::new(move |_| {
        let (values, width) = (data.get(), measured.get());
        let (mut low, mut high) = y_domain.unwrap_or_else(|| values.iter().fold((f64::INFINITY, f64::NEG_INFINITY), |(low, high), v| (low.min(*v), high.max(*v))));
        if shape == Shape::Bar && y_domain.is_none() {
            (low, high) = (low.min(0.0), high.max(0.0));
        }
        if !low.is_finite() || high <= low {
            (low, high) = (low.min(0.0), low.min(0.0) + 1.0);
        }
        let y = |value: f64| padding + (1.0 - (value - low) / (high - low)) * (height - padding * 2.0);
        let count = values.len().max(1) as f64;
        let x = |i: usize| match shape {
            Shape::Bar => (i as f64 + 0.5) * width / count,
            _ => padding + i as f64 / (count - 1.0).max(1.0) * (width - padding * 2.0),
        };
        (values.iter().enumerate().map(|(i, value)| (x(i), y(*value))).collect::<Vec<_>>(), y(0.0f64.clamp(low, high)), width)
    });
    let nearest = move |at: f64| {
        layout.with_untracked(|(points, _, _)| points.iter().enumerate().min_by(|a, b| (a.1 .0 - at).abs().total_cmp(&(b.1 .0 - at).abs())).map(|(i, _)| i))
    };
    let set = move |index: Option<usize>| {
        if hover.get_untracked() != index {
            hover.set(index);
            if let Some(changed) = on_hover_change {
                changed.run(index);
            }
        }
    };
    let ramp = format!("sparkline-{id}-fill");
    let fade = format!("sparkline-{id}-fade");
    let clip = format!("sparkline-{id}-clip");
    let glide = if hover_transition { "transition:transform 140ms cubic-bezier(.2,.8,.2,1)" } else { "" };
    let stroke = color.clone();
    let marks = {
        let (color, ramp) = (color.clone(), ramp.clone());
        move || {
            let (points, zero, width) = layout.get();
            match shape {
                Shape::Bar => {
                    let slot = width / points.len().max(1) as f64;
                    let thick = (slot - bar_gap).max(1.0);
                    points
                        .iter()
                        .enumerate()
                        .map(|(i, (x, y))| {
                            view! {
                                <rect
                                    x=x - thick / 2.0
                                    y=y.min(zero)
                                    width=thick
                                    height=(y - zero).abs().max(1.0)
                                    rx=bar_radius.min(thick / 2.0)
                                    fill=color.clone()
                                    opacity=move || if hover.get().is_some_and(|hovered| hovered != i) { inactive_opacity } else { 1.0 }
                                />
                            }
                        })
                        .collect_view()
                        .into_any()
                }
                _ => {
                    let floor: Vec<(f64, f64)> = points.iter().map(|(x, _)| (*x, height)).collect();
                    let end = points.last().copied();
                    view! {
                        {(shape == Shape::Area).then(|| view! { <path d=area_path(&points, &floor, curve) fill=if fill == SparkFill::Solid { color.clone() } else { format!("url(#{ramp})") } fill-opacity=if fill == SparkFill::Solid { fill_opacity } else { 1.0 } /> })}
                        <path d=line_path(&points, curve) fill="none" stroke=color.clone() stroke-width=stroke_width stroke-linecap="round" stroke-linejoin="round" />
                        {end.filter(|_| end_dot).map(|(x, y)| view! { <circle cx=x cy=y r=stroke_width + 1.0 fill=color.clone() /> })}
                    }
                    .into_any()
                }
            }
        }
    };
    view! {
        <div
            node_ref=root
            data-slot="sparkline"
            role="img"
            aria-label=if aria_label.is_empty() { "Sparkline".to_string() } else { aria_label }
            class=merge("relative touch-none select-none", &class)
            style=format!("height:{height}px;{}--chart-duration:{animation_duration}ms", width.map_or("width:100%;".to_string(), |width| format!("width:{width}px;")))
            on:pointermove=move |ev| {
                if !interactive {
                    return;
                }
                if let Some(rect) = root.get_untracked().map(|el| el.get_bounding_client_rect()) {
                    set(nearest(ev.client_x() as f64 - rect.left()));
                }
            }
            on:pointerleave=move |_| set(None)
        >
            <svg class="absolute inset-0 size-full overflow-visible" aria-hidden="true">
                <defs>
                    <linearGradient id=ramp x1="0" y1="0" x2="0" y2="1">
                        <stop offset="0" stop-color=color.clone() stop-opacity=fill_opacity />
                        <stop offset="1" stop-color=color.clone() stop-opacity="0" />
                    </linearGradient>
                    <linearGradient id=fade.clone() x1="0" y1="0" x2="0" y2="1">
                        <stop offset="0" stop-color="var(--muted-foreground)" stop-opacity="0" />
                        <stop offset="0.5" stop-color="var(--muted-foreground)" stop-opacity="1" />
                        <stop offset="1" stop-color="var(--muted-foreground)" stop-opacity="0" />
                    </linearGradient>
                    <clipPath id=clip.clone()>
                        <rect class=if animate { "chart-reveal" } else { "" } x="-4" y="-4" width=move || measured.get() + 8.0 height=height + 8.0 />
                    </clipPath>
                </defs>
                <g clip-path=format!("url(#{clip})")>{marks}</g>
                {move || {
                    let index = hover.get()?;
                    let (x, y) = layout.with(|(points, _, _)| points.get(index).copied())?;
                    Some(
                        view! {
                            {(crosshair != Crosshair::None)
                                .then(|| {
                                    view! {
                                        <g style=format!("transform:translateX({x:.1}px);{glide}")>
                                            <line
                                                x1="0"
                                                x2="0.01"
                                                y1="0"
                                                y2=height
                                                stroke=if crosshair == Crosshair::Gradient { format!("url(#{fade})") } else { "var(--muted-foreground)".to_string() }
                                                stroke-width="1"
                                                stroke-dasharray=if crosshair == Crosshair::Dashed { "3 3" } else { "" }
                                            />
                                        </g>
                                    }
                                })}
                            {(dot && shape != Shape::Bar)
                                .then(|| {
                                    view! {
                                        <g style=format!("transform:translate({x:.1}px,{y:.1}px);{glide}")>
                                            <circle r=stroke_width + 2.0 fill=stroke.clone() stroke="var(--background)" stroke-width="1.5" />
                                        </g>
                                    }
                                })}
                        },
                    )
                }}
            </svg>
        </div>
    }
}

macro_rules! sparkline {
    ($(#[$doc:meta])* $name:ident, $shape:expr) => {
        $(#[$doc])*
        #[component]
        pub fn $name(
            /// The values, oldest first.
            #[prop(into)]
            data: Signal<Vec<f64>>,
            /// A fixed width in pixels. Left out, the sparkline fills its parent.
            #[prop(optional)]
            width: Option<f64>,
            #[prop(default = 32.0)] height: f64,
            #[prop(default = "var(--chart-1)".to_string(), into)] color: String,
            #[prop(default = 1.5)] stroke_width: f64,
            #[prop(optional)] curve: Curve,
            /// A dot on the latest point of a line or an area.
            #[prop(optional)]
            end_dot: bool,
            /// How an area is filled: a gradient, or solid.
            #[prop(optional)]
            fill: SparkFill,
            #[prop(default = 0.3)] fill_opacity: f64,
            /// Pixels between two bars.
            #[prop(default = 2.0)]
            bar_gap: f64,
            #[prop(default = 1.0)] bar_radius: f64,
            /// The other bars' opacity while one is hovered.
            #[prop(default = 0.4)]
            inactive_opacity: f64,
            /// Room inside the box, so the line's width isn't clipped.
            #[prop(default = 3.0)]
            padding: f64,
            /// The value range, in place of the data's own.
            #[prop(optional)]
            y_domain: Option<(f64, f64)>,
            #[prop(optional)] crosshair: Crosshair,
            /// A dot on the hovered point.
            #[prop(default = true)]
            dot: bool,
            /// Whether the crosshair and the dot glide between points.
            #[prop(default = true)]
            hover_transition: bool,
            /// Whether the sparkline answers the pointer at all.
            #[prop(default = true)]
            interactive: bool,
            /// The hovered point, to read, to set, or to share between sparklines.
            #[prop(optional)]
            hover_index: Option<RwSignal<Option<usize>>>,
            #[prop(optional)] on_hover_change: Option<Callback<Option<usize>>>,
            /// Whether it is wiped in from the left on entry.
            #[prop(default = true)]
            animate: bool,
            #[prop(default = 700.0)] animation_duration: f64,
            #[prop(optional, into)] aria_label: String,
            #[prop(optional, into)] class: String,
        ) -> impl IntoView {
            draw($shape, Spark { data, width, height, color, stroke_width, curve, end_dot, fill, fill_opacity, bar_gap, bar_radius, inactive_opacity, padding, y_domain, crosshair, dot, hover_transition, interactive, hover_index, on_hover_change, animate, animation_duration, aria_label, class })
        }
    };
}

sparkline!(
    /// A line, with an optional dot on the latest point.
    LineSparkline,
    Shape::Line
);
sparkline!(
    /// A line over a gradient or a solid fill.
    AreaSparkline,
    Shape::Area
);
sparkline!(
    /// Bars from zero, negative values included.
    BarSparkline,
    Shape::Bar
);
