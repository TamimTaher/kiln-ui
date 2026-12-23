//! A lollipop chart: a thin stem from zero and a dot at the value, lighter
//! than bars when there are many categories. `LollipopChart` is the kit's
//! plot; `Lollipop` draws the stems, the heads and their labels.

// The docs site doesn't use every prop.
#![allow(dead_code)]

pub use super::charts::CartesianChart as LollipopChart;
use super::charts::{format_number, next_id, use_chart, Mark, Series};
use leptos::prelude::*;

/// The stems, the heads and, with `show_values`, a label on each head.
#[component]
pub fn Lollipop(
    data_key: &'static str,
    /// The series' name in the tooltip.
    #[prop(optional, into)]
    label: String,
    #[prop(default = "var(--chart-1)".to_string(), into)] color: String,
    /// The head's radius.
    #[prop(default = 5.0)]
    radius: f64,
    /// The stem's width.
    #[prop(default = 2.0)]
    stroke_width: f64,
    #[prop(default = 0.5)] stem_opacity: f64,
    /// Writes each value beside its head.
    #[prop(optional)]
    show_values: bool,
    #[prop(optional)] format_value: Option<fn(f64) -> String>,
    /// The other lollipops' opacity while one is hovered.
    #[prop(default = 0.3)]
    faded_opacity: f64,
) -> impl IntoView {
    let chart = use_chart();
    let id = next_id();
    chart.register(Series { id, key: data_key, keys: vec![data_key], label, color: color.clone(), axis: "left", kind: Mark::Bar, stack: false, zero: true, tooltip: true, dot: false });
    let flat = chart.options.horizontal;
    view! {
        <g data-slot="chart-lollipop" class=if flat { "chart-grow-x" } else { "chart-grow" }>
            {move || {
                if chart.loading() {
                    return ().into_any();
                }
                let ((first, last), rows) = (chart.visible(), chart.rows());
                let zero = chart.y("left", 0.0);
                rows.iter()
                    .enumerate()
                    .take(last)
                    .skip(first)
                    .filter_map(|(i, row)| {
                        let value = row.get(data_key)?;
                        let (along, end) = (chart.x(row.x), chart.y("left", value));
                        let ((x1, y1), (x2, y2)) = (chart.point(along, zero), chart.point(along, end));
                        let up = value >= 0.0;
                        let (lx, ly, anchor) = match (flat, up) {
                            (true, true) => (x2 + radius + 6.0, y2 + 4.0, "start"),
                            (true, false) => (x2 - radius - 6.0, y2 + 4.0, "end"),
                            (false, true) => (x2, y2 - radius - 6.0, "middle"),
                            (false, false) => (x2, y2 + radius + 14.0, "middle"),
                        };
                        let text = format_value.map_or_else(|| format_number(value), |f| f(value));
                        Some(view! {
                            <g opacity=move || if chart.active.get().is_some_and(|active| active != i) { faded_opacity } else { 1.0 }>
                                <line x1=x1 y1=y1 x2=x2 y2=y2 stroke=color.clone() stroke-opacity=stem_opacity stroke-width=stroke_width stroke-linecap="round" />
                                <circle cx=x2 cy=y2 r=radius fill=color.clone() />
                                {show_values.then(|| view! { <text x=lx y=ly text-anchor=anchor class="fill-foreground text-[10px] font-medium tabular-nums">{text}</text> })}
                            </g>
                        })
                    })
                    .collect_view()
                    .into_any()
            }}
        </g>
    }
}
