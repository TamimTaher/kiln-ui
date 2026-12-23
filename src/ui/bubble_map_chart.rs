//! A bubble map: values at places on a map, each circle's area scaled to
//! its value. Show the world or fit the map to your points, with
//! categories and a legend.

// The docs site doesn't use every prop.
#![allow(dead_code)]

pub use super::chart_geo::MapChart as BubbleMapChart;
pub use super::chart_geo::MapGraticule as BubbleMapGraticule;
pub use super::chart_geo::MapLand as BubbleMapLand;
pub use super::chart_geo::MapLegend as BubbleMapLegend;
pub use super::chart_geo::MapTooltip as BubbleMapTooltip;
use super::chart_frame::{palette, use_frame};
use super::chart_geo::use_map;
use super::charts::{format_number, TooltipRow};
use leptos::prelude::*;

/// A circle per row, its area set by the row's value.
#[component]
pub fn BubbleMapBubbles(
    data_key: &'static str,
    /// The largest value's radius, in pixels.
    #[prop(default = 22.0)]
    max_radius: f64,
    /// The smallest radius a bubble may have.
    #[prop(default = 2.0)]
    min_radius: f64,
    /// A field holding each row's category, as an index into `groups`.
    #[prop(optional)]
    color_key: &'static str,
    /// The categories' names, in the order their indices count.
    #[prop(optional)]
    groups: Vec<&'static str>,
    /// One fill for every bubble, when there are no categories.
    #[prop(default = "var(--chart-1)")]
    color: &'static str,
    #[prop(default = 0.65)] fill_opacity: f64,
    #[prop(default = "var(--background)")] stroke: &'static str,
    #[prop(default = true)] fade_on_hover: bool,
    #[prop(default = 0.25)] inactive_opacity: f64,
) -> impl IntoView {
    let (frame, map) = (use_frame(), use_map());
    let groups = StoredValue::new(groups);
    view! {
        <g data-slot="bubble-map-bubbles" class="chart-fade">
            {move || {
                if frame.loading() {
                    return ().into_any();
                }
                let geo = map.geo(frame);
                let names = groups.get_value();
                let legend: Vec<(String, String)> = if color_key.is_empty() { Vec::new() } else { names.iter().enumerate().map(|(i, name)| (name.to_string(), palette(i))).collect() };
                if map.legend.with_untracked(|now| *now != legend) {
                    map.legend.set(legend);
                }
                let (label, format) = map.tip.get();
                let rows = map.data.get();
                let largest = rows.iter().filter_map(|row| row.get(data_key)).fold(0.0, f64::max).max(1e-9);
                let mut bubbles: Vec<(usize, String, f64, f64, f64, Option<usize>)> = map
                    .places()
                    .into_iter()
                    .filter_map(|(i, name, longitude, latitude)| {
                        let value = rows[i].get(data_key)?;
                        let (x, y) = geo.point(longitude, latitude)?;
                        Some((i, name, x, y, value, rows[i].get(color_key).map(|group| group as usize)))
                    })
                    .collect();
                // The big ones first, so a small bubble is never hidden under a big one.
                bubbles.sort_by(|a, b| b.4.total_cmp(&a.4));
                bubbles
                    .into_iter()
                    .map(|(i, name, x, y, value, group)| {
                        // The area follows the value, so the radius follows its square root.
                        let radius = ((value / largest).max(0.0).sqrt() * max_radius).max(min_radius);
                        let paint = group.map_or_else(|| color.to_string(), palette);
                        let mut lines = vec![TooltipRow { color: paint.clone(), label: label.to_string(), value: format.map_or_else(|| format_number(value), |f| f(value)) }];
                        if let Some(group) = group.and_then(|group| names.get(group)) {
                            lines.push(TooltipRow { color: "transparent".to_string(), label: "Category".to_string(), value: group.to_string() });
                        }
                        view! {
                            <circle
                                cx=x
                                cy=y
                                r=move || radius / map.zoom()
                                fill=paint
                                fill-opacity=fill_opacity
                                stroke=stroke
                                stroke-width=move || 1.0 / map.zoom()
                                opacity=move || if fade_on_hover { frame.dim(i, inactive_opacity) } else { 1.0 }
                                on:pointermove=move |ev| frame.show(&ev, i, name.clone(), lines.clone())
                            />
                        }
                    })
                    .collect_view()
                    .into_any()
            }}
        </g>
    }
}
