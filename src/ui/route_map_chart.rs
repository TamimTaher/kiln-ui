//! A route map: connections between places, drawn as great-circle arcs
//! over a map. Busier routes are drawn wider, and routes can be colored by
//! a group, such as the airline.

// The docs site doesn't use every prop.
#![allow(dead_code)]

pub use super::chart_geo::MapChart as RouteMapChart;
pub use super::chart_geo::MapGraticule as RouteMapGraticule;
pub use super::chart_geo::MapLand as RouteMapLand;
pub use super::chart_geo::MapLegend as RouteMapLegend;
pub use super::chart_geo::MapTooltip as RouteMapTooltip;
use super::chart_frame::{palette, use_frame, Tip};
use super::chart_geo::use_map;
use super::charts::{format_number, TooltipRow};
use leptos::prelude::*;

/// One connection between two places, named by the places' row names.
#[derive(Clone, PartialEq, Debug)]
pub struct Route {
    pub from: &'static str,
    pub to: &'static str,
    /// How busy it is. Zero draws it at the thinnest.
    pub value: f64,
    /// What it belongs to, such as an airline, for coloring. Empty for none.
    pub group: &'static str,
}

impl Route {
    pub fn new(from: &'static str, to: &'static str, value: f64) -> Self {
        Self { from, to, value, group: "" }
    }
    pub fn group(mut self, group: &'static str) -> Self {
        self.group = group;
        self
    }
}

/// A route's width: one of four steps between the range's ends, on a
/// square-root scale, so routes of similar weight look the same.
pub fn route_width(value: f64, largest: f64, (thin, thick): (f64, f64)) -> f64 {
    if value <= 0.0 || largest <= 0.0 {
        return thin;
    }
    let step = ((value / largest).sqrt() * 4.0).ceil().clamp(1.0, 4.0);
    thin + (thick - thin) * (step - 1.0) / 3.0
}

/// Each route as a great circle, wider the higher its value. A route to a
/// place that isn't in the data is skipped.
#[component]
pub fn RouteMapRoutes(
    routes: Vec<Route>,
    /// One color for every route, when they aren't colored by group.
    #[prop(default = "var(--chart-1)")]
    color: &'static str,
    /// Gives each group its own theme color, in order of appearance.
    #[prop(optional)]
    color_by_group: bool,
    /// The thinnest and the thickest a route is drawn, in pixels.
    #[prop(default = (1.0, 4.0))]
    width_range: (f64, f64),
    #[prop(default = 0.75)] opacity: f64,
    /// The other routes' opacity while one is hovered.
    #[prop(default = 0.2)]
    inactive_opacity: f64,
    #[prop(default = true)] fade_on_hover: bool,
) -> impl IntoView {
    let (frame, map) = (use_frame(), use_map());
    let routes = StoredValue::new(routes);
    let hovered = RwSignal::new(None::<usize>);
    view! {
        <g data-slot="route-map-routes" class="chart-fade" fill="none">
            {move || {
                if frame.loading() {
                    return ().into_any();
                }
                let (geo, places, all) = (map.geo(frame), map.places(), routes.get_value());
                let mut groups: Vec<&'static str> = Vec::new();
                all.iter().filter(|route| !route.group.is_empty()).for_each(|route| {
                    if !groups.contains(&route.group) {
                        groups.push(route.group);
                    }
                });
                let legend: Vec<(String, String)> = if color_by_group { groups.iter().enumerate().map(|(i, group)| (group.to_string(), palette(i))).collect() } else { Vec::new() };
                if map.legend.with_untracked(|now| *now != legend) {
                    map.legend.set(legend);
                }
                let largest = all.iter().map(|route| route.value).fold(0.0, f64::max);
                let (label, format) = map.tip.get();
                let at = |id: &str| places.iter().find(|place| place.1 == id).map(|place| (place.2, place.3));
                all.iter()
                    .enumerate()
                    .filter_map(|(i, route)| {
                        let path = geo.great_circle(at(route.from)?, at(route.to)?);
                        let paint = if color_by_group { groups.iter().position(|group| *group == route.group).map_or_else(|| color.to_string(), palette) } else { color.to_string() };
                        let width = route_width(route.value, largest, width_range);
                        let mut lines = Vec::new();
                        if route.value > 0.0 {
                            lines.push(TooltipRow { color: paint.clone(), label: label.to_string(), value: format.map_or_else(|| format_number(route.value), |f| f(route.value)) });
                        }
                        if !route.group.is_empty() {
                            lines.push(TooltipRow { color: "transparent".to_string(), label: "Group".to_string(), value: route.group.to_string() });
                        }
                        let title = format!("{} to {}", route.from, route.to);
                        Some(view! {
                            <path d=path.clone() stroke=paint stroke-width=move || width / map.zoom() stroke-linecap="round" opacity={move || if fade_on_hover && hovered.get().is_some_and(|other| other != i) { inactive_opacity } else { opacity }} class="pointer-events-none" />
                            // A wide, unseen line makes the thin one easy to point at.
                            <path
                                d=path
                                stroke="transparent"
                                stroke-width="12"
                                style="pointer-events:stroke"
                                on:pointermove=move |ev| {
                                    let (x, y) = frame.place(&ev);
                                    frame.tip.set(Some(Tip { x, y, title: title.clone(), rows: lines.clone() }));
                                    if hovered.get_untracked() != Some(i) {
                                        hovered.set(Some(i));
                                    }
                                }
                                on:pointerleave=move |_| hovered.set(None)
                            />
                        })
                    })
                    .collect_view()
                    .into_any()
            }}
        </g>
    }
}

/// A dot on each place, over the routes.
#[component]
pub fn RouteMapPlaces(
    #[prop(default = 3.5)] radius: f64,
    #[prop(default = "var(--foreground)")] color: &'static str,
    /// Writes each place's name beside its dot.
    #[prop(optional)]
    show_labels: bool,
) -> impl IntoView {
    let (frame, map) = (use_frame(), use_map());
    view! {
        <g data-slot="route-map-places" class="chart-fade">
            {move || {
                if frame.loading() {
                    return ().into_any();
                }
                let geo = map.geo(frame);
                map.places()
                    .into_iter()
                    .filter_map(|(i, name, longitude, latitude)| {
                        let (x, y) = geo.point(longitude, latitude)?;
                        let title = name.clone();
                        Some(view! {
                            <circle cx=x cy=y r=move || radius / map.zoom() fill=color stroke="var(--background)" stroke-width=move || 1.2 / map.zoom() on:pointermove=move |ev| frame.show(&ev, i, title.clone(), Vec::new()) />
                            {show_labels.then(|| view! { <text x=x + radius + 4.0 y=y + 3.5 class="pointer-events-none fill-foreground text-[10px] font-medium">{name}</text> })}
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
    fn widths_come_in_four_steps() {
        let range = (1.0, 4.0);
        assert_eq!(route_width(100.0, 100.0, range), 4.0);
        // A quarter of the largest is half its square root: the second step.
        assert_eq!(route_width(25.0, 100.0, range), 2.0);
        assert_eq!(route_width(1.0, 100.0, range), 1.0);
        assert_eq!(route_width(0.0, 100.0, range), 1.0);
    }
}
