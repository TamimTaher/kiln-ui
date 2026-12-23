//! A violin plot: the full shape of each category's values, so a second
//! peak or a long tail stays visible. The middle half and the median sit
//! inside every violin.

// The docs site doesn't use every prop.
#![allow(dead_code)]

pub use super::chart_plot::GroupChart as ViolinChart;
pub use super::charts::ChartTooltip as ViolinTooltip;
pub use super::charts::XAxis as ViolinXAxis;
pub use super::charts::YAxis as ViolinYAxis;
use super::chart_frame::{skeleton, use_frame, Skeleton};
use super::chart_plot::{bin_counts, quantile, smooth, use_groups, use_plot, Scale};
use super::charts::{format_number, TooltipRow};
use leptos::prelude::*;

/// One series: a violin per category, with its range, middle half and
/// median inside. Each violin is scaled to its own peak, so widths compare
/// shapes, not counts.
#[component]
pub fn Violin(
    data_key: &'static str,
    /// The series' name in the tooltip.
    #[prop(optional, into)]
    label: String,
    /// Left out, it takes the next theme color.
    #[prop(optional, into)]
    fill: Option<String>,
    /// How many slices of the range the values are counted in before smoothing.
    #[prop(default = 28)]
    bins: usize,
    /// A violin's peak width, as a share of its slot.
    #[prop(default = 0.9)]
    violin_width: f64,
    /// The range, the middle half and the median inside the violin.
    #[prop(default = true)]
    show_box: bool,
    /// The other categories' opacity while one is hovered.
    #[prop(default = 0.35)]
    faded_opacity: f64,
) -> impl IntoView {
    let (frame, plot, groups) = (use_frame(), use_plot(), use_groups());
    let name = if label.is_empty() { data_key.to_string() } else { label.clone() };
    let (index, color) = groups.register(data_key, label, fill);
    view! {
        <g data-slot="violin" class="chart-fade">
            {move || {
                let (width, height) = frame.size();
                if frame.loading() {
                    return if index == 0 { skeleton(Skeleton::Bars, width, height) } else { ().into_any() };
                }
                let flat = groups.horizontal();
                let (low, high) = if flat { plot.x.with(Scale::range) } else { plot.y.with(Scale::range) };
                groups
                    .categories()
                    .into_iter()
                    .enumerate()
                    .filter_map(|(c, category)| {
                        let values = groups.values(&category, data_key);
                        if values.is_empty() {
                            return None;
                        }
                        let (middle, part) = groups.slot(frame, plot, c, index);
                        let profile = smooth(bin_counts(&values, low, high, bins), 2);
                        let peak = profile.iter().copied().fold(0.0, f64::max).max(1e-9);
                        let half = part * violin_width / 2.0;
                        let at = |value: f64| groups.value_at(frame, plot, value);
                        // Up one side and back down the other, between the sample's ends.
                        let slice = (high - low) / profile.len() as f64;
                        let edge: Vec<(f64, f64)> = profile.iter().enumerate().map(|(i, count)| (low + slice * (i as f64 + 0.5), count / peak * half)).filter(|(value, _)| *value >= values[0] - slice && *value <= values[values.len() - 1] + slice).collect();
                        let side = |sign: f64| edge.iter().map(|(value, reach)| groups.point(at(*value), middle + sign * reach)).collect::<Vec<_>>();
                        let outline: String = side(1.0).into_iter().chain(side(-1.0).into_iter().rev()).enumerate().map(|(i, (x, y))| format!("{}{x:.1},{y:.1}", if i == 0 { "M" } else { "L" })).collect::<String>() + "Z";
                        let (q1, median, q3) = (quantile(&values, 0.25), quantile(&values, 0.5), quantile(&values, 0.75));
                        let inner = show_box.then(|| {
                            let ((x1, y1), (x2, y2)) = (groups.point(at(values[0]), middle), groups.point(at(values[values.len() - 1]), middle));
                            let ((bx1, by1), (bx2, by2)) = (groups.point(at(q1), middle), groups.point(at(q3), middle));
                            let (mx, my) = groups.point(at(median), middle);
                            view! {
                                <line x1=x1 y1=y1 x2=x2 y2=y2 stroke="var(--foreground)" stroke-opacity="0.5" stroke-width="1" />
                                <line x1=bx1 y1=by1 x2=bx2 y2=by2 stroke="var(--foreground)" stroke-width="5" stroke-linecap="round" />
                                <circle cx=mx cy=my r="2.5" fill="var(--background)" />
                            }
                        });
                        let rows = vec![
                            TooltipRow { color: color.clone(), label: "Median".to_string(), value: format_number(median) },
                            TooltipRow { color: "transparent".to_string(), label: "Middle half".to_string(), value: format!("{} to {}", format_number(q1), format_number(q3)) },
                            TooltipRow { color: "transparent".to_string(), label: "Observations".to_string(), value: values.len().to_string() },
                        ];
                        let title = if category.is_empty() { name.clone() } else { format!("{category} · {name}") };
                        Some(view! {
                            <g opacity=move || frame.dim(c, faded_opacity) on:pointermove=move |ev| frame.show(&ev, c, title.clone(), rows.clone())>
                                <path d=outline fill=color.clone() fill-opacity="0.35" stroke=color.clone() stroke-width="1.5" stroke-linejoin="round" />
                                {inner}
                            </g>
                        })
                    })
                    .collect_view()
                    .into_any()
            }}
        </g>
    }
}
