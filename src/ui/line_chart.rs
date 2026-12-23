//! A line chart: `LineChart` is the kit's plot, and each `Line` inside it
//! draws one series from the rows.

// The docs site doesn't use every prop.
#![allow(dead_code)]

pub use super::charts::CartesianChart as LineChart;
use super::charts::{line_path, next_id, skeleton_path, use_chart, Curve, Grid, Mark, Row, Series, Status};
use leptos::prelude::*;

/// Thins a run of points to a few per pixel column, keeping each column's
/// first, lowest, highest and last, so a long series draws fast and still
/// shows its spikes.
pub fn decimate(points: Vec<(f64, f64)>, width: f64) -> Vec<(f64, f64)> {
    if (points.len() as f64) < width * 4.0 {
        return points;
    }
    let mut out: Vec<(f64, f64)> = Vec::with_capacity(width as usize * 4);
    let mut start = 0;
    while start < points.len() {
        let column = points[start].0.floor();
        let mut end = start;
        while end + 1 < points.len() && points[end + 1].0.floor() == column {
            end += 1;
        }
        let run = &points[start..=end];
        let low = run.iter().enumerate().min_by(|a, b| a.1 .1.total_cmp(&b.1 .1)).map_or(0, |(i, _)| i);
        let high = run.iter().enumerate().max_by(|a, b| a.1 .1.total_cmp(&b.1 .1)).map_or(0, |(i, _)| i);
        let mut keep = vec![0, low.min(high), low.max(high), run.len() - 1];
        keep.dedup();
        out.extend(keep.into_iter().map(|i| run[i]));
        start = end + 1;
    }
    out
}

/// One series, drawn as a line through the rows' values for `data_key`.
/// A row without the key leaves a gap.
#[component]
pub fn Line(
    data_key: &'static str,
    /// The series' name in the tooltip.
    #[prop(optional, into)]
    label: String,
    #[prop(default = "var(--chart-line-primary, var(--chart-1))".to_string(), into)] stroke: String,
    #[prop(default = 2.0)] stroke_width: f64,
    #[prop(optional)] curve: Curve,
    /// The scale it is measured on. A `YAxis` with the same id labels it.
    #[prop(default = "left")]
    y_axis_id: &'static str,
    /// The row from which the line is dashed, for values that haven't settled.
    #[prop(optional)]
    dash_from_index: Option<usize>,
    #[prop(default = "5 5")] dash_array: &'static str,
    /// A dot on every row.
    #[prop(optional)]
    show_markers: bool,
    /// Custom SVG marker drawn at the point's origin.
    #[prop(optional)]
    point_marker: Option<Callback<Row, AnyView>>,
    /// Text label for each point.
    #[prop(optional)]
    point_label: Option<Callback<Row, String>>,
    /// Fades both ends of the line out toward the plot's edges.
    #[prop(optional)]
    fade_edges: bool,
    /// A soft halo in the line's color.
    #[prop(optional)]
    glow: bool,
    /// Whether the line draws in from the left on entry.
    #[prop(default = true)]
    animate: bool,
    /// Whether the scale has to reach zero.
    #[prop(default = true)]
    from_zero: bool,
) -> impl IntoView {
    let chart = use_chart();
    let id = next_id();
    chart.register(Series { id, key: data_key, keys: vec![data_key], label, color: stroke.clone(), axis: y_axis_id, kind: Mark::Line, stack: false, zero: from_zero, tooltip: true, dot: true });
    let runs = move || {
        let ((first, last), rows) = (chart.visible(), chart.rows());
        let mut runs: Vec<Vec<(usize, f64, f64)>> = vec![Vec::new()];
        for (i, row) in rows.iter().enumerate().take(last).skip(first) {
            match row.get(data_key) {
                Some(value) => runs.last_mut().unwrap().push((i, chart.x(row.x), chart.y(y_axis_id, value))),
                None if !runs.last().unwrap().is_empty() => runs.push(Vec::new()),
                None => {}
            }
        }
        runs.retain(|run| !run.is_empty());
        runs
    };
    let halo = glow.then(|| format!("filter:drop-shadow(0 0 6px {stroke})"));
    view! {
        <g data-slot="chart-line" clip-path=if animate { chart.reveal() } else { chart.clip() } mask=fade_edges.then(|| chart.fade())>
            {move || {
                let (width, height) = chart.plot();
                if chart.loading() {
                    return view! { <path class="chart-pulse" d=skeleton_path(width, height, id as f64) fill="none" stroke="var(--muted-foreground)" stroke-opacity="0.5" stroke-width=stroke_width stroke-linecap="round" /> }
                        .into_any();
                }
                let rows = chart.rows();
                runs()
                    .into_iter()
                    .map(|run| {
                        let split = dash_from_index.and_then(|from| run.iter().position(|(i, _, _)| *i >= from)).unwrap_or(run.len());
                        let points: Vec<(f64, f64)> = run.iter().map(|(_, x, y)| (*x, *y)).collect();
                        let solid = decimate(points[..(split + 1).min(points.len())].to_vec(), width);
                        let dashed = if split < points.len() { points[split..].to_vec() } else { Vec::new() };
                        view! {
                            <path d=line_path(&solid, curve) fill="none" stroke=stroke.clone() stroke-width=stroke_width stroke-linecap="round" stroke-linejoin="round" style=halo.clone() />
                            {(dashed.len() > 1).then(|| view! { <path d=line_path(&dashed, curve) fill="none" stroke=stroke.clone() stroke-width=stroke_width stroke-linecap="round" stroke-dasharray=dash_array /> })}
                            {if let Some(marker) = point_marker {
                                Some(run.iter().map(|(index, x, y)| view! {
                                    <g data-slot="line-marker" transform=format!("translate({x},{y})") class="pointer-events-none">
                                        {marker.run(rows[*index].clone())}
                                    </g>
                                }).collect_view().into_any())
                            } else {
                                show_markers.then(|| points.iter().map(|(x, y)| view! { <circle cx=*x cy=*y r=stroke_width + 1.5 fill="var(--background)" stroke=stroke.clone() stroke-width=stroke_width /> }).collect_view().into_any())
                            }}
                            {point_label.map(|label| run.iter().filter(|(_, x, _)| *x >= 0.0 && *x <= width).map(|(index, x, y)| {
                                let (x, anchor) = if *x < 16.0 { (*x + 2.0, "start") } else if *x > width - 16.0 { (*x - 2.0, "end") } else { (*x, "middle") };
                                let y = if *y > 16.0 { *y - 9.0 } else { *y + 16.0 };
                                view! { <text data-slot="line-label" x=x y=y text-anchor=anchor class="pointer-events-none fill-foreground text-[10px]">{label.run(rows[*index].clone())}</text> }
                            }).collect_view())}
                        }
                    })
                    .collect_view()
                    .into_any()
            }}
        </g>
    }
}

/// The chart's place while there are no rows to pass at all: a pulsing
/// line over a shimmering grid.
#[component]
pub fn LineChartLoading(
    /// A short line of text over the skeleton.
    #[prop(optional, into)]
    label: String,
    #[prop(default = "2 / 1")] aspect_ratio: &'static str,
    #[prop(optional, into)] class: String,
) -> impl IntoView {
    view! {
        <LineChart data={Vec::<Row>::new()} status=Status::Loading loading_label=label aspect_ratio=aspect_ratio class=class aria_label="Loading chart">
            <Grid horizontal=true />
            <Line data_key="value" />
        </LineChart>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_long_series_keeps_its_spike_when_thinned() {
        let mut points: Vec<(f64, f64)> = (0..10_000).map(|i| (i as f64 / 100.0, 50.0)).collect();
        points[4321].1 = 5.0;
        let thin = decimate(points, 100.0);
        assert!(thin.len() <= 400);
        assert!(thin.iter().any(|point| point.1 == 5.0));
    }
}
