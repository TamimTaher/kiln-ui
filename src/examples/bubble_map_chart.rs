//! Examples of Bubble Map: one function each, between its markers.

use crate::site::Gallery;
use crate::ui::bubble_map_chart::{BubbleMapBubbles, BubbleMapChart, BubbleMapGraticule, BubbleMapLand, BubbleMapLegend, BubbleMapTooltip};
use crate::ui::button::{Button, Size, Variant};
use crate::ui::card::{Card, CardAction, CardContent, CardDescription, CardHeader, CardTitle};
use crate::ui::chart_geo::{Fit, Projection};
use crate::ui::charts::{Row, Status};
use leptos::prelude::*;

pub const GALLERY: Gallery = Gallery {
    slug: "bubble-map-chart",
    title: "Bubble Map",
    summary: "Values at places, each circle's area scaled to its value: the world, categories with a legend, a region on its own, and a loading state.",
    examples: &[
        ("bubble-map-default", "Bubble Map", "Bubble map", "Cities on a world map, each bubble's area scaled to its value."),
        ("bubble-map-categories", "Bubble Map with Categories", "Bubble map", "Bubbles sized by value and colored by region, with a legend."),
        ("bubble-map-region", "Bubble Map of a Region", "Bubble map", "European cities on a Mercator map fitted to them, the rest of the world cut at the edge."),
        ("bubble-map-loading", "Bubble Map Loading State", "Bubble map", "A skeleton of the land while loading, then the bubbles."),
    ],
    source: include_str!("bubble_map_chart.rs"),
    render,
};

fn render(slug: &str) -> AnyView {
    match slug {
        "bubble-map-default" => bubble_map_default().into_any(),
        "bubble-map-categories" => bubble_map_categories().into_any(),
        "bubble-map-region" => bubble_map_region().into_any(),
        "bubble-map-loading" => bubble_map_loading().into_any(),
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

// <bubble-map-default>
fn bubble_map_default() -> impl IntoView {
    view! {
        <Card class="w-full max-w-2xl">
            <CardHeader>
                <CardTitle>"Bubble Map"</CardTitle>
                <CardDescription>"Weekly orders by city, in thousands"</CardDescription>
            </CardHeader>
            <CardContent>
                <BubbleMapChart data=cities() aria_label="Weekly orders by city" aria_description="Tokyo, New York and London lead; the smallest markets are in Africa.">
                    <BubbleMapGraticule />
                    <BubbleMapLand />
                    <BubbleMapBubbles data_key="orders" />
                    <BubbleMapTooltip value_label="Orders" format_value=|value| format!("{value:.0}K") />
                </BubbleMapChart>
            </CardContent>
        </Card>
    }
}
// </bubble-map-default>

// <bubble-map-categories>
fn bubble_map_categories() -> impl IntoView {
    view! {
        <Card class="w-full max-w-2xl">
            <CardHeader>
                <CardTitle>"Weekly orders"</CardTitle>
                <CardDescription>"Colored by sales region"</CardDescription>
            </CardHeader>
            <CardContent>
                <BubbleMapChart data=cities() aria_label="Weekly orders by city, colored by sales region">
                    <BubbleMapLand />
                    <BubbleMapBubbles data_key="orders" color_key="region" groups=vec!["Americas", "Europe", "Africa and Middle East", "Asia Pacific"] />
                    <BubbleMapTooltip value_label="Orders" format_value=|value| format!("{value:.0}K") />
                    <BubbleMapLegend />
                </BubbleMapChart>
            </CardContent>
        </Card>
    }
}
// </bubble-map-categories>

// <bubble-map-region>
fn bubble_map_region() -> impl IntoView {
    let rows = vec![
        Row::named("London", &[("longitude", -0.1), ("latitude", 51.5), ("orders", 880.0)]),
        Row::named("Paris", &[("longitude", 2.35), ("latitude", 48.85), ("orders", 640.0)]),
        Row::named("Berlin", &[("longitude", 13.4), ("latitude", 52.5), ("orders", 420.0)]),
        Row::named("Madrid", &[("longitude", -3.7), ("latitude", 40.4), ("orders", 350.0)]),
        Row::named("Rome", &[("longitude", 12.5), ("latitude", 41.9), ("orders", 300.0)]),
        Row::named("Warsaw", &[("longitude", 21.0), ("latitude", 52.2), ("orders", 210.0)]),
        Row::named("Stockholm", &[("longitude", 18.1), ("latitude", 59.3), ("orders", 180.0)]),
        Row::named("Lisbon", &[("longitude", -9.1), ("latitude", 38.7), ("orders", 150.0)]),
        Row::named("Vienna", &[("longitude", 16.4), ("latitude", 48.2), ("orders", 170.0)]),
        Row::named("Athens", &[("longitude", 23.7), ("latitude", 38.0), ("orders", 110.0)]),
        Row::named("Dublin", &[("longitude", -6.3), ("latitude", 53.3), ("orders", 160.0)]),
        Row::named("Amsterdam", &[("longitude", 4.9), ("latitude", 52.4), ("orders", 390.0)]),
    ];
    view! {
        <Card class="w-full max-w-2xl">
            <CardHeader>
                <CardTitle>"Weekly orders in Europe"</CardTitle>
                <CardDescription>"Fitted to the data, on a Mercator map"</CardDescription>
            </CardHeader>
            <CardContent>
                <BubbleMapChart data=rows fit=Fit::Data projection=Projection::Mercator aria_label="Weekly orders by European city">
                    <BubbleMapLand />
                    <BubbleMapBubbles data_key="orders" color="var(--chart-2)" />
                    <BubbleMapTooltip value_label="Orders" format_value=|value| format!("{value:.0}K") />
                </BubbleMapChart>
            </CardContent>
        </Card>
    }
}
// </bubble-map-region>

// <bubble-map-loading>
fn bubble_map_loading() -> impl IntoView {
    let status = RwSignal::new(Status::Loading);
    view! {
        <Card class="w-full max-w-2xl">
            <CardHeader>
                <CardTitle>"Weekly orders"</CardTitle>
                <CardDescription>"Toggle the status"</CardDescription>
                <CardAction>
                    <Button variant=Variant::Outline size=Size::Sm on:click=move |_| status.update(|now| *now = if *now == Status::Loading { Status::Ready } else { Status::Loading })>
                        {move || if status.get() == Status::Loading { "Show data" } else { "Show loading" }}
                    </Button>
                </CardAction>
            </CardHeader>
            <CardContent>
                <BubbleMapChart data=cities() status=status loading_label="Loading" aria_label="Weekly orders by city">
                    <BubbleMapLand />
                    <BubbleMapBubbles data_key="orders" />
                </BubbleMapChart>
            </CardContent>
        </Card>
    }
}
// </bubble-map-loading>
