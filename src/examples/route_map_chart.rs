//! Examples of Route Map: one function each, between its markers.

use crate::site::Gallery;
use crate::ui::button::{Button, Size, Variant};
use crate::ui::card::{Card, CardAction, CardContent, CardDescription, CardHeader, CardTitle};
use crate::ui::chart_geo::Projection;
use crate::ui::charts::{Row, Status};
use crate::ui::route_map_chart::{Route, RouteMapChart, RouteMapGraticule, RouteMapLand, RouteMapLegend, RouteMapPlaces, RouteMapRoutes, RouteMapTooltip};
use leptos::prelude::*;

pub const GALLERY: Gallery = Gallery {
    slug: "route-map-chart",
    title: "Route Map",
    summary: "Connections between places as great-circle arcs, wider where they are busier: the world, colors per group, and a loading state.",
    examples: &[
        ("route-map-default", "Route Map", "Route map", "Routes between hub airports as great circles, wider where more flights run."),
        ("route-map-region", "Route Map of a Region", "Route map", "One color per carrier with a legend, on a map centered on the Pacific."),
        ("route-map-loading", "Route Map Loading State", "Route map", "A skeleton of the land while loading, then the routes."),
    ],
    source: include_str!("route_map_chart.rs"),
    render,
};

fn render(slug: &str) -> AnyView {
    match slug {
        "route-map-default" => route_map_default().into_any(),
        "route-map-region" => route_map_region().into_any(),
        "route-map-loading" => route_map_loading().into_any(),
        _ => ().into_any(),
    }
}

/// The page's sample data: a row per airport, with where it is.
#[allow(dead_code)]
fn airports() -> Vec<Row> {
    vec![
        Row::named("London", &[("longitude", -0.45), ("latitude", 51.47)]),
        Row::named("New York", &[("longitude", -73.78), ("latitude", 40.64)]),
        Row::named("Dubai", &[("longitude", 55.36), ("latitude", 25.25)]),
        Row::named("Singapore", &[("longitude", 103.99), ("latitude", 1.36)]),
        Row::named("Tokyo", &[("longitude", 139.78), ("latitude", 35.55)]),
        Row::named("Los Angeles", &[("longitude", -118.41), ("latitude", 33.94)]),
        Row::named("Sao Paulo", &[("longitude", -46.47), ("latitude", -23.43)]),
        Row::named("Johannesburg", &[("longitude", 28.24), ("latitude", -26.14)]),
        Row::named("Sydney", &[("longitude", 151.18), ("latitude", -33.95)]),
        Row::named("Paris", &[("longitude", 2.55), ("latitude", 49.01)]),
        Row::named("Delhi", &[("longitude", 77.1), ("latitude", 28.57)]),
        Row::named("Mexico City", &[("longitude", -99.07), ("latitude", 19.44)]),
    ]
}

/// The sample routes: weekly flights between two airports, and the carrier flying them.
#[allow(dead_code)]
fn routes() -> Vec<Route> {
    vec![
        Route::new("London", "New York", 180.0).group("Northline"),
        Route::new("Paris", "New York", 96.0).group("Northline"),
        Route::new("London", "Dubai", 120.0).group("Meridian"),
        Route::new("Dubai", "Delhi", 84.0).group("Meridian"),
        Route::new("Dubai", "Singapore", 70.0).group("Meridian"),
        Route::new("London", "Johannesburg", 28.0).group("Meridian"),
        Route::new("Singapore", "Sydney", 56.0).group("Pacific Air"),
        Route::new("Singapore", "Tokyo", 64.0).group("Pacific Air"),
        Route::new("Tokyo", "Los Angeles", 49.0).group("Pacific Air"),
        Route::new("Los Angeles", "Mexico City", 77.0).group("Northline"),
        Route::new("New York", "Sao Paulo", 35.0).group("Northline"),
        Route::new("Paris", "Sao Paulo", 21.0).group("Meridian"),
    ]
}

// <route-map-default>
fn route_map_default() -> impl IntoView {
    view! {
        <Card class="w-full max-w-2xl">
            <CardHeader>
                <CardTitle>"Route Map"</CardTitle>
                <CardDescription>"Weekly flights between twelve hubs"</CardDescription>
            </CardHeader>
            <CardContent>
                <RouteMapChart data=airports() aria_label="Weekly flights between twelve hub airports" aria_description="London to New York is the busiest route; the routes to Sao Paulo and Johannesburg are the thinnest.">
                    <RouteMapGraticule />
                    <RouteMapLand />
                    <RouteMapRoutes routes=routes() />
                    <RouteMapPlaces />
                    <RouteMapTooltip value_label="Weekly flights" />
                </RouteMapChart>
            </CardContent>
        </Card>
    }
}
// </route-map-default>

// <route-map-region>
fn route_map_region() -> impl IntoView {
    view! {
        <Card class="w-full max-w-2xl">
            <CardHeader>
                <CardTitle>"Weekly flights by carrier"</CardTitle>
                <CardDescription>"Natural Earth, centered on the Pacific"</CardDescription>
            </CardHeader>
            <CardContent>
                <RouteMapChart data=airports() projection=Projection::NaturalEarth rotate={(150.0, 0.0)} aria_label="Weekly flights between hubs, colored by carrier">
                    <RouteMapGraticule />
                    <RouteMapLand />
                    <RouteMapRoutes routes=routes() color_by_group=true />
                    <RouteMapPlaces />
                    <RouteMapTooltip value_label="Weekly flights" />
                    <RouteMapLegend title="Carrier" />
                </RouteMapChart>
            </CardContent>
        </Card>
    }
}
// </route-map-region>

// <route-map-loading>
fn route_map_loading() -> impl IntoView {
    let status = RwSignal::new(Status::Loading);
    view! {
        <Card class="w-full max-w-2xl">
            <CardHeader>
                <CardTitle>"Weekly flights"</CardTitle>
                <CardDescription>"Toggle the status"</CardDescription>
                <CardAction>
                    <Button variant=Variant::Outline size=Size::Sm on:click=move |_| status.update(|now| *now = if *now == Status::Loading { Status::Ready } else { Status::Loading })>
                        {move || if status.get() == Status::Loading { "Show data" } else { "Show loading" }}
                    </Button>
                </CardAction>
            </CardHeader>
            <CardContent>
                <RouteMapChart data=airports() status=status loading_label="Loading" aria_label="Weekly flights between hubs">
                    <RouteMapLand />
                    <RouteMapRoutes routes=routes() />
                    <RouteMapPlaces />
                </RouteMapChart>
            </CardContent>
        </Card>
    }
}
// </route-map-loading>
