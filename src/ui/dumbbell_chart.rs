//! A dumbbell chart: two values per category and the gap between them.
//! `DumbbellChart` is the kit's plot, lying on its side unless told
//! otherwise; `Dumbbell` draws both dots, the bar between and the labels.

// The docs site doesn't use every prop.
#![allow(dead_code)]

use super::chart_frame::LegendHover;
use super::charts::{format_number, next_id, use_chart, CartesianChart, Margin, Mark, Orientation, Row, Series, Status};
use leptos::prelude::*;

/// The root of a dumbbell chart: the kit's plot with a band per row,
/// horizontal by default.
#[component]
pub fn DumbbellChart(
    #[prop(into)] data: Signal<Vec<Row>>,
    #[prop(default = Orientation::Horizontal)] orientation: Orientation,
    #[prop(default = Signal::stored(Status::Ready), into)] status: Signal<Status>,
    #[prop(optional, into)] loading_label: String,
    #[prop(default = 1100.0)] animation_duration: f64,
    #[prop(optional)] margin: Option<Margin>,
    #[prop(default = "2 / 1")] aspect_ratio: &'static str,
    #[prop(optional, into)] class: String,
    #[prop(optional, into)] style: String,
    #[prop(optional, into)] aria_label: String,
    #[prop(optional, into)] aria_description: String,
    children: Children,
) -> impl IntoView {
    view! {
        <CartesianChart
            data=data
            orientation=orientation
            stacked=true
            status=status
            loading_label=loading_label
            animation_duration=animation_duration
            margin=margin
            aspect_ratio=aspect_ratio
            class=class
            style=style
            aria_label=aria_label
            aria_description=aria_description
        >
            {children()}
        </CartesianChart>
    }
}

/// The `from` and `to` dots of every row, the bar between them and, with
/// `show_values`, a label past each end.
#[component]
pub fn Dumbbell(
    /// The key of the first value.
    from: &'static str,
    /// The key of the second value.
    to: &'static str,
    #[prop(default = "From".to_string(), into)] from_label: String,
    #[prop(default = "To".to_string(), into)] to_label: String,
    #[prop(default = "var(--muted-foreground)".to_string(), into)] from_color: String,
    #[prop(default = "var(--chart-1)".to_string(), into)] to_color: String,
    #[prop(default = "var(--border)".to_string(), into)] bar_color: String,
    /// The bar's thickness.
    #[prop(default = 4.0)]
    bar_size: f64,
    /// The dots' radius.
    #[prop(default = 6.0)]
    radius: f64,
    /// Labels both ends, each on its outer side.
    #[prop(optional)]
    show_values: bool,
    /// Writes the change, as a percentage, after the `to` label.
    #[prop(optional)]
    show_change: bool,
    #[prop(optional)] format_value: Option<fn(f64) -> String>,
    /// The other rows' opacity while one is hovered.
    #[prop(default = 0.3)]
    faded_opacity: f64,
) -> impl IntoView {
    let chart = use_chart();
    let part = |key: &'static str, label: String, color: String| Series { id: next_id(), key, keys: vec![key], label, color, axis: "left", kind: Mark::Bar, stack: false, zero: false, tooltip: true, dot: false };
    chart.register(part(from, from_label, from_color.clone()));
    chart.register(part(to, to_label, to_color.clone()));
    // A legend's first row stands for the `from` value and its second for `to`.
    let legend = use_context::<LegendHover>().map(|shared| shared.0);
    let side = move |index: usize| if legend.and_then(|hover| hover.get()).is_some_and(|hovered| hovered != index) { 0.25 } else { 1.0 };
    let flat = chart.options.horizontal;
    let print = move |value: f64| format_value.map_or_else(|| format_number(value), |f| f(value));
    view! {
        <g data-slot="chart-dumbbell" class="chart-fade">
            {move || {
                if chart.loading() {
                    return ().into_any();
                }
                let ((first, last), rows) = (chart.visible(), chart.rows());
                rows.iter()
                    .enumerate()
                    .take(last)
                    .skip(first)
                    .filter_map(|(i, row)| {
                        let (a, b) = (row.get(from)?, row.get(to)?);
                        let along = chart.x(row.x);
                        let (start, end) = (chart.point(along, chart.y("left", a)), chart.point(along, chart.y("left", b)));
                        // Each label sits past its own dot, away from the bar.
                        let label = |at: (f64, f64), outward: bool, text: String| {
                            let (x, y, anchor) = match (flat, outward) {
                                (true, true) => (at.0 + radius + 6.0, at.1 + 4.0, "start"),
                                (true, false) => (at.0 - radius - 6.0, at.1 + 4.0, "end"),
                                (false, true) => (at.0, at.1 - radius - 6.0, "middle"),
                                (false, false) => (at.0, at.1 + radius + 14.0, "middle"),
                            };
                            view! { <text x=x y=y text-anchor=anchor class="fill-foreground text-[10px] font-medium tabular-nums">{text}</text> }
                        };
                        let grew = b >= a;
                        let change = if show_change && a != 0.0 { format!(" ({}{:.0}%)", if grew { "+" } else { "" }, (b - a) / a.abs() * 100.0) } else { String::new() };
                        Some(view! {
                            <g opacity=move || if chart.active.get().is_some_and(|active| active != i) { faded_opacity } else { 1.0 }>
                                <line x1=start.0 y1=start.1 x2=end.0 y2=end.1 stroke=bar_color.clone() stroke-width=bar_size stroke-linecap="round" />
                                <g opacity=move || side(0)>
                                    <circle cx=start.0 cy=start.1 r=radius fill=from_color.clone() stroke="var(--background)" stroke-width="1.5" />
                                    {show_values.then(|| label(start, !grew, print(a)))}
                                </g>
                                <g opacity=move || side(1)>
                                    <circle cx=end.0 cy=end.1 r=radius fill=to_color.clone() stroke="var(--background)" stroke-width="1.5" />
                                    {show_values.then(|| label(end, grew, format!("{}{change}", print(b))))}
                                </g>
                            </g>
                        })
                    })
                    .collect_view()
                    .into_any()
            }}
        </g>
    }
}
