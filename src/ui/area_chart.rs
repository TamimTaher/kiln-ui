//! An area chart: `AreaChart` is the kit's plot, and each `Area` inside it
//! fills one series down to the baseline, with a line along its top.

// The docs site doesn't use every prop.
#![allow(dead_code)]

pub use super::charts::CartesianChart as AreaChart;
use super::chart_layers::{ChartPattern, PatternPreset};
use super::charts::{area_path, format_number, line_path, next_id, skeleton_path, use_chart, Chart, Curve, Grid, Mark, Row, Series, Status};
use leptos::prelude::*;

/// A stretch of rows that all carry a series' key: their indices and
/// values, and the area's top and bottom edges in the plot.
struct Run {
    index: Vec<usize>,
    value: Vec<f64>,
    top: Vec<(f64, f64)>,
    bottom: Vec<(f64, f64)>,
}

fn runs(chart: Chart, id: usize, key: &'static str, axis: &'static str) -> Vec<Run> {
    let ((first, last), rows) = (chart.visible(), chart.rows());
    let (low, high) = chart.y_domain(axis);
    let empty = || Run { index: Vec::new(), value: Vec::new(), top: Vec::new(), bottom: Vec::new() };
    let mut runs = vec![empty()];
    for (i, row) in rows.iter().enumerate().take(last).skip(first) {
        match row.get(key) {
            Some(value) => {
                let (x, base) = (chart.x(row.x), chart.stack_base(id, row));
                let run = runs.last_mut().unwrap();
                run.index.push(i);
                run.value.push(value);
                run.top.push((x, chart.y(axis, base + chart.plotted_value(id, row, value))));
                run.bottom.push((x, chart.y(axis, base.clamp(low, high))));
            }
            None if !runs.last().unwrap().index.is_empty() => runs.push(empty()),
            None => {}
        }
    }
    runs.retain(|run| !run.index.is_empty());
    runs
}

/// One series: a fill from its values down to the baseline, and a line
/// along the top. A fill written later covers the ones before it.
#[component]
pub fn Area(
    data_key: &'static str,
    /// The series' name in the tooltip.
    #[prop(optional, into)]
    label: String,
    /// A color, or `url(#id)` for a gradient or a pattern defined in the chart.
    #[prop(default = "var(--chart-1)".to_string(), into)]
    fill: String,
    /// The top line's color. Left out, it is the fill's.
    #[prop(optional, into)]
    stroke: Option<String>,
    #[prop(default = 2.0)] stroke_width: f64,
    /// The fill's opacity at the top.
    #[prop(default = 0.4)]
    fill_opacity: f64,
    /// The fill's opacity at the baseline.
    #[prop(optional)]
    gradient_to_opacity: f64,
    /// Keeps the fill flat and fades only this share of it, from 0 to 100, at the bottom.
    #[prop(optional)]
    fade_bottom: Option<f64>,
    #[prop(default = true)] show_line: bool,
    #[prop(optional)] curve: Curve,
    #[prop(default = "left")] y_axis_id: &'static str,
    /// Stacks it on the stacked areas written before it.
    #[prop(optional)]
    stacked: bool,
    /// Writes values above a few points of the series.
    #[prop(optional)]
    show_value: bool,
    #[prop(default = 6)] value_label_max_count: usize,
    #[prop(optional)] value_label_formatter: Option<fn(f64) -> String>,
    /// A dot on every row.
    #[prop(optional)]
    show_markers: bool,
    /// The row from which the top line is dashed.
    #[prop(optional)]
    dash_from_index: Option<usize>,
    #[prop(default = "5 5")] dash_array: &'static str,
    /// Fades both ends out toward the plot's edges.
    #[prop(optional)]
    fade_edges: bool,
    #[prop(default = true)] animate: bool,
) -> impl IntoView {
    let chart = use_chart();
    let id = next_id();
    let own = !fill.starts_with("url(");
    let line = stroke.unwrap_or_else(|| if own { fill.clone() } else { "var(--chart-1)".to_string() });
    chart.register(Series { id, key: data_key, keys: vec![data_key], label, color: line.clone(), axis: y_axis_id, kind: Mark::Area, stack: stacked, zero: true, tooltip: true, dot: true });
    let ramp = format!("chart-{}-area-{id}", chart.id);
    let paint = if own { format!("url(#{ramp})") } else { fill.clone() };
    let stops = match fade_bottom {
        Some(share) => vec![(0.0, fill_opacity), (1.0 - (share / 100.0).clamp(0.0, 1.0), fill_opacity), (1.0, 0.0)],
        None => vec![(0.0, fill_opacity), (1.0, gradient_to_opacity)],
    };
    view! {
        <g data-slot="chart-area" clip-path=if animate { chart.reveal() } else { chart.clip() } mask=fade_edges.then(|| chart.fade())>
            {own
                .then(|| {
                    view! {
                        <defs>
                            <linearGradient id=ramp x1="0" y1="0" x2="0" y2="1">
                                {stops.into_iter().map(|(offset, opacity)| view! { <stop offset=offset stop-color=fill.clone() stop-opacity=opacity /> }).collect_view()}
                            </linearGradient>
                        </defs>
                    }
                })}
            {move || {
                let (width, height) = chart.plot();
                if chart.loading() {
                    let path = skeleton_path(width, height, id as f64);
                    return view! {
                        <g class="chart-pulse">
                            <path d=format!("{path}L{width},{height}L0,{height}Z") fill="var(--muted-foreground)" fill-opacity="0.12" />
                            <path d=path fill="none" stroke="var(--muted-foreground)" stroke-opacity="0.5" stroke-width=stroke_width />
                        </g>
                    }
                        .into_any();
                }
                runs(chart, id, data_key, y_axis_id)
                    .into_iter()
                    .map(|Run { index, value, top, bottom }| {
                        let split = dash_from_index.and_then(|from| index.iter().position(|i| *i >= from)).unwrap_or(top.len());
                        let (solid, dashed) = (&top[..(split + 1).min(top.len())], if split < top.len() { &top[split..] } else { &top[..0] });
                        let labels = show_value.then(|| {
                            let every = (top.len() as f64 / value_label_max_count.max(1) as f64).ceil().max(1.0) as usize;
                            top.iter()
                                .zip(value)
                                .skip(every / 2)
                                .step_by(every)
                                .map(|((x, y), value)| view! { <text x=*x y=*y - 8.0 text-anchor="middle" class="fill-foreground text-[10px] font-medium tabular-nums">{value_label_formatter.map_or_else(|| format_number(value), |f| f(value))}</text> })
                                .collect_view()
                        });
                        view! {
                            <path d=area_path(&top, &bottom, curve) fill=paint.clone() fill-opacity=if own { 1.0 } else { fill_opacity.max(0.01) } stroke="none" />
                            {show_line.then(|| view! { <path d=line_path(solid, curve) fill="none" stroke=line.clone() stroke-width=stroke_width stroke-linecap="round" stroke-linejoin="round" /> })}
                            {(show_line && dashed.len() > 1).then(|| view! { <path d=line_path(dashed, curve) fill="none" stroke=line.clone() stroke-width=stroke_width stroke-dasharray=dash_array /> })}
                            {show_markers.then(|| top.iter().map(|(x, y)| view! { <circle cx=*x cy=*y r=stroke_width + 1.5 fill="var(--background)" stroke=line.clone() stroke-width=stroke_width /> }).collect_view())}
                            {labels}
                        }
                    })
                    .collect_view()
                    .into_any()
            }}
        </g>
    }
}

/// A hatch, dots or another pattern inside a series' area. Pair it with an
/// `Area` on the same key and `fill_opacity=0.0`, which draws the line and
/// the tooltip row.
#[component]
pub fn PatternArea(
    data_key: &'static str,
    #[prop(optional)] pattern_preset: PatternPreset,
    #[prop(default = "var(--chart-1)".to_string(), into)] pattern_color: String,
    #[prop(default = 0.6)] fill_opacity: f64,
    #[prop(optional)] curve: Curve,
    #[prop(default = "left")] y_axis_id: &'static str,
    #[prop(optional)] fade_edges: bool,
) -> impl IntoView {
    let chart = use_chart();
    let id = next_id();
    chart.register(Series { id, key: data_key, keys: vec![data_key], label: String::new(), color: pattern_color.clone(), axis: y_axis_id, kind: Mark::Area, stack: false, zero: true, tooltip: false, dot: false });
    let pattern = format!("chart-{}-pattern-{id}", chart.id);
    view! {
        <g data-slot="chart-pattern-area" clip-path=chart.reveal() mask=fade_edges.then(|| chart.fade())>
            <ChartPattern id=pattern.clone() preset=pattern_preset color=pattern_color />
            {move || {
                runs(chart, id, data_key, y_axis_id).into_iter().map(|run| view! { <path d=area_path(&run.top, &run.bottom, curve) fill=format!("url(#{pattern})") fill-opacity=fill_opacity /> }).collect_view()
            }}
        </g>
    }
}

/// The chart's place while there are no rows to pass at all.
#[component]
pub fn AreaChartLoading(
    /// A short line of text over the skeleton.
    #[prop(optional, into)]
    label: String,
    #[prop(default = "2 / 1")] aspect_ratio: &'static str,
    #[prop(optional, into)] class: String,
) -> impl IntoView {
    view! {
        <AreaChart data={Vec::<Row>::new()} status=Status::Loading loading_label=label aspect_ratio=aspect_ratio class=class aria_label="Loading chart">
            <Grid horizontal=true />
            <Area data_key="value" />
        </AreaChart>
    }
}
