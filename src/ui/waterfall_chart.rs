//! A waterfall chart: each row is a step's signed change, and the chart
//! keeps the running total, colors gains and losses, and draws totals from
//! zero. `WaterfallChart` is the kit's plot; `Waterfall` draws the bridge.

// The docs site doesn't use every prop.
#![allow(dead_code)]

pub use super::charts::CartesianChart as WaterfallChart;
use super::charts::{format_number, next_id, use_chart, Mark, Row, Series};
use leptos::prelude::*;

/// One bar of the bridge: the running total before and after it.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Step {
    pub from: f64,
    pub to: f64,
    pub total: bool,
}

/// Walks the rows and keeps the running total. A total row with a value
/// resets the total to it; one without shows the total so far.
pub fn waterfall_steps(rows: &[Row], key: &str, total_key: &str) -> Vec<Step> {
    let mut running = 0.0;
    rows.iter()
        .map(|row| {
            let total = row.get(total_key).is_some_and(|flag| flag != 0.0);
            match (total, row.get(key)) {
                (true, Some(value)) => {
                    running = value;
                    Step { from: 0.0, to: value, total }
                }
                (true, None) => Step { from: 0.0, to: running, total },
                (false, value) => {
                    let from = running;
                    running += value.unwrap_or(0.0);
                    Step { from, to: running, total }
                }
            }
        })
        .collect()
}

/// The rows with a closing total appended, for data that has none.
pub fn with_closing_total(mut rows: Vec<Row>, label: &str, total_key: &'static str) -> Vec<Row> {
    rows.push(Row::named(label, &[(total_key, 1.0)]));
    rows
}

/// The bars, the dashed connectors between them and the value labels.
#[component]
pub fn Waterfall(
    /// The key of each step's signed change.
    data_key: &'static str,
    /// The key that flags a row as a total: any value but zero.
    #[prop(default = "total")]
    total_key: &'static str,
    /// The change's name in the tooltip.
    #[prop(default = "Change".to_string(), into)]
    label: String,
    #[prop(default = "var(--chart-positive, oklch(0.72 0.19 150))".to_string(), into)] positive_fill: String,
    #[prop(default = "var(--chart-negative, var(--destructive))".to_string(), into)] negative_fill: String,
    #[prop(default = "var(--chart-1)".to_string(), into)] total_fill: String,
    #[prop(default = true)] show_connectors: bool,
    #[prop(default = true)] show_values: bool,
    #[prop(optional)] format_value: Option<fn(f64) -> String>,
    #[prop(default = 4.0)] radius: f64,
    /// The other bars' opacity while one is hovered.
    #[prop(default = 0.35)]
    faded_opacity: f64,
) -> impl IntoView {
    let chart = use_chart();
    let id = next_id();
    chart.register(Series { id, key: data_key, keys: Vec::new(), label, color: total_fill.clone(), axis: "left", kind: Mark::Bar, stack: false, zero: true, tooltip: true, dot: false });
    let steps = Memo::new(move |_| waterfall_steps(&chart.rows(), data_key, total_key));
    Effect::new(move |_| {
        let (low, high) = steps.with(|all| all.iter().fold((0.0f64, 0.0f64), |(low, high), step| (low.min(step.from).min(step.to), high.max(step.from).max(step.to))));
        // Room above the tallest bar for its label.
        chart.fit(id, "left", low, high + (high - low) * 0.08, false);
    });
    let print = move |value: f64| format_value.map_or_else(|| format_number(value), |f| f(value));
    view! {
        <g data-slot="chart-waterfall" clip-path=chart.clip() class="chart-fade">
            {move || {
                if chart.loading() {
                    return ().into_any();
                }
                let ((first, last), rows) = (chart.visible(), chart.rows());
                let (offset, width) = chart.bar_band(id);
                let all = steps.get();
                let bars: Vec<(usize, f64, f64, f64, Step)> = (first..last.min(all.len())).map(|i| (i, chart.x(rows[i].x) + offset, chart.y("left", all[i].from), chart.y("left", all[i].to), all[i])).collect();
                let links = show_connectors.then(|| bars.windows(2).map(|pair| view! { <line x1=pair[0].1 + width x2=pair[1].1 y1=pair[0].3 y2=pair[0].3 stroke="var(--muted-foreground)" stroke-opacity="0.6" stroke-dasharray="3 3" /> }).collect_view());
                view! {
                    {links}
                    {bars
                        .into_iter()
                        .map(|(i, x, from, to, step)| {
                            let change = step.to - step.from;
                            let fill = if step.total { total_fill.clone() } else if change >= 0.0 { positive_fill.clone() } else { negative_fill.clone() };
                            let text = if step.total { print(step.to) } else { format!("{}{}", if change > 0.0 { "+" } else { "" }, print(change)) };
                            view! {
                                <g opacity=move || if chart.active.get().is_some_and(|active| active != i) { faded_opacity } else { 1.0 }>
                                    <rect x=x y=from.min(to) width=width height=(from - to).abs().max(1.0) rx=radius.min(width / 2.0).min((from - to).abs() / 2.0) fill=fill />
                                    {show_values.then(|| view! { <text x=x + width / 2.0 y={if change >= 0.0 || step.total { from.min(to) - 6.0 } else { from.max(to) + 13.0 }} text-anchor="middle" class="fill-foreground text-[10px] font-medium tabular-nums">{text}</text> })}
                                </g>
                            }
                        })
                        .collect_view()}
                }
                    .into_any()
            }}
        </g>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn totals_reset_or_report_the_running_total() {
        let rows = vec![
            Row::named("Opening", &[("value", 100.0), ("total", 1.0)]),
            Row::named("Sales", &[("value", 40.0)]),
            Row::named("Refunds", &[("value", -15.0)]),
            Row::named("Closing", &[("total", 1.0)]),
        ];
        let steps = waterfall_steps(&rows, "value", "total");
        assert_eq!(steps[1], Step { from: 100.0, to: 140.0, total: false });
        assert_eq!(steps[2], Step { from: 140.0, to: 125.0, total: false });
        assert_eq!(steps[3], Step { from: 0.0, to: 125.0, total: true });
    }
}
