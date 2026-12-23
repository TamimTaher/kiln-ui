//! Uncertainty charts: error bars for estimates with their intervals, and
//! ribbons for a range over time. You compute the bounds; the charts draw
//! them. `ErrorBarChart` puts an interval on each category, `RibbonChart`
//! runs bands along a date axis.

// The docs site doesn't use every prop.
#![allow(dead_code)]

pub use super::charts::CartesianChart as RibbonChart;
use super::chart_layers::Band;
use super::charts::{next_id, use_chart, CartesianChart, Margin, Mark, Orientation, Row, Series, Status};
use super::line_chart::Line;
use leptos::prelude::*;

/// The root of an error bar chart: the kit's plot with a band per row, and
/// an optional dashed line at one value.
#[component]
pub fn ErrorBarChart(
    #[prop(into)] data: Signal<Vec<Row>>,
    #[prop(optional)] orientation: Orientation,
    /// A value to draw a dashed line at, such as the control or zero.
    #[prop(optional)]
    reference: Option<f64>,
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
            {reference.map(|value| view! { <ReferenceLine value=value /> })}
            {children()}
        </CartesianChart>
    }
}

/// A dashed line across the plot at one value.
#[component]
pub fn ReferenceLine(value: f64, #[prop(default = "var(--muted-foreground)".to_string(), into)] stroke: String) -> impl IntoView {
    let chart = use_chart();
    let id = next_id();
    Effect::new(move |_| chart.fit(id, "left", value, value, false));
    view! {
        <g data-slot="chart-reference-line">
            {move || {
                let (width, height) = chart.plot();
                let at = chart.y("left", value);
                let (x1, y1, x2, y2) = if chart.options.horizontal { (at, 0.0, at, height) } else { (0.0, at, width, at) };
                view! { <line x1=x1 y1=y1 x2=x2 y2=y2 stroke=stroke.clone() stroke-width="1" stroke-dasharray="5 4" /> }
            }}
        </g>
    }
}

/// Each row's interval from `low_key` to `high_key`, a cap on each end and
/// a dot on the estimate.
#[component]
pub fn ErrorBar(
    /// The key of the estimate.
    data_key: &'static str,
    low_key: &'static str,
    high_key: &'static str,
    /// The estimate's name in the tooltip.
    #[prop(default = "Estimate".to_string(), into)]
    label: String,
    /// What the tooltip calls the bounds.
    #[prop(default = "95% interval")]
    interval_label: &'static str,
    #[prop(default = "var(--chart-1)".to_string(), into)] color: String,
    #[prop(default = true)] show_caps: bool,
    /// The caps' width, in pixels.
    #[prop(default = 10.0)]
    cap_width: f64,
    #[prop(default = 2.0)] stroke_width: f64,
    /// The dot's radius.
    #[prop(default = 5.0)]
    radius: f64,
    /// The other intervals' opacity while one is hovered.
    #[prop(default = 0.3)]
    faded_opacity: f64,
) -> impl IntoView {
    let chart = use_chart();
    let part = |key: &'static str, label: String, keys: Vec<&'static str>| Series { id: next_id(), key, keys, label, color: color.clone(), axis: "left", kind: Mark::Bar, stack: false, zero: false, tooltip: true, dot: false };
    chart.register(part(data_key, label, vec![low_key, high_key, data_key]));
    chart.register(part(low_key, format!("{interval_label}, low"), Vec::new()));
    chart.register(part(high_key, format!("{interval_label}, high"), Vec::new()));
    view! {
        <g data-slot="chart-error-bar" class="chart-fade">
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
                        let (value, low, high) = (row.get(data_key)?, row.get(low_key)?, row.get(high_key)?);
                        let along = chart.x(row.x);
                        let at = |v: f64, shift: f64| chart.point(along + shift, chart.y("left", v));
                        let ((x1, y1), (x2, y2), (cx, cy)) = (at(low, 0.0), at(high, 0.0), at(value, 0.0));
                        let half = cap_width / 2.0;
                        let caps = show_caps.then(|| {
                            [low, high]
                                .into_iter()
                                .map(|end| {
                                    let ((ax, ay), (bx, by)) = (at(end, -half), at(end, half));
                                    view! { <line x1=ax y1=ay x2=bx y2=by stroke=color.clone() stroke-width=stroke_width stroke-linecap="round" /> }
                                })
                                .collect_view()
                        });
                        Some(view! {
                            <g opacity=move || if chart.active.get().is_some_and(|active| active != i) { faded_opacity } else { 1.0 }>
                                <line x1=x1 y1=y1 x2=x2 y2=y2 stroke=color.clone() stroke-width=stroke_width />
                                {caps}
                                <circle cx=cx cy=cy r=radius fill=color.clone() stroke="var(--background)" stroke-width="1.5" />
                            </g>
                        })
                    })
                    .collect_view()
                    .into_any()
            }}
        </g>
    }
}

/// A band between two fields of each row, on a `RibbonChart`. Write the
/// widest first, with the lowest opacity, so nested bands read outside in.
#[component]
pub fn Ribbon(
    low_key: &'static str,
    high_key: &'static str,
    #[prop(default = "var(--chart-1)".to_string(), into)] fill: String,
    #[prop(default = 0.16)] fill_opacity: f64,
) -> impl IntoView {
    view! { <Band lower_key=low_key upper_key=high_key fill=fill fill_opacity=fill_opacity /> }
}

/// A line through one field of each row, on a `RibbonChart`. It skips the
/// rows that lack the field, so actuals can stop where a forecast starts.
#[component]
pub fn RibbonLine(
    data_key: &'static str,
    /// The series' name in the tooltip.
    #[prop(optional, into)]
    label: String,
    #[prop(default = "var(--chart-1)".to_string(), into)] stroke: String,
    #[prop(default = 2.0)] stroke_width: f64,
    /// A dash pattern for the whole line, such as "5 5" for a forecast.
    #[prop(optional)]
    stroke_dasharray: &'static str,
) -> impl IntoView {
    if stroke_dasharray.is_empty() {
        view! { <Line data_key=data_key label=label stroke=stroke stroke_width=stroke_width from_zero=false /> }.into_any()
    } else {
        view! { <Line data_key=data_key label=label stroke=stroke stroke_width=stroke_width from_zero=false dash_from_index=0 dash_array=stroke_dasharray /> }.into_any()
    }
}
