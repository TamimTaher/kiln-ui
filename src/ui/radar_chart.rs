//! A radar chart: a few profiles compared on the same measures, one
//! polygon each. The scale runs from 0 to 100, so convert your values to
//! scores first. The grid, the spokes, the labels and each series are
//! children you include or leave out.

// The docs site doesn't use every prop.
#![allow(dead_code)]

use super::chart_frame::{palette, polar, skeleton, use_frame, ChartFrame, Frame, Skeleton};
use super::charts::{Status, TooltipRow};
use leptos::prelude::*;
use std::f64::consts::TAU;

/// One profile: its name and a score from 0 to 100 per metric.
#[derive(Clone, PartialEq, Debug)]
pub struct RadarSeries {
    pub label: String,
    pub values: Vec<(&'static str, f64)>,
}

impl RadarSeries {
    pub fn new(label: impl Into<String>, values: &[(&'static str, f64)]) -> Self {
        Self { label: label.into(), values: values.to_vec() }
    }
    fn score(&self, metric: &str) -> f64 {
        self.values.iter().find(|(key, _)| *key == metric).map_or(0.0, |(_, value)| value.clamp(0.0, 100.0))
    }
}

#[derive(Clone, Copy)]
struct Radar {
    data: Signal<Vec<RadarSeries>>,
    metrics: StoredValue<Vec<&'static str>>,
    levels: usize,
    margin: f64,
}

impl Radar {
    /// The center and the radius of a score of 100.
    fn layout(&self, frame: Frame) -> (f64, f64, f64) {
        let (width, height) = frame.size();
        (width / 2.0, height / 2.0, (width.min(height) / 2.0 - self.margin).max(8.0))
    }
    fn angle(&self, index: usize) -> f64 {
        index as f64 / self.metrics.with_value(Vec::len).max(1) as f64 * TAU
    }
}

/// The root of a radar chart: one spoke per metric, clockwise from
/// 12 o'clock.
#[component]
pub fn RadarChart(
    #[prop(into)] data: Signal<Vec<RadarSeries>>,
    /// The spokes, clockwise from 12 o'clock.
    metrics: Vec<&'static str>,
    /// How many grid rings, each an equal step of the scale.
    #[prop(default = 5)]
    levels: usize,
    /// Room around the polygon for the metric names, in pixels.
    #[prop(default = 44.0)]
    margin: f64,
    /// The hovered series, to read, to set, or to share with a legend.
    #[prop(optional)]
    hovered_index: Option<RwSignal<Option<usize>>>,
    #[prop(optional)] on_hover_change: Option<Callback<Option<usize>>>,
    #[prop(default = Signal::stored(Status::Ready), into)] status: Signal<Status>,
    #[prop(optional, into)] loading_label: String,
    #[prop(default = 900.0)] animation_duration: f64,
    #[prop(default = "1 / 1")] aspect_ratio: &'static str,
    #[prop(optional, into)] class: String,
    #[prop(optional, into)] style: String,
    #[prop(optional, into)] aria_label: String,
    #[prop(optional, into)] aria_description: String,
    children: Children,
) -> impl IntoView {
    super::charts::isolated(move || {
    provide_context(Radar { data, metrics: StoredValue::new(metrics), levels, margin });
    view! {
        <ChartFrame
            status=status
            loading_label=loading_label
            animation_duration=animation_duration
            aspect_ratio=aspect_ratio
            class=class
            style=style
            aria_label=if aria_label.is_empty() { "Radar chart".to_string() } else { aria_label }
            aria_description=aria_description
            hover_index=hovered_index
            on_hover_change=on_hover_change
        >
            {children()}
        </ChartFrame>
    }
    })
}

/// The shape of a radar chart's grid rings.
#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub enum RadarGridShape {
    #[default]
    Polygon,
    Circle,
}

/// The concentric rings, with their values along the first spoke.
#[component]
pub fn RadarGrid(
    #[prop(default = true)] show_labels: bool,
    #[prop(default = "var(--border)")] stroke: &'static str,
    #[prop(default = 1.0)] stroke_opacity: f64,
    #[prop(optional)] shape: RadarGridShape,
    /// Fills the outer ring behind the grid.
    #[prop(default = "none")] fill: &'static str,
    #[prop(default = 1.0)] fill_opacity: f64,
) -> impl IntoView {
    let frame = use_frame();
    let radar = expect_context::<Radar>();
    view! {
        <g data-slot="radar-grid" fill="none" class="pointer-events-none">
            {move || {
                let (cx, cy, radius) = radar.layout(frame);
                let count = radar.metrics.with_value(Vec::len);
                (1..=radar.levels).rev()
                    .map(|level| {
                        let share = level as f64 / radar.levels as f64;
                        let ring_radius = radius * share;
                        let paint = if level == radar.levels { fill } else { "none" };
                        let ring = match shape {
                            RadarGridShape::Circle => view! { <circle cx=cx cy=cy r=ring_radius fill=paint fill-opacity=fill_opacity stroke=stroke stroke-opacity=stroke_opacity /> }.into_any(),
                            RadarGridShape::Polygon => {
                                let points = (0..count).map(|i| {
                                    let (x, y) = polar(cx, cy, ring_radius, radar.angle(i));
                                    format!("{x:.1},{y:.1} ")
                                }).collect::<String>();
                                view! { <polygon points=points fill=paint fill-opacity=fill_opacity stroke=stroke stroke-opacity=stroke_opacity /> }.into_any()
                            }
                        };
                        view! {
                            {ring}
                            {show_labels.then(|| view! { <text x=cx + 4.0 y=cy - radius * share + 11.0 class="fill-muted-foreground text-[9px] tabular-nums">{format!("{}", (share * 1000.0).round() / 10.0)}</text> })}
                        }
                    })
                    .collect_view()
            }}
        </g>
    }
}

/// A line from the center out to each metric.
#[component]
pub fn RadarAxis(#[prop(default = "var(--border)")] stroke: &'static str, #[prop(default = 1.0)] stroke_opacity: f64) -> impl IntoView {
    let frame = use_frame();
    let radar = expect_context::<Radar>();
    view! {
        <g data-slot="radar-axis" class="pointer-events-none">
            {move || {
                let (cx, cy, radius) = radar.layout(frame);
                (0..radar.metrics.with_value(Vec::len))
                    .map(|i| {
                        let (x, y) = polar(cx, cy, radius, radar.angle(i));
                        view! { <line x1=cx y1=cy x2=x y2=y stroke=stroke stroke-opacity=stroke_opacity /> }
                    })
                    .collect_view()
            }}
        </g>
    }
}

/// The metric names around the polygon.
#[component]
pub fn RadarLabels(
    /// Pixels between the outer ring and a name.
    #[prop(default = 14.0)]
    offset: f64,
    /// Dims the names while a series is hovered and prints its scores under them.
    #[prop(optional)]
    interactive: bool,
    /// Prints each profile's score above the metric name.
    #[prop(optional)]
    show_series_values: bool,
) -> impl IntoView {
    let frame = use_frame();
    let radar = expect_context::<Radar>();
    view! {
        <g data-slot="radar-labels" class="pointer-events-none">
            {move || {
                let (cx, cy, radius) = radar.layout(frame);
                let hovered = interactive.then(|| frame.hover.get()).flatten().and_then(|i| radar.data.with(|all| all.get(i).cloned()));
                radar
                    .metrics
                    .get_value()
                    .into_iter()
                    .enumerate()
                    .map(|(i, metric)| {
                        let angle = radar.angle(i);
                        let (x, y) = polar(cx, cy, radius + offset, angle);
                        let anchor = if angle.sin() > 0.3 { "start" } else if angle.sin() < -0.3 { "end" } else { "middle" };
                        let score = hovered.as_ref().map(|series| series.score(metric));
                        if show_series_values {
                            let values = radar.data.with(|all| all.iter().map(|series| format!("{:.0}", series.score(metric))).collect::<Vec<_>>().join(" / "));
                            return view! {
                                <text x=x y=y - 2.0 text-anchor=anchor class="fill-foreground text-[11px] tabular-nums">
                                    {values}
                                    <tspan x=x dy="13" class="fill-muted-foreground">{metric}</tspan>
                                </text>
                            }.into_any();
                        }
                        view! {
                            <text x=x y=y + 4.0 text-anchor=anchor class=if score.is_some() { "fill-muted-foreground text-[11px]" } else { "fill-foreground text-[11px]" }>
                                {metric}
                                {score.map(|score| view! { <tspan class="fill-foreground font-semibold tabular-nums" dx="5">{format!("{score:.0}")}</tspan> })}
                            </text>
                        }.into_any()
                    })
                    .collect_view()
            }}
        </g>
    }
}

/// One series: a fill, an outline and a dot on every value.
#[component]
pub fn RadarArea(
    /// Which item of the data it draws.
    index: usize,
    /// Left out, it takes the theme color for its index.
    #[prop(optional, into)]
    color: Option<String>,
    #[prop(default = true)] show_points: bool,
    #[prop(default = true)] show_stroke: bool,
    #[prop(default = 0.22)] fill_opacity: f64,
    /// A soft shadow in its color while it is hovered.
    #[prop(optional)]
    show_glow: bool,
) -> impl IntoView {
    let frame = use_frame();
    let radar = expect_context::<Radar>();
    let color = color.unwrap_or_else(|| palette(index));
    view! {
        <g data-slot="radar-area" class="chart-fade">
            {move || {
                let (width, height) = frame.size();
                if frame.loading() {
                    return if index == 0 { skeleton(Skeleton::Circle, width, height) } else { ().into_any() };
                }
                let (cx, cy, radius) = radar.layout(frame);
                let Some(series) = radar.data.with(|all| all.get(index).cloned()) else { return ().into_any() };
                let metrics = radar.metrics.get_value();
                let points: Vec<(f64, f64)> = metrics.iter().enumerate().map(|(i, metric)| polar(cx, cy, radius * series.score(metric) / 100.0, radar.angle(i))).collect();
                let outline: String = points.iter().enumerate().map(|(i, (x, y))| format!("{}{x:.1},{y:.1}", if i == 0 { "M" } else { "L" })).collect::<String>() + "Z";
                let rows: Vec<TooltipRow> = metrics.iter().map(|metric| TooltipRow { color: color.clone(), label: metric.to_string(), value: format!("{:.0}", series.score(metric)) }).collect();
                let (label, glow) = (series.label.clone(), color.clone());
                view! {
                    <g
                        opacity=move || frame.dim(index, 0.3)
                        style=move || {
                            let hovered = frame.hover.get() == Some(index);
                            format!("transform-origin:{cx}px {cy}px;transition:transform 200ms ease-out;transform:scale({});{}", if hovered { 1.05 } else { 1.0 }, if hovered && show_glow { format!("filter:drop-shadow(0 0 12px {glow})") } else { String::new() })
                        }
                    >
                        <path
                            d=outline
                            fill=color.clone()
                            fill-opacity=move || if frame.hover.get() == Some(index) { (fill_opacity * (0.45 / 0.22)).clamp(0.0, 1.0) } else { fill_opacity.clamp(0.0, 1.0) }
                            stroke=if show_stroke { color.clone() } else { "none".to_string() }
                            stroke-width="2"
                            stroke-linejoin="round"
                            on:pointermove=move |ev| frame.show(&ev, index, label.clone(), rows.clone())
                        />
                        {show_points.then(|| points.iter().map(|(x, y)| view! { <circle cx=*x cy=*y r="3" fill=color.clone() stroke="var(--background)" stroke-width="1.5" class="pointer-events-none" /> }).collect_view())}
                    </g>
                }
                    .into_any()
            }}
        </g>
    }
}
