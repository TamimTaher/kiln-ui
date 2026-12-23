//! Examples of Globe: one function each, between its markers.

use crate::site::Gallery;
use crate::ui::button::{Button, Size, Variant};
use crate::ui::card::{Card, CardAction, CardContent, CardDescription, CardHeader, CardTitle};
use crate::ui::charts::{Row, Status};
use crate::ui::globe_chart::{GlobeChart, GlobeGraticule, GlobeLand, GlobeMarkers, GlobeSphere, GlobeTooltip};
use leptos::prelude::*;

pub const GALLERY: Gallery = Gallery {
    slug: "globe-chart",
    title: "Globe",
    summary: "The world on a sphere you turn by dragging: markers, markers sized by value, and a loading state.",
    examples: &[
        ("globe-default", "Globe", "Globe", "Cities on a globe that turns when you drag it."),
        ("globe-sized", "Globe with Sized Markers", "Globe", "Each marker's area scaled to its value."),
        ("globe-loading", "Globe Loading State", "Globe", "A skeleton disc while loading, then the globe and its markers."),
    ],
    source: include_str!("globe_chart.rs"),
    render,
};

fn render(slug: &str) -> AnyView {
    match slug {
        "globe-default" => globe_default().into_any(),
        "globe-sized" => globe_sized().into_any(),
        "globe-loading" => globe_loading().into_any(),
        _ => ().into_any(),
    }
}

/// The page's sample data: a row per city with its place, its weekly orders in thousands and its region's index.
#[allow(dead_code)]
fn cities() -> Vec<Row> {
    vec![
        Row::named("New York", &[("longitude", -74.0), ("latitude", 40.7), ("orders", 940.0), ("region", 0.0)]),
        Row::named("Los Angeles", &[("longitude", -118.2), ("latitude", 34.1), ("orders", 610.0), ("region", 0.0)]),
        Row::named("Chicago", &[("longitude", -87.6), ("latitude", 41.9), ("orders", 380.0), ("region", 0.0)]),
        Row::named("Toronto", &[("longitude", -79.4), ("latitude", 43.7), ("orders", 290.0), ("region", 0.0)]),
        Row::named("Mexico City", &[("longitude", -99.1), ("latitude", 19.4), ("orders", 520.0), ("region", 0.0)]),
        Row::named("Sao Paulo", &[("longitude", -46.6), ("latitude", -23.5), ("orders", 700.0), ("region", 0.0)]),
        Row::named("Buenos Aires", &[("longitude", -58.4), ("latitude", -34.6), ("orders", 310.0), ("region", 0.0)]),
        Row::named("London", &[("longitude", -0.1), ("latitude", 51.5), ("orders", 880.0), ("region", 1.0)]),
        Row::named("Paris", &[("longitude", 2.35), ("latitude", 48.85), ("orders", 640.0), ("region", 1.0)]),
        Row::named("Berlin", &[("longitude", 13.4), ("latitude", 52.5), ("orders", 420.0), ("region", 1.0)]),
        Row::named("Madrid", &[("longitude", -3.7), ("latitude", 40.4), ("orders", 350.0), ("region", 1.0)]),
        Row::named("Lagos", &[("longitude", 3.4), ("latitude", 6.5), ("orders", 260.0), ("region", 2.0)]),
        Row::named("Cairo", &[("longitude", 31.2), ("latitude", 30.0), ("orders", 330.0), ("region", 2.0)]),
        Row::named("Nairobi", &[("longitude", 36.8), ("latitude", -1.3), ("orders", 120.0), ("region", 2.0)]),
        Row::named("Johannesburg", &[("longitude", 28.0), ("latitude", -26.2), ("orders", 190.0), ("region", 2.0)]),
        Row::named("Dubai", &[("longitude", 55.3), ("latitude", 25.2), ("orders", 450.0), ("region", 2.0)]),
        Row::named("Mumbai", &[("longitude", 72.9), ("latitude", 19.1), ("orders", 560.0), ("region", 3.0)]),
        Row::named("Delhi", &[("longitude", 77.2), ("latitude", 28.6), ("orders", 480.0), ("region", 3.0)]),
        Row::named("Singapore", &[("longitude", 103.8), ("latitude", 1.35), ("orders", 530.0), ("region", 3.0)]),
        Row::named("Jakarta", &[("longitude", 106.8), ("latitude", -6.2), ("orders", 300.0), ("region", 3.0)]),
        Row::named("Shanghai", &[("longitude", 121.5), ("latitude", 31.2), ("orders", 760.0), ("region", 3.0)]),
        Row::named("Seoul", &[("longitude", 127.0), ("latitude", 37.6), ("orders", 590.0), ("region", 3.0)]),
        Row::named("Tokyo", &[("longitude", 139.7), ("latitude", 35.7), ("orders", 1000.0), ("region", 3.0)]),
        Row::named("Sydney", &[("longitude", 151.2), ("latitude", -33.9), ("orders", 340.0), ("region", 3.0)]),
    ]
}

// <globe-default>
fn globe_default() -> impl IntoView {
    view! {
        <Card class="w-full max-w-2xl">
            <CardHeader>
                <CardTitle>"Globe"</CardTitle>
                <CardDescription>"Twenty-four cities. Drag to turn it."</CardDescription>
            </CardHeader>
            <CardContent>
                <GlobeChart data=cities() class="mx-auto max-w-sm" aria_label="Cities on a globe" aria_description="Twenty-four cities across six continents.">
                    <GlobeSphere />
                    <GlobeGraticule />
                    <GlobeLand />
                    <GlobeMarkers />
                    <GlobeTooltip />
                </GlobeChart>
            </CardContent>
        </Card>
    }
}
// </globe-default>

// <globe-sized>
fn globe_sized() -> impl IntoView {
    view! {
        <Card class="w-full max-w-2xl">
            <CardHeader>
                <CardTitle>"Weekly orders by city"</CardTitle>
                <CardDescription>"Dot area by orders, in thousands"</CardDescription>
            </CardHeader>
            <CardContent>
                <GlobeChart data=cities() center={(100.0, 25.0)} class="mx-auto max-w-sm" aria_label="Weekly orders by city on a globe">
                    <GlobeSphere />
                    <GlobeLand />
                    <GlobeMarkers data_key="orders" radius=16.0 color="var(--chart-2)" />
                    <GlobeTooltip value_label="Orders" format_value=|value| format!("{value:.0}K") />
                </GlobeChart>
            </CardContent>
        </Card>
    }
}
// </globe-sized>

// <globe-loading>
fn globe_loading() -> impl IntoView {
    let status = RwSignal::new(Status::Loading);
    view! {
        <Card class="w-full max-w-2xl">
            <CardHeader>
                <CardTitle>"Cities"</CardTitle>
                <CardDescription>"Toggle the status"</CardDescription>
                <CardAction>
                    <Button variant=Variant::Outline size=Size::Sm on:click=move |_| status.update(|now| *now = if *now == Status::Loading { Status::Ready } else { Status::Loading })>
                        {move || if status.get() == Status::Loading { "Show data" } else { "Show loading" }}
                    </Button>
                </CardAction>
            </CardHeader>
            <CardContent>
                <GlobeChart data=cities() status=status loading_label="Loading" class="mx-auto max-w-sm" aria_label="Cities on a globe">
                    <GlobeSphere />
                    <GlobeLand />
                    <GlobeMarkers />
                </GlobeChart>
            </CardContent>
        </Card>
    }
}
// </globe-loading>
