//! A ridgeline plot: many distributions in little height, one ridge per
//! category, each reaching into the row above it.

// The docs site doesn't use every prop.
#![allow(dead_code)]

pub use super::chart_plot::GroupChart as RidgelineChart;
pub use super::charts::ChartTooltip as RidgelineTooltip;
pub use super::charts::XAxis as RidgelineXAxis;
pub use super::charts::YAxis as RidgelineYAxis;
use super::chart_frame::{palette, skeleton, use_frame, Skeleton};
use super::chart_plot::{bin_counts, quantile, smooth, use_groups, use_plot, Scale};
use super::charts::{format_number, line_path, Curve, Margin, TooltipRow};
use leptos::prelude::*;

/// The value column, smoothed into a ridge per category. Every ridge is
/// scaled to its own peak, so heights compare shapes, not counts.
#[component]
pub fn Ridgeline(
    data_key: &'static str,
    /// The series' name in the tooltip.
    #[prop(optional, into)]
    label: String,
    /// One color for every ridge. Left out, each row takes the next theme color.
    #[prop(optional, into)]
    fill: Option<String>,
    /// A ridge's peak height, in rows.
    #[prop(default = 1.6)]
    overlap: f64,
    /// How many slices of the range each profile is counted in before smoothing.
    #[prop(default = 32)]
    bins: usize,
    #[prop(default = 1.5)] stroke_width: f64,
    /// The other ridges' opacity while one is hovered.
    #[prop(default = 0.35)]
    faded_opacity: f64,
) -> impl IntoView {
    let (frame, plot, groups) = (use_frame(), use_plot(), use_groups());
    let name = if label.is_empty() { data_key.to_string() } else { label.clone() };
    groups.register(data_key, label, fill.clone());
    // Ridges lie in rows, with the values along the bottom.
    groups.prefer_horizontal();
    // The top ridge needs room above its row.
    plot.reserve(Margin::new(22.0, 0.0, 0.0, 0.0));
    view! {
        <g data-slot="ridgeline" class="chart-fade">
            {move || {
                let (width, height) = frame.size();
                if frame.loading() {
                    return skeleton(Skeleton::Rows, width, height);
                }
                let (low, high) = plot.x.with(Scale::range);
                groups
                    .categories()
                    .into_iter()
                    .enumerate()
                    .filter_map(|(c, category)| {
                        let values = groups.values(&category, data_key);
                        if values.is_empty() {
                            return None;
                        }
                        let (start, size) = groups.band(frame, plot, c);
                        let floor = start + size;
                        let profile = smooth(bin_counts(&values, low, high, bins), 3);
                        let peak = profile.iter().copied().fold(0.0, f64::max).max(1e-9);
                        let slice = (high - low) / profile.len() as f64;
                        let mut points: Vec<(f64, f64)> = vec![(plot.x_at(frame, low), floor)];
                        points.extend(profile.iter().enumerate().map(|(i, count)| (plot.x_at(frame, low + slice * (i as f64 + 0.5)), floor - count / peak * size * overlap)));
                        points.push((plot.x_at(frame, high), floor));
                        let outline = line_path(&points, Curve::Monotone);
                        let color = fill.clone().unwrap_or_else(|| palette(c));
                        let rows = vec![
                            TooltipRow { color: color.clone(), label: "Median".to_string(), value: format_number(quantile(&values, 0.5)) },
                            TooltipRow { color: "transparent".to_string(), label: "Middle half".to_string(), value: format!("{} to {}", format_number(quantile(&values, 0.25)), format_number(quantile(&values, 0.75))) },
                            TooltipRow { color: "transparent".to_string(), label: "Observations".to_string(), value: values.len().to_string() },
                        ];
                        let title = format!("{category} · {name}");
                        Some(view! {
                            <g opacity=move || frame.dim(c, faded_opacity) on:pointermove=move |ev| frame.show(&ev, c, title.clone(), rows.clone())>
                                // A ridge covers the ones behind it, so its fill is opaque under a tint.
                                <path d=format!("{outline}Z") fill="var(--background)" />
                                <path d=format!("{outline}Z") fill=color.clone() fill-opacity="0.45" />
                                <path d=outline fill="none" stroke=color stroke-width=stroke_width stroke-linejoin="round" />
                            </g>
                        })
                    })
                    .collect_view()
                    .into_any()
            }}
        </g>
    }
}
