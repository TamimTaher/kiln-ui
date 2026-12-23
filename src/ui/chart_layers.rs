//! Layers a cartesian chart takes besides its series: shaded ranges and
//! bands, weekends and deadlines, event markers, a range selected by a drag,
//! trend and forecast lines, and the gradients and patterns fills point at.

// The docs site doesn't use every part of the kit.
#![allow(dead_code)]

use super::charts::{line_path, next_id, use_chart, weekday, ChartMarker, Curve, Margin, Mark, Series};
use leptos::children::ViewFn;
use leptos::prelude::*;

// ---------------------------------------------------------------- fills

/// A gradient a `fill` or `stroke` can point at with `url(#id)`.
#[component]
pub fn LinearGradient(
    id: &'static str,
    /// Each stop's offset from 0 to 1, its color and its opacity.
    stops: Vec<(f64, &'static str, f64)>,
    /// Left to right instead of top to bottom.
    #[prop(optional)]
    horizontal: bool,
) -> impl IntoView {
    let (x2, y2) = if horizontal { ("1", "0") } else { ("0", "1") };
    view! {
        <defs>
            <linearGradient id=id x1="0" y1="0" x2=x2 y2=y2>
                {stops.into_iter().map(|(offset, color, opacity)| view! { <stop offset=offset stop-color=color stop-opacity=opacity /> }).collect_view()}
            </linearGradient>
        </defs>
    }
}

/// The patterns the kit can draw.
#[derive(Clone, Copy, PartialEq, Default, Debug)]
pub enum PatternPreset {
    #[default]
    Diagonal,
    Dots,
    Grid,
    Horizontal,
    Vertical,
    Cross,
}

/// A pattern a `fill` can point at with `url(#id)`.
#[component]
pub fn ChartPattern(
    id: String,
    #[prop(optional)] preset: PatternPreset,
    #[prop(default = "var(--muted-foreground)".to_string(), into)] color: String,
    /// The size of one tile, in pixels.
    #[prop(default = 6.0)]
    size: f64,
    #[prop(default = 1.5)] stroke_width: f64,
    /// A color under the pattern.
    #[prop(optional, into)]
    background: Option<String>,
) -> impl IntoView {
    let turn = match preset {
        PatternPreset::Diagonal => "rotate(45)",
        PatternPreset::Cross => "rotate(45)",
        _ => "",
    };
    let line = |x1: f64, y1: f64, x2: f64, y2: f64| view! { <line x1=x1 y1=y1 x2=x2 y2=y2 stroke=color.clone() stroke-width=stroke_width /> };
    let marks = match preset {
        PatternPreset::Dots => view! { <circle cx=size / 2.0 cy=size / 2.0 r=stroke_width fill=color.clone() /> }.into_any(),
        PatternPreset::Horizontal => line(0.0, size / 2.0, size, size / 2.0).into_any(),
        PatternPreset::Diagonal | PatternPreset::Vertical => line(size / 2.0, 0.0, size / 2.0, size).into_any(),
        PatternPreset::Grid | PatternPreset::Cross => view! {
            {line(size / 2.0, 0.0, size / 2.0, size)}
            {line(0.0, size / 2.0, size, size / 2.0)}
        }
        .into_any(),
    };
    view! {
        <defs>
            <pattern id=id width=size height=size patternUnits="userSpaceOnUse" patternTransform=turn>
                {background.map(|background| view! { <rect width=size height=size fill=background /> })}
                {marks}
            </pattern>
        </defs>
    }
}

/// Diagonal lines to lay over a fill: `ChartPattern` under its other name.
#[allow(unused_imports)]
pub use ChartPattern as PatternLines;

/// A texture behind the marks, in place of a grid.
#[component]
pub fn Background(
    #[prop(default = PatternPreset::Dots)] pattern: PatternPreset,
    #[prop(default = "var(--muted-foreground)".to_string(), into)] color: String,
    #[prop(default = 0.35)] opacity: f64,
    /// The size of one tile, in pixels.
    #[prop(default = 14.0)]
    size: f64,
    /// Fades the texture out toward the left and right edges.
    #[prop(default = true)]
    fade: bool,
) -> impl IntoView {
    let chart = use_chart();
    let id = format!("chart-{}-background-{}", chart.id, next_id());
    view! {
        <ChartPattern id=id.clone() preset=pattern color=color size=size stroke_width=1.0 />
        <rect data-slot="chart-background" x="0" y="0" width=move || chart.plot().0 height=move || chart.plot().1 fill=format!("url(#{id})") opacity=opacity mask=fade.then(|| chart.fade()) />
    }
}

// ---------------------------------------------------------------- ranges

/// The range between two fields of each row, shaded: a forecast's low and
/// high estimate, a confidence interval.
#[component]
pub fn Band(
    lower_key: &'static str,
    upper_key: &'static str,
    #[prop(default = "var(--chart-1)".to_string(), into)] fill: String,
    #[prop(default = 0.16)] fill_opacity: f64,
    #[prop(optional)] curve: Curve,
    #[prop(default = "left")] y_axis_id: &'static str,
) -> impl IntoView {
    let chart = use_chart();
    chart.register(Series { id: next_id(), key: upper_key, keys: vec![lower_key, upper_key], label: String::new(), color: fill.clone(), axis: y_axis_id, kind: Mark::Area, stack: false, zero: false, tooltip: false, dot: false });
    let path = move || {
        let ((first, last), rows) = (chart.visible(), chart.rows());
        let (mut top, mut bottom) = (Vec::new(), Vec::new());
        for row in rows[first..last].iter() {
            if let (Some(low), Some(high)) = (row.get(lower_key), row.get(upper_key)) {
                let x = chart.x(row.x);
                top.push((x, chart.y(y_axis_id, high)));
                bottom.push((x, chart.y(y_axis_id, low)));
            }
        }
        super::charts::area_path(&top, &bottom, curve)
    };
    view! {
        <g data-slot="chart-band" clip-path=chart.reveal()>
            <path d=path fill=fill fill-opacity=fill_opacity stroke="none" />
        </g>
    }
}

/// A dotted line through the rows that carry `data_key`, joined to the last
/// point of `from_key`: a forecast running on from the data.
#[component]
pub fn ProjectionLine(
    data_key: &'static str,
    /// The series it continues.
    #[prop(optional)]
    from_key: &'static str,
    #[prop(default = "var(--chart-1)".to_string(), into)] stroke: String,
    #[prop(default = 2.0)] stroke_width: f64,
    #[prop(default = "2 6")] dash_array: &'static str,
    #[prop(default = "left")] y_axis_id: &'static str,
) -> impl IntoView {
    let chart = use_chart();
    chart.register(Series { id: next_id(), key: data_key, keys: vec![data_key], label: String::new(), color: stroke.clone(), axis: y_axis_id, kind: Mark::Line, stack: false, zero: false, tooltip: false, dot: false });
    let path = move || {
        let rows = chart.rows();
        let mut points: Vec<(f64, f64)> = Vec::new();
        if let Some(first) = rows.iter().position(|row| row.get(data_key).is_some()) {
            if let Some(row) = rows[..first].iter().rev().find(|row| !from_key.is_empty() && row.get(from_key).is_some()) {
                points.push((chart.x(row.x), chart.y(y_axis_id, row.get(from_key).unwrap_or(0.0))));
            }
        }
        points.extend(rows.iter().filter_map(|row| row.get(data_key).map(|value| (chart.x(row.x), chart.y(y_axis_id, value)))));
        line_path(&points, Curve::Monotone)
    };
    view! {
        <g data-slot="chart-projection" clip-path=chart.reveal()>
            <path d=path fill="none" stroke=stroke stroke-width=stroke_width stroke-linecap="round" stroke-dasharray=dash_array />
        </g>
    }
}

/// A least-squares line fitted to a series.
#[component]
pub fn TrendLine(
    data_key: &'static str,
    #[prop(default = "var(--muted-foreground)".to_string(), into)] stroke: String,
    #[prop(default = 1.5)] stroke_width: f64,
    #[prop(default = "6 4")] stroke_dasharray: &'static str,
    #[prop(optional)] fade_edges: bool,
    #[prop(default = "left")] y_axis_id: &'static str,
) -> impl IntoView {
    let chart = use_chart();
    let ends = move || {
        let rows = chart.rows();
        let points: Vec<(f64, f64)> = rows.iter().filter_map(|row| row.get(data_key).map(|value| (row.x, value))).collect();
        let n = points.len() as f64;
        if n < 2.0 {
            return None;
        }
        let (mean_x, mean_y) = (points.iter().map(|p| p.0).sum::<f64>() / n, points.iter().map(|p| p.1).sum::<f64>() / n);
        let spread: f64 = points.iter().map(|p| (p.0 - mean_x).powi(2)).sum();
        let slope = if spread > 0.0 { points.iter().map(|p| (p.0 - mean_x) * (p.1 - mean_y)).sum::<f64>() / spread } else { 0.0 };
        let at = |x: f64| (chart.x(x), chart.y(y_axis_id, mean_y + slope * (x - mean_x)));
        Some((at(points[0].0), at(points[points.len() - 1].0)))
    };
    view! {
        <g data-slot="chart-trend" clip-path=chart.reveal() mask=fade_edges.then(|| chart.fade())>
            {move || ends().map(|(from, to)| view! { <line x1=from.0 y1=from.1 x2=to.0 y2=to.1 stroke=stroke.clone() stroke-width=stroke_width stroke-dasharray=stroke_dasharray stroke-linecap="round" /> })}
        </g>
    }
}

/// A shaded range that stays put: between two values with `y1` and `y2`,
/// or between two x values with `x1` and `x2`.
#[component]
pub fn ReferenceArea(
    #[prop(optional)] y1: Option<f64>,
    #[prop(optional)] y2: Option<f64>,
    #[prop(optional)] x1: Option<f64>,
    #[prop(optional)] x2: Option<f64>,
    #[prop(default = "var(--chart-2)".to_string(), into)] fill: String,
    #[prop(default = 0.14)] fill_opacity: f64,
    /// A hatch in place of the flat shade.
    #[prop(optional)]
    pattern: bool,
    /// A small triangle on each edge of a value range.
    #[prop(optional)]
    show_markers: bool,
    /// A word at the range's top left corner.
    #[prop(optional, into)]
    label: String,
    #[prop(default = "left")] y_axis_id: &'static str,
) -> impl IntoView {
    let chart = use_chart();
    let id = format!("chart-{}-area-{}", chart.id, next_id());
    let paint = if pattern { format!("url(#{id})") } else { fill.clone() };
    let rect = move || {
        let (width, height) = chart.plot();
        let (top, bottom) = match (y1, y2) {
            (Some(a), Some(b)) => (chart.y(y_axis_id, a.max(b)), chart.y(y_axis_id, a.min(b))),
            _ => (0.0, height),
        };
        let (left, right) = match (x1, x2) {
            (Some(a), Some(b)) => (chart.x(a.min(b)), chart.x(a.max(b))),
            _ => (0.0, width),
        };
        (left, top.max(0.0), (right - left).max(0.0), (bottom.min(height) - top.max(0.0)).max(0.0))
    };
    view! {
        <g data-slot="chart-reference-area" clip-path=chart.clip()>
            {pattern.then(|| view! { <ChartPattern id=id.clone() color=fill.clone() /> })}
            <rect x=move || rect().0 y=move || rect().1 width=move || rect().2 height=move || rect().3 fill=paint fill-opacity=if pattern { 0.6 } else { fill_opacity } />
            {show_markers
                .then(|| {
                    let fill = fill.clone();
                    move || {
                        let (x, y, _, h) = rect();
                        [y, y + h].into_iter().map(|at| view! { <path d=format!("M{x},{}l7,4.5l-7,4.5z", at - 4.5) fill=fill.clone() /> }).collect_view()
                    }
                })}
            {(!label.is_empty()).then(|| view! { <text x=move || rect().0 + 6.0 y=move || rect().1 + 14.0 class="fill-muted-foreground text-[10px] font-medium">{label.clone()}</text> })}
        </g>
    }
}

/// Stripes behind the weekend days of a date axis.
#[component]
pub fn Weekends(
    /// The days that count as the weekend, with Sunday as 0.
    #[prop(default = vec![0, 6])]
    weekend_days: Vec<u32>,
    #[prop(default = "var(--muted-foreground)".to_string(), into)] fill: String,
    #[prop(default = 0.08)] fill_opacity: f64,
) -> impl IntoView {
    let chart = use_chart();
    view! {
        <g data-slot="chart-weekends" clip-path=chart.clip()>
            {move || {
                let ((first, last), rows) = (chart.visible(), chart.rows());
                let (slot, height) = (chart.slot(), chart.plot().1);
                rows[first..last]
                    .iter()
                    .filter(|row| weekend_days.contains(&weekday(row.x)))
                    .map(|row| view! { <rect x=chart.x(row.x) - slot / 2.0 y="0" width=slot height=height fill=fill.clone() fill-opacity=fill_opacity /> })
                    .collect_view()
            }}
        </g>
    }
}

/// How a `Deadline` shades what comes after it.
#[derive(Clone, Copy, PartialEq, Default, Debug)]
pub enum FillType {
    #[default]
    Pattern,
    Gradient,
    Solid,
}

/// A line at a date, with everything after it shaded.
#[component]
pub fn Deadline(
    /// The date, in milliseconds since 1970.
    date: f64,
    #[prop(optional)] fill_type: FillType,
    #[prop(default = "var(--chart-negative, var(--destructive))".to_string(), into)] color: String,
    #[prop(optional, into)] label: String,
) -> impl IntoView {
    let chart = use_chart();
    let id = format!("chart-{}-deadline-{}", chart.id, next_id());
    let paint = match fill_type {
        FillType::Solid => color.clone(),
        _ => format!("url(#{id})"),
    };
    let def = match fill_type {
        FillType::Pattern => view! { <ChartPattern id=id.clone() color=color.clone() size=7.0 /> }.into_any(),
        FillType::Gradient => view! {
            <defs>
                <linearGradient id=id.clone() x1="0" y1="0" x2="1" y2="0">
                    <stop offset="0" stop-color=color.clone() stop-opacity="0.5" />
                    <stop offset="1" stop-color=color.clone() stop-opacity="0" />
                </linearGradient>
            </defs>
        }
        .into_any(),
        FillType::Solid => ().into_any(),
    };
    view! {
        <g data-slot="chart-deadline" clip-path=chart.clip()>
            {def}
            <rect x=move || chart.x(date) y="0" width=move || (chart.plot().0 - chart.x(date)).max(0.0) height=move || chart.plot().1 fill=paint fill-opacity=if fill_type == FillType::Solid { 0.12 } else { 0.5 } />
            <line x1=move || chart.x(date) x2=move || chart.x(date) y1="0" y2=move || chart.plot().1 stroke=color stroke-width="1.5" />
            {(!label.is_empty()).then(|| view! { <text x=move || chart.x(date) + 6.0 y="12" class="fill-muted-foreground text-[10px] font-medium">{label.clone()}</text> })}
        </g>
    }
}

// ---------------------------------------------------------------- events

/// Events pinned to their dates above the plot. Events on one date stack
/// into one marker that fans out on hover, and the tooltip lists them.
#[component]
pub fn ChartMarkers(items: Vec<ChartMarker>) -> impl IntoView {
    let chart = use_chart();
    chart.reserve(Margin::new(22.0, 0.0, 0.0, 0.0));
    chart.markers.set(items.clone());
    on_cleanup(move || {
        chart.markers.try_set(Vec::new());
    });
    let mut groups: Vec<(f64, Vec<ChartMarker>)> = Vec::new();
    for item in items {
        match groups.iter_mut().find(|(x, _)| (*x - item.x).abs() < 1.0) {
            Some((_, group)) => group.push(item),
            None => groups.push((item.x, vec![item])),
        }
    }
    let groups = StoredValue::new(groups);
    chart.overlay(ViewFn::from(move || {
        view! {
            {move || {
                let m = chart.margin();
                let width = chart.plot().0;
                groups
                    .get_value()
                    .into_iter()
                    .filter(|(x, _)| (-1.0..=width + 1.0).contains(&chart.x(*x)))
                    .map(|(x, group)| {
                        let count = group.len();
                        view! {
                            <div data-slot="chart-marker" class="group pointer-events-auto absolute flex -translate-x-1/2" style=format!("left:{:.1}px;top:{:.1}px", m.left + chart.x(x), m.top - 24.0)>
                                {group
                                    .into_iter()
                                    .enumerate()
                                    .map(|(i, marker)| {
                                        view! {
                                            <span
                                                title=marker.label.clone()
                                                class="flex size-5 items-center justify-center rounded-full border-2 border-background text-[10px] font-semibold text-white transition-[margin] duration-200 group-hover:ml-0.5"
                                                style=format!("background:{};z-index:{};{}", marker.color, count - i, if i > 0 { "margin-left:-14px" } else { "" })
                                            >
                                                {marker.icon}
                                            </span>
                                        }
                                    })
                                    .collect_view()}
                            </div>
                        }
                    })
                    .collect_view()
            }}
        }
        .into_any()
    }));
    view! {
        <g data-slot="chart-marker-lines" class="pointer-events-none">
            {move || {
                let height = chart.plot().1;
                groups.get_value().into_iter().map(|(x, group)| view! { <line x1=chart.x(x) x2=chart.x(x) y1="0" y2=height stroke=group[0].color stroke-opacity="0.5" stroke-width="1" stroke-dasharray="2 3" /> }).collect_view()
            }}
        </g>
    }
}

// ---------------------------------------------------------------- selection

fn selection_edges() -> Option<(f64, f64)> {
    let chart = use_chart();
    let rows = chart.rows();
    let (from, to) = chart.selection.get()?;
    Some((chart.x(rows.get(from)?.x), chart.x(rows.get(to)?.x)))
}

/// Makes the plot selectable by a drag, and shades the selected stretch.
#[component]
pub fn SegmentBackground(#[prop(default = "var(--chart-1)".to_string(), into)] fill: String, #[prop(default = 0.12)] fill_opacity: f64) -> impl IntoView {
    let chart = use_chart();
    chart.selectable.set(true);
    view! {
        <g data-slot="chart-segment" clip-path=chart.clip()>
            {move || selection_edges().map(|(from, to)| view! { <rect x=from y="0" width=(to - from).max(0.0) height=chart.plot().1 fill=fill.clone() fill-opacity=fill_opacity /> })}
        </g>
    }
}

fn segment_line(start: bool, stroke: String, dash: &'static str) -> impl IntoView {
    let chart = use_chart();
    chart.selectable.set(true);
    view! {
        <g data-slot="chart-segment-line">
            {move || {
                selection_edges().map(|(from, to)| {
                    let x = if start { from } else { to };
                    view! { <line x1=x x2=x y1="0" y2=chart.plot().1 stroke=stroke.clone() stroke-width="1.5" stroke-dasharray=dash /> }
                })
            }}
        </g>
    }
}

/// A line where the selection starts.
#[component]
pub fn SegmentLineFrom(#[prop(default = "var(--chart-1)".to_string(), into)] stroke: String, #[prop(optional)] stroke_dasharray: &'static str) -> impl IntoView {
    segment_line(true, stroke, stroke_dasharray)
}

/// A line where the selection ends.
#[component]
pub fn SegmentLineTo(#[prop(default = "var(--chart-1)".to_string(), into)] stroke: String, #[prop(optional)] stroke_dasharray: &'static str) -> impl IntoView {
    segment_line(false, stroke, stroke_dasharray)
}
