//! A box plot: how values spread across categories. Pass the raw
//! observations with a category on each row; the chart works out each
//! box's median, quartiles and outliers itself.

// The docs site doesn't use every prop.
#![allow(dead_code)]

pub use super::chart_plot::GroupChart as BoxPlotChart;
pub use super::charts::ChartTooltip as BoxPlotTooltip;
pub use super::charts::XAxis as BoxPlotXAxis;
pub use super::charts::YAxis as BoxPlotYAxis;
use super::chart_frame::{skeleton, use_frame, Skeleton};
use super::chart_plot::{quantile, use_groups, use_plot};
use super::charts::{format_number, TooltipRow};
use leptos::prelude::*;

/// What a box shows of a sample.
#[derive(Clone, PartialEq, Debug)]
pub struct BoxStats {
    pub q1: f64,
    pub median: f64,
    pub q3: f64,
    /// The furthest observations within 1.5 interquartile ranges of the box.
    pub low: f64,
    pub high: f64,
    pub outliers: Vec<f64>,
}

/// A sorted sample's quartiles, whiskers and outliers.
pub fn box_stats(sorted: &[f64]) -> Option<BoxStats> {
    let (first, last) = (*sorted.first()?, *sorted.last()?);
    let (q1, median, q3) = (quantile(sorted, 0.25), quantile(sorted, 0.5), quantile(sorted, 0.75));
    let reach = (q3 - q1) * 1.5;
    let low = sorted.iter().copied().find(|value| *value >= q1 - reach).unwrap_or(first);
    let high = sorted.iter().rev().copied().find(|value| *value <= q3 + reach).unwrap_or(last);
    Some(BoxStats { q1, median, q3, low, high, outliers: sorted.iter().copied().filter(|value| *value < low || *value > high).collect() })
}

/// One series: a box, whiskers and outlier dots per category.
#[component]
pub fn BoxPlot(
    data_key: &'static str,
    /// The series' name in the tooltip.
    #[prop(optional, into)]
    label: String,
    /// Left out, it takes the next theme color.
    #[prop(optional, into)]
    fill: Option<String>,
    #[prop(default = 3.0)] radius: f64,
    /// Each box's share of its slot, up to 88 px.
    #[prop(default = 0.62)]
    box_width: f64,
    #[prop(default = true)] show_outliers: bool,
    /// The other categories' opacity while one is hovered.
    #[prop(default = 0.35)]
    faded_opacity: f64,
) -> impl IntoView {
    let (frame, plot, groups) = (use_frame(), use_plot(), use_groups());
    let name = if label.is_empty() { data_key.to_string() } else { label.clone() };
    let (index, color) = groups.register(data_key, label, fill);
    view! {
        <g data-slot="box-plot" class="chart-fade">
            {move || {
                let (width, height) = frame.size();
                if frame.loading() {
                    return if index == 0 { skeleton(Skeleton::Bars, width, height) } else { ().into_any() };
                }
                groups
                    .categories()
                    .into_iter()
                    .enumerate()
                    .filter_map(|(c, category)| {
                        let stats = box_stats(&groups.values(&category, data_key))?;
                        let (middle, part) = groups.slot(frame, plot, c, index);
                        let thick = (part * box_width).min(88.0);
                        let at = |value: f64| groups.value_at(frame, plot, value);
                        // A rectangle from two values across the box's thickness, whichever way the chart lies.
                        let rect = |from: f64, to: f64, across: f64| {
                            let ((x1, y1), (x2, y2)) = (groups.point(at(from), middle - across / 2.0), groups.point(at(to), middle + across / 2.0));
                            (x1.min(x2), y1.min(y2), (x1 - x2).abs(), (y1 - y2).abs())
                        };
                        let line = |from: f64, to: f64, across: f64| {
                            let ((x1, y1), (x2, y2)) = (groups.point(at(from), middle - across), groups.point(at(to), middle + across));
                            view! { <line x1=x1 y1=y1 x2=x2 y2=y2 stroke=color.clone() stroke-width="1.5" stroke-linecap="round" /> }
                        };
                        let (x, y, w, h) = rect(stats.q1, stats.q3, thick);
                        let rows = vec![
                            TooltipRow { color: color.clone(), label: "Median".to_string(), value: format_number(stats.median) },
                            TooltipRow { color: "transparent".to_string(), label: "Middle half".to_string(), value: format!("{} to {}", format_number(stats.q1), format_number(stats.q3)) },
                            TooltipRow { color: "transparent".to_string(), label: "Whiskers".to_string(), value: format!("{} to {}", format_number(stats.low), format_number(stats.high)) },
                            TooltipRow { color: "transparent".to_string(), label: "Outliers".to_string(), value: stats.outliers.len().to_string() },
                        ];
                        let title = if category.is_empty() { name.clone() } else { format!("{category} · {name}") };
                        let dots = show_outliers.then(|| {
                            stats
                                .outliers
                                .iter()
                                .map(|value| {
                                    let (cx, cy) = groups.point(at(*value), middle);
                                    view! { <circle cx=cx cy=cy r="2.5" fill="none" stroke=color.clone() stroke-width="1.2" /> }
                                })
                                .collect_view()
                        });
                        Some(view! {
                            <g opacity=move || frame.dim(c, faded_opacity) on:pointermove=move |ev| frame.show(&ev, c, title.clone(), rows.clone())>
                                {line(stats.low, stats.q1, 0.0)}
                                {line(stats.q3, stats.high, 0.0)}
                                {line(stats.low, stats.low, thick * 0.25)}
                                {line(stats.high, stats.high, thick * 0.25)}
                                <rect x=x y=y width=w.max(1.0) height=h.max(1.0) rx=radius fill=color.clone() fill-opacity="0.3" stroke=color.clone() stroke-width="1.5" />
                                {line(stats.median, stats.median, thick / 2.0)}
                                {dots}
                            </g>
                        })
                    })
                    .collect_view()
                    .into_any()
            }}
        </g>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn whiskers_stop_at_the_last_value_inside_the_fence() {
        let stats = box_stats(&[1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 30.0]).unwrap();
        assert_eq!((stats.q1, stats.median, stats.q3), (3.0, 5.0, 7.0));
        // The fence is 7 + 1.5 * 4 = 13: 8 is the last value inside it.
        assert_eq!((stats.low, stats.high), (1.0, 8.0));
        assert_eq!(stats.outliers, vec![30.0]);
        assert!(box_stats(&[]).is_none());
    }
}
