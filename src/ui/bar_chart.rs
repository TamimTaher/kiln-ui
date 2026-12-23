//! A bar chart: `BarChart` is the kit's plot with a slot per row, and each
//! `Bar` inside it draws one series, grouped side by side or stacked.

// The docs site doesn't use every prop.
#![allow(dead_code)]

pub use super::charts::CartesianChart as BarChart;
pub use super::charts::XAxis as BarXAxis;
pub use super::charts::YAxis as BarYAxis;
use super::charts::{format_number, next_id, use_chart, Chart, Grid, Mark, Row, Series, Status};
use leptos::prelude::*;

/// One bar's box in the plot.
#[derive(Clone, PartialEq, Debug)]
pub struct BarBox {
    pub row: usize,
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
    pub value: f64,
    pub color: String,
}

/// The boxes of one bar series, for the rows in view.
pub fn bar_boxes(chart: Chart, series: &Series) -> Vec<BarBox> {
    let ((first, last), rows) = (chart.visible(), chart.rows());
    let (offset, thick) = chart.bar_band(series.id);
    let flat = chart.options.horizontal;
    rows.iter()
        .enumerate()
        .take(last)
        .skip(first)
        .filter_map(|(i, row)| {
            let value = row.get(series.key)?;
            let base = chart.stack_base(series.id, row);
            let (from, to) = (chart.y(series.axis, base), chart.y(series.axis, base + value));
            let along = chart.x(row.x) + offset;
            // A stacked segment leaves the gap on the side of the one below it.
            let gap = if series.stack && base != 0.0 { chart.options.stack_gap } else { 0.0 };
            let length = ((from - to).abs() - gap).max(0.0);
            let (x, y, width, height) = if flat { (from.min(to) + if value >= 0.0 { gap } else { 0.0 }, along, length, thick) } else { (along, from.min(to) + if value < 0.0 { gap } else { 0.0 }, thick, length) };
            Some(BarBox { row: i, x, y, width, height, value, color: series.color.clone() })
        })
        .collect()
}

/// The boxes of every bar series in the chart.
pub fn all_bar_boxes(chart: Chart) -> Vec<BarBox> {
    chart.series().iter().filter(|s| s.kind == Mark::Bar).flat_map(|s| bar_boxes(chart, s)).collect()
}

/// Where a bar's value is written.
#[derive(Clone, Copy, PartialEq, Default, Debug)]
pub enum ValueLabelPosition {
    /// Inside the bar, at its far end.
    #[default]
    Inside,
    /// In the middle of the bar.
    Center,
    /// Past the bar's end.
    Outside,
}

fn bar_series(id: usize, key: &'static str, label: String, color: String, axis: &'static str, stack: bool) -> Series {
    Series { id, key, keys: vec![key], label, color, axis, kind: Mark::Bar, stack, zero: true, tooltip: true, dot: false }
}

/// One series of bars, read from `data_key`. Several are grouped side by
/// side in each row's slot, or stacked when the chart is `stacked`.
#[component]
pub fn Bar(
    data_key: &'static str,
    /// The series' name in the tooltip.
    #[prop(optional, into)]
    label: String,
    #[prop(default = "var(--chart-1)".to_string(), into)] fill: String,
    /// Overrides the series color for each row.
    #[prop(optional)] row_fill: Option<Callback<Row, String>>,
    /// Gives this row a persistent dashed outline.
    #[prop(optional)] highlighted_index: Option<usize>,
    /// The corners' radius.
    #[prop(default = 4.0)]
    radius: f64,
    #[prop(default = "left")] y_axis_id: &'static str,
    /// The other bars' opacity while one row is hovered.
    #[prop(default = 0.3)]
    faded_opacity: f64,
    /// Writes each value on its bar. Values that don't fit are left out.
    #[prop(optional)]
    show_value: bool,
    #[prop(optional)] value_label_formatter: Option<fn(f64) -> String>,
    /// Uses text from the row in place of the numeric value label.
    #[prop(optional)] value_label: Option<Callback<Row, String>>,
    /// Writes the category at the start of each horizontal bar.
    #[prop(optional)] show_category_label: bool,
    #[prop(optional)] value_label_position: ValueLabelPosition,
    #[prop(default = "var(--background)".to_string(), into)] value_label_color: String,
    /// Whether the bars grow from the baseline on entry.
    #[prop(default = true)]
    animate: bool,
) -> impl IntoView {
    let chart = use_chart();
    let id = next_id();
    let series = bar_series(id, data_key, label, fill.clone(), y_axis_id, chart.options.stacked);
    chart.register(series.clone());
    let flat = chart.options.horizontal;
    let grow = match (animate, flat) {
        (false, _) => "",
        (true, false) => "chart-grow",
        (true, true) => "chart-grow-x",
    };
    let print = move |value: f64| value_label_formatter.map_or_else(|| format_number(value), |f| f(value));
    view! {
        <g data-slot="chart-bar" clip-path=chart.clip()>
            {move || {
                let (width, height) = chart.plot();
                if chart.loading() {
                    let boxes = bar_boxes(chart, &series);
                    let boxes: Vec<(f64, f64, f64, f64)> = if boxes.is_empty() {
                        // No rows yet: eight bars of made-up heights.
                        (0..8).map(|i| {
                            let share = 0.35 + 0.5 * ((i as f64 * 1.9 + id as f64).sin() * 0.5 + 0.5);
                            let slot = width / 8.0;
                            (slot * i as f64 + slot * 0.2, height * (1.0 - share), slot * 0.6, height * share)
                        }).collect()
                    } else {
                        boxes.iter().map(|b| (b.x, b.y, b.width, b.height)).collect()
                    };
                    return view! {
                        <g class="chart-pulse">
                            {boxes.into_iter().map(|(x, y, w, h)| view! { <rect x=x y=y width=w height=h rx=radius fill="var(--muted-foreground)" fill-opacity="0.35" /> }).collect_view()}
                        </g>
                    }
                        .into_any();
                }
                let rows = chart.rows();
                let mut boxes = bar_boxes(chart, &series);
                if let Some(fill) = row_fill {
                    for bar in &mut boxes {
                        bar.color = fill.run(rows[bar.row].clone());
                    }
                }
                let draw = move |bar: &BarBox| {
                    let outlined = highlighted_index == Some(bar.row);
                    view! {
                        <rect
                            x=bar.x y=bar.y width=bar.width height=bar.height
                            rx=radius.min(bar.width / 2.0).min(bar.height / 2.0)
                            fill=bar.color.clone()
                            fill-opacity=if outlined { 0.72 } else { 1.0 }
                            stroke=outlined.then(|| bar.color.clone())
                            stroke-width=outlined.then_some("2")
                            stroke-dasharray=outlined.then_some("4 3")
                        />
                    }
                };
                let lit = boxes.clone();
                let color = value_label_color.clone();
                let labels = show_value.then(|| {
                    boxes
                        .iter()
                        .filter_map(|b| {
                            let text = value_label.map_or_else(|| print(b.value), |label| label.run(rows[b.row].clone()));
                            let room = text.len() as f64 * 6.4 + 6.0;
                            let outside = value_label_position == ValueLabelPosition::Outside;
                            let fits = if flat { outside || (b.width > room && b.height > 12.0) } else { outside || (b.width > room && b.height > 16.0) };
                            if !fits {
                                return None;
                            }
                            let up = b.value >= 0.0;
                            let (x, y, anchor) = match (flat, value_label_position) {
                                (false, ValueLabelPosition::Inside) => (b.x + b.width / 2.0, if up { b.y + 13.0 } else { b.y + b.height - 5.0 }, "middle"),
                                (false, ValueLabelPosition::Center) => (b.x + b.width / 2.0, b.y + b.height / 2.0 + 4.0, "middle"),
                                (false, ValueLabelPosition::Outside) => (b.x + b.width / 2.0, if up { b.y - 5.0 } else { b.y + b.height + 12.0 }, "middle"),
                                (true, ValueLabelPosition::Inside) => (if up { b.x + b.width - 6.0 } else { b.x + 6.0 }, b.y + b.height / 2.0 + 4.0, if up { "end" } else { "start" }),
                                (true, ValueLabelPosition::Center) => (b.x + b.width / 2.0, b.y + b.height / 2.0 + 4.0, "middle"),
                                (true, ValueLabelPosition::Outside) => (if up { b.x + b.width + 6.0 } else { b.x - 6.0 }, b.y + b.height / 2.0 + 4.0, if up { "start" } else { "end" }),
                            };
                            let fill = if outside { "var(--foreground)".to_string() } else { color.clone() };
                            Some(view! { <text x=x y=y text-anchor=anchor fill=fill class="pointer-events-none text-[10px] font-medium tabular-nums">{text}</text> })
                        })
                        .collect_view()
                });
                view! {
                    <g class=grow opacity=move || if chart.active.get().is_some() { faded_opacity } else { 1.0 }>
                        {boxes.iter().map(draw).collect_view()}
                    </g>
                    // The hovered row's bar again, at full strength over the faded ones.
                    {move || {
                        let active = chart.active.get()?;
                        let b = lit.iter().find(|b| b.row == active)?;
                        Some(draw(b))
                    }}
                    {labels}
                    {(flat && show_category_label).then(|| boxes.iter().filter_map(|bar| {
                        let label = &rows[bar.row].label;
                        (bar.width > label.chars().count() as f64 * 6.4 + 12.0 && bar.height > 12.0).then(|| view! {
                            <text data-slot="bar-category-label" x=bar.x + 6.0 y=bar.y + bar.height / 2.0 + 4.0 fill=value_label_color.clone() class="pointer-events-none text-[10px]">{label.clone()}</text>
                        })
                    }).collect_view())}
                }
                    .into_any()
            }}
        </g>
    }
}

/// A series of bars drawn as columns of rounded squares.
#[component]
pub fn BarSquares(
    data_key: &'static str,
    #[prop(optional, into)] label: String,
    #[prop(default = "var(--chart-1)".to_string(), into)] fill: String,
    /// Pixels between two squares.
    #[prop(default = 2.0)]
    square_gap: f64,
    /// Fades the squares from the baseline to the top of each column.
    #[prop(optional)]
    gradient: bool,
    #[prop(default = "left")] y_axis_id: &'static str,
    #[prop(default = 0.3)] faded_opacity: f64,
) -> impl IntoView {
    let chart = use_chart();
    let series = bar_series(next_id(), data_key, label, fill, y_axis_id, false);
    chart.register(series.clone());
    view! {
        <g data-slot="chart-bar-squares" clip-path=chart.clip() class="chart-fade">
            {move || {
                if chart.loading() {
                    return ().into_any();
                }
                bar_boxes(chart, &series)
                    .into_iter()
                    .map(|b| {
                        let size = b.width;
                        let count = (((b.height + square_gap) / (size + square_gap)).round() as usize).max(usize::from(b.value != 0.0));
                        let row = b.row;
                        view! {
                            <g opacity=move || if chart.active.get().is_some_and(|active| active != row) { faded_opacity } else { 1.0 }>
                                {(0..count)
                                    .map(|k| {
                                        let y = b.y + b.height - (k + 1) as f64 * size - k as f64 * square_gap;
                                        let strength = if gradient { 0.3 + 0.7 * (k + 1) as f64 / count as f64 } else { 1.0 };
                                        view! { <rect x=b.x y=y width=size height=size rx=size * 0.24 fill=b.color.clone() fill-opacity=strength /> }
                                    })
                                    .collect_view()}
                            </g>
                        }
                    })
                    .collect_view()
                    .into_any()
            }}
        </g>
    }
}

/// A faint track the full height of the plot behind every bar.
#[component]
pub fn BarColumnTrack(#[prop(default = "var(--muted-foreground)".to_string(), into)] fill: String, #[prop(default = 0.1)] fill_opacity: f64, #[prop(default = 4.0)] radius: f64) -> impl IntoView {
    let chart = use_chart();
    view! {
        <g data-slot="chart-bar-track">
            {move || {
                let ((first, last), rows) = (chart.visible(), chart.rows());
                let (width, height) = chart.plot();
                let bands: Vec<(f64, f64)> = chart.series().iter().filter(|s| s.kind == Mark::Bar).map(|s| chart.bar_band(s.id)).collect();
                rows[first..last]
                    .iter()
                    .flat_map(|row| bands.iter().map(|(offset, thick)| (chart.x(row.x) + offset, *thick)).collect::<Vec<_>>())
                    .map(|(along, thick)| {
                        let (x, y, w, h) = if chart.options.horizontal { (0.0, along, width, thick) } else { (along, 0.0, thick, height) };
                        view! { <rect x=x y=y width=w height=h rx=radius fill=fill.clone() fill-opacity=fill_opacity /> }
                    })
                    .collect_view()
            }}
        </g>
    }
}

#[derive(Clone, Copy)]
struct Depth(f64);

/// Gives the bars inside it a depth for `BarDepthBack` and `BarDepthFront`
/// to draw: write the back before the `Bar` and the front after it.
#[component]
pub fn BarDepthProvider(
    /// How far the bars reach back, in pixels.
    #[prop(default = 8.0)]
    depth: f64,
    children: Children,
) -> impl IntoView {
    super::charts::isolated(move || {
    provide_context(Depth(depth));
    children()
    })
}

/// The side and top faces of every bar.
#[component]
pub fn BarDepthBack() -> impl IntoView {
    let chart = use_chart();
    let depth = use_context::<Depth>().map_or(8.0, |depth| depth.0);
    view! {
        <g data-slot="chart-bar-depth-back" class="chart-fade">
            {move || {
                if chart.loading() {
                    return ().into_any();
                }
                all_bar_boxes(chart)
                    .into_iter()
                    .filter(|b| b.height > 0.0)
                    .map(|b| {
                        let (x, y, w, h, d) = (b.x, b.y, b.width, b.height, depth);
                        view! {
                            <path d=format!("M{},{y}l{d},{}v{h}l{},{d}z", x + w, -d, -d) fill=format!("color-mix(in oklab, {} 62%, black)", b.color) />
                            <path d=format!("M{x},{y}l{d},{}h{w}l{},{d}z", -d, -d) fill=format!("color-mix(in oklab, {} 78%, white)", b.color) />
                        }
                    })
                    .collect_view()
                    .into_any()
            }}
        </g>
    }
}

/// A glass sheen over the front of every bar.
#[component]
pub fn BarDepthFront() -> impl IntoView {
    let chart = use_chart();
    let id = format!("chart-{}-glass-{}", chart.id, next_id());
    view! {
        <g data-slot="chart-bar-depth-front" class="pointer-events-none chart-fade">
            <defs>
                <linearGradient id=id.clone() x1="0" y1="0" x2="1" y2="0">
                    <stop offset="0" stop-color="#fff" stop-opacity="0.32" />
                    <stop offset="0.5" stop-color="#fff" stop-opacity="0.04" />
                    <stop offset="1" stop-color="#000" stop-opacity="0.12" />
                </linearGradient>
            </defs>
            {move || {
                if chart.loading() {
                    return ().into_any();
                }
                all_bar_boxes(chart).into_iter().map(|b| view! { <rect x=b.x y=b.y width=b.width height=b.height fill=format!("url(#{id})") /> }).collect_view().into_any()
            }}
        </g>
    }
}

/// A pulsing outline around one row's bars, such as the current month.
#[component]
pub fn BarPulse(
    /// The row to mark.
    index: usize,
    #[prop(default = "var(--foreground)".to_string(), into)] stroke: String,
) -> impl IntoView {
    let chart = use_chart();
    view! {
        <g data-slot="chart-bar-pulse" class="pointer-events-none">
            {move || {
                all_bar_boxes(chart)
                    .into_iter()
                    .filter(|b| b.row == index && !chart.loading())
                    .map(|b| view! { <rect class="chart-pulse" x=b.x - 3.0 y=b.y - 3.0 width=b.width + 6.0 height=b.height + 6.0 rx="5" fill="none" stroke=stroke.clone() stroke-width="1.5" /> })
                    .collect_view()
            }}
        </g>
    }
}

/// The chart's place while there are no rows to pass at all.
#[component]
pub fn BarChartLoading(
    /// A short line of text over the skeleton.
    #[prop(optional, into)]
    label: String,
    #[prop(default = "2 / 1")] aspect_ratio: &'static str,
    #[prop(optional, into)] class: String,
) -> impl IntoView {
    view! {
        <BarChart data={Vec::<Row>::new()} status=Status::Loading loading_label=label aspect_ratio=aspect_ratio class=class aria_label="Loading chart">
            <Grid horizontal=true />
            <Bar data_key="value" />
        </BarChart>
    }
}
