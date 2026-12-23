//! A composed chart: bars, lines, areas, dots and candles on one date axis.
//! `ComposedChart` is the kit's plot; the series come from the other charts'
//! files, and this one adds the bar under its composed name and a line that
//! changes color where it crosses zero.

// The docs site doesn't use every prop.
#![allow(dead_code)]

pub use super::bar_chart::Bar as SeriesBar;
pub use super::charts::CartesianChart as ComposedChart;
use super::charts::{line_path, next_id, use_chart, Curve, Mark, Series};
use leptos::prelude::*;

/// A line that is one color above zero and another below it.
#[component]
pub fn ProfitLossLine(
    data_key: &'static str,
    /// The series' name in the tooltip.
    #[prop(optional, into)]
    label: String,
    #[prop(default = "var(--chart-positive, oklch(0.72 0.19 150))".to_string(), into)] positive_color: String,
    #[prop(default = "var(--chart-negative, var(--destructive))".to_string(), into)] negative_color: String,
    #[prop(default = 2.0)] stroke_width: f64,
    #[prop(optional)] curve: Curve,
    #[prop(default = "left")] y_axis_id: &'static str,
) -> impl IntoView {
    let chart = use_chart();
    let id = next_id();
    chart.register(Series { id, key: data_key, keys: vec![data_key], label, color: positive_color.clone(), axis: y_axis_id, kind: Mark::Line, stack: false, zero: true, tooltip: true, dot: true });
    let ramp = format!("chart-{}-profit-{id}", chart.id);
    let path = move || {
        let ((first, last), rows) = (chart.visible(), chart.rows());
        let points: Vec<(f64, f64)> = rows[first..last].iter().filter_map(|row| row.get(data_key).map(|value| (chart.x(row.x), chart.y(y_axis_id, value)))).collect();
        line_path(&points, curve)
    };
    // The gradient runs the height of the plot and switches color at zero.
    let zero = move || (chart.y(y_axis_id, 0.0) / chart.plot().1).clamp(0.0, 1.0);
    view! {
        <g data-slot="chart-profit-loss" clip-path=chart.reveal()>
            <defs>
                <linearGradient id=ramp.clone() gradientUnits="userSpaceOnUse" x1="0" x2="0" y1="0" y2=move || chart.plot().1>
                    <stop offset="0" stop-color=positive_color.clone() />
                    <stop offset=zero stop-color=positive_color />
                    <stop offset=zero stop-color=negative_color.clone() />
                    <stop offset="1" stop-color=negative_color />
                </linearGradient>
            </defs>
            <path d=path fill="none" stroke=format!("url(#{ramp})") stroke-width=stroke_width stroke-linecap="round" stroke-linejoin="round" />
        </g>
    }
}
