//! Examples of Choropleth Chart: one function each, between its markers.

use crate::site::Gallery;
use crate::ui::card::{Card, CardContent, CardDescription, CardHeader, CardTitle};
use crate::ui::chart_layers::ChartPattern;
use crate::ui::charts::Row;
use crate::ui::choropleth_chart::{ChoroplethBackground, ChoroplethChart, ChoroplethDotGrid, ChoroplethFeatures, ChoroplethGraticule, ChoroplethMarker, ChoroplethTooltip, Lattice, MarkerShape};
use leptos::prelude::*;

pub const GALLERY: Gallery = Gallery {
    slug: "choropleth-chart",
    title: "Choropleth Chart",
    summary: "A world map of countries: one fill or shaded by value, with a graticule, zoom and pan, markers, striped countries, a tilted camera and a dot grid.",
    examples: &[
        ("choropleth-default", "World Choropleth", "Choropleth map", "Every country in one fill and its name under the pointer, with wheel zoom and drag to pan."),
        ("choropleth-values", "Map Shaded by Value", "Choropleth map", "Countries in four steps of one color, and those without a value in a muted fill."),
        ("choropleth-graticule", "Map with a Graticule", "Choropleth map", "Lines of latitude and longitude every 10 degrees under the countries."),
        ("choropleth-patterns", "Map with Striped Countries", "Choropleth map", "Some countries hatched over their fill, here the ones whose figure is an estimate."),
        ("choropleth-click-to-zoom", "Click-to-Zoom Map", "Choropleth map", "Clicking a country flies the camera to it; a second click flies back."),
        ("choropleth-dot-grid", "Dot-Grid Map", "Choropleth map", "The land as a honeycomb of dots, each shaded by its country's value."),
        ("choropleth-pointer-camera", "Map with a Pointer Camera", "Choropleth map", "The map leaned back and turned, as a surface rather than a flat sheet."),
        ("choropleth-markers", "Map with Markers", "Choropleth map", "Sites pinned as different marker shapes with labels, and a pulse on one of them."),
        ("choropleth-background", "Map over a Pattern", "Choropleth map", "The countries over a tinted sea inside the world's outline, zoomable."),
    ],
    source: include_str!("choropleth_chart.rs"),
    render,
};

fn render(slug: &str) -> AnyView {
    match slug {
        "choropleth-default" => choropleth_default().into_any(),
        "choropleth-values" => choropleth_values().into_any(),
        "choropleth-graticule" => choropleth_graticule().into_any(),
        "choropleth-patterns" => choropleth_patterns().into_any(),
        "choropleth-click-to-zoom" => choropleth_click_to_zoom().into_any(),
        "choropleth-dot-grid" => choropleth_dot_grid().into_any(),
        "choropleth-pointer-camera" => choropleth_pointer_camera().into_any(),
        "choropleth-markers" => choropleth_markers().into_any(),
        "choropleth-background" => choropleth_background().into_any(),
        _ => ().into_any(),
    }
}

/// The page's sample data: the share of people online per country, in percent. A 1 under `estimate` marks a guess.
#[allow(dead_code)]
fn online() -> Vec<Row> {
    vec![
        Row::named("United States of America", &[("value", 92.0), ("estimate", 0.0)]),
        Row::named("Canada", &[("value", 94.0), ("estimate", 0.0)]),
        Row::named("Mexico", &[("value", 76.0), ("estimate", 0.0)]),
        Row::named("Brazil", &[("value", 81.0), ("estimate", 0.0)]),
        Row::named("Argentina", &[("value", 88.0), ("estimate", 0.0)]),
        Row::named("Chile", &[("value", 90.0), ("estimate", 0.0)]),
        Row::named("Colombia", &[("value", 73.0), ("estimate", 0.0)]),
        Row::named("Peru", &[("value", 71.0), ("estimate", 0.0)]),
        Row::named("Venezuela", &[("value", 62.0), ("estimate", 1.0)]),
        Row::named("Bolivia", &[("value", 60.0), ("estimate", 0.0)]),
        Row::named("United Kingdom", &[("value", 96.0), ("estimate", 0.0)]),
        Row::named("France", &[("value", 87.0), ("estimate", 0.0)]),
        Row::named("Germany", &[("value", 92.0), ("estimate", 0.0)]),
        Row::named("Spain", &[("value", 94.0), ("estimate", 0.0)]),
        Row::named("Italy", &[("value", 85.0), ("estimate", 0.0)]),
        Row::named("Poland", &[("value", 87.0), ("estimate", 0.0)]),
        Row::named("Sweden", &[("value", 95.0), ("estimate", 0.0)]),
        Row::named("Norway", &[("value", 98.0), ("estimate", 0.0)]),
        Row::named("Finland", &[("value", 93.0), ("estimate", 0.0)]),
        Row::named("Ukraine", &[("value", 79.0), ("estimate", 0.0)]),
        Row::named("Romania", &[("value", 86.0), ("estimate", 0.0)]),
        Row::named("Turkey", &[("value", 83.0), ("estimate", 0.0)]),
        Row::named("Russia", &[("value", 90.0), ("estimate", 0.0)]),
        Row::named("Kazakhstan", &[("value", 91.0), ("estimate", 0.0)]),
        Row::named("China", &[("value", 76.0), ("estimate", 0.0)]),
        Row::named("Mongolia", &[("value", 82.0), ("estimate", 0.0)]),
        Row::named("Japan", &[("value", 84.0), ("estimate", 0.0)]),
        Row::named("South Korea", &[("value", 97.0), ("estimate", 0.0)]),
        Row::named("India", &[("value", 49.0), ("estimate", 0.0)]),
        Row::named("Pakistan", &[("value", 33.0), ("estimate", 0.0)]),
        Row::named("Bangladesh", &[("value", 39.0), ("estimate", 0.0)]),
        Row::named("Indonesia", &[("value", 67.0), ("estimate", 0.0)]),
        Row::named("Thailand", &[("value", 88.0), ("estimate", 0.0)]),
        Row::named("Vietnam", &[("value", 78.0), ("estimate", 0.0)]),
        Row::named("Malaysia", &[("value", 97.0), ("estimate", 0.0)]),
        Row::named("Philippines", &[("value", 73.0), ("estimate", 0.0)]),
        Row::named("Saudi Arabia", &[("value", 99.0), ("estimate", 0.0)]),
        Row::named("Iran", &[("value", 81.0), ("estimate", 0.0)]),
        Row::named("Iraq", &[("value", 78.0), ("estimate", 0.0)]),
        Row::named("Egypt", &[("value", 72.0), ("estimate", 0.0)]),
        Row::named("Algeria", &[("value", 71.0), ("estimate", 0.0)]),
        Row::named("Morocco", &[("value", 89.0), ("estimate", 0.0)]),
        Row::named("Libya", &[("value", 46.0), ("estimate", 1.0)]),
        Row::named("Nigeria", &[("value", 39.0), ("estimate", 0.0)]),
        Row::named("Ethiopia", &[("value", 19.0), ("estimate", 0.0)]),
        Row::named("Kenya", &[("value", 41.0), ("estimate", 0.0)]),
        Row::named("Tanzania", &[("value", 30.0), ("estimate", 0.0)]),
        Row::named("Dem. Rep. Congo", &[("value", 27.0), ("estimate", 1.0)]),
        Row::named("Angola", &[("value", 39.0), ("estimate", 0.0)]),
        Row::named("South Africa", &[("value", 75.0), ("estimate", 0.0)]),
        Row::named("Madagascar", &[("value", 20.0), ("estimate", 0.0)]),
        Row::named("Mali", &[("value", 33.0), ("estimate", 0.0)]),
        Row::named("Niger", &[("value", 17.0), ("estimate", 0.0)]),
        Row::named("Chad", &[("value", 12.0), ("estimate", 1.0)]),
        Row::named("Sudan", &[("value", 28.0), ("estimate", 1.0)]),
        Row::named("Australia", &[("value", 95.0), ("estimate", 0.0)]),
        Row::named("New Zealand", &[("value", 96.0), ("estimate", 0.0)]),
        Row::named("Papua New Guinea", &[("value", 24.0), ("estimate", 1.0)]),
    ]
}

// <choropleth-default>
fn choropleth_default() -> impl IntoView {
    view! {
        <Card class="w-full max-w-2xl">
            <CardHeader>
                <CardTitle>"The world"</CardTitle>
                <CardDescription>"Scroll to zoom, drag to pan"</CardDescription>
            </CardHeader>
            <CardContent>
                <ChoroplethChart zoom_enabled=true aria_label="The world">
                    <ChoroplethFeatures fill="color-mix(in oklab, var(--chart-1) 45%, var(--background))" />
                    <ChoroplethTooltip />
                </ChoroplethChart>
            </CardContent>
        </Card>
    }
}
// </choropleth-default>

// <choropleth-values>
fn choropleth_values() -> impl IntoView {
    view! {
        <Card class="w-full max-w-2xl">
            <CardHeader>
                <CardTitle>"People online"</CardTitle>
                <CardDescription>"Four steps over a fixed 0 to 100"</CardDescription>
            </CardHeader>
            <CardContent>
                <ChoroplethChart data=online() aria_label="Share of people online by country, in four steps">
                    <ChoroplethFeatures
                        domain={(0.0, 100.0)}
                        colors=vec![
                            "color-mix(in oklab, var(--chart-2) 25%, var(--background))",
                            "color-mix(in oklab, var(--chart-2) 50%, var(--background))",
                            "color-mix(in oklab, var(--chart-2) 75%, var(--background))",
                            "var(--chart-2)",
                        ]
                    />
                    <ChoroplethTooltip value_label="Online" format_value=|value| format!("{value:.0}%") />
                </ChoroplethChart>
            </CardContent>
        </Card>
    }
}
// </choropleth-values>

// <choropleth-graticule>
fn choropleth_graticule() -> impl IntoView {
    // online() is this gallery's sample data: a row per country, named as the map names it.
    view! {
        <Card class="w-full max-w-2xl">
            <CardHeader>
                <CardTitle>"People online"</CardTitle>
                <CardDescription>"Over a 10 degree graticule"</CardDescription>
            </CardHeader>
            <CardContent>
                <ChoroplethChart data=online() aria_label="People online">
                    <ChoroplethGraticule step=10.0 />
                    <ChoroplethFeatures />
                    <ChoroplethTooltip value_label="Online" format_value=|value| format!("{value:.0}%") />
                </ChoroplethChart>
            </CardContent>
        </Card>
    }
}
// </choropleth-graticule>

// <choropleth-patterns>
fn choropleth_patterns() -> impl IntoView {
    view! {
        <Card class="w-full max-w-2xl">
            <CardHeader>
                <CardTitle>"People online"</CardTitle>
                <CardDescription>"Hatched where the figure is an estimate"</CardDescription>
            </CardHeader>
            <CardContent>
                <ChoroplethChart data=online() aria_label="Share of people online by country, estimates hatched">
                    <ChartPattern id="choropleth-estimate".to_string() color="var(--foreground)" size=5.0 stroke_width=1.0 />
                    <ChoroplethFeatures pattern_key="estimate" pattern="url(#choropleth-estimate)" />
                    <ChoroplethTooltip value_label="Online" format_value=|value| format!("{value:.0}%") />
                </ChoroplethChart>
            </CardContent>
        </Card>
    }
}
// </choropleth-patterns>

// <choropleth-click-to-zoom>
fn choropleth_click_to_zoom() -> impl IntoView {
    view! {
        <Card class="w-full max-w-2xl">
            <CardHeader>
                <CardTitle>"People online"</CardTitle>
                <CardDescription>"Scroll to zoom, drag to pan, click a country"</CardDescription>
            </CardHeader>
            <CardContent>
                <ChoroplethChart data=online() zoom_enabled=true zoom_max=8.0 aria_label="Share of people online by country, zoomable">
                    <ChoroplethGraticule />
                    <ChoroplethFeatures click_to_zoom=true />
                    <ChoroplethTooltip value_label="Online" format_value=|value| format!("{value:.0}%") />
                </ChoroplethChart>
            </CardContent>
        </Card>
    }
}
// </choropleth-click-to-zoom>

// <choropleth-dot-grid>
fn choropleth_dot_grid() -> impl IntoView {
    view! {
        <Card class="w-full max-w-2xl">
            <CardHeader>
                <CardTitle>"People online"</CardTitle>
                <CardDescription>"A honeycomb of dots"</CardDescription>
            </CardHeader>
            <CardContent>
                <ChoroplethChart data=online() aria_label="Share of people online by country, as a grid of dots">
                    <ChoroplethDotGrid gap=2.5 lattice=Lattice::Hex />
                    <ChoroplethTooltip value_label="Online" format_value=|value| format!("{value:.0}%") />
                </ChoroplethChart>
            </CardContent>
        </Card>
    }
}
// </choropleth-dot-grid>

// <choropleth-pointer-camera>
fn choropleth_pointer_camera() -> impl IntoView {
    view! {
        <Card class="w-full max-w-2xl">
            <CardHeader>
                <CardTitle>"People online"</CardTitle>
                <CardDescription>"Leaned back 42 degrees"</CardDescription>
            </CardHeader>
            <CardContent>
                <ChoroplethChart data=online() tilt=42.0 yaw=-8.0 aria_label="Share of people online by country, on a tilted map">
                    <ChoroplethGraticule />
                    <ChoroplethFeatures />
                    <ChoroplethTooltip value_label="Online" format_value=|value| format!("{value:.0}%") />
                </ChoroplethChart>
            </CardContent>
        </Card>
    }
}
// </choropleth-pointer-camera>

// <choropleth-markers>
fn choropleth_markers() -> impl IntoView {
    view! {
        <Card class="w-full max-w-2xl">
            <CardHeader>
                <CardTitle>"Data centers"</CardTitle>
                <CardDescription>"Four regions, one of them new"</CardDescription>
            </CardHeader>
            <CardContent>
                <ChoroplethChart aria_label="Data center regions on a world map">
                    <ChoroplethFeatures />
                    <ChoroplethMarker coordinates={(-77.5, 39.0)} label="Virginia" show_label=true />
                    <ChoroplethMarker coordinates={(-6.3, 53.3)} label="Dublin" shape=MarkerShape::Diamond color="var(--chart-4)" show_label=true />
                    <ChoroplethMarker coordinates={(103.8, 1.35)} label="Singapore" shape=MarkerShape::Square color="var(--chart-3)" glow=true show_label=true />
                    <ChoroplethMarker coordinates={(-46.6, -23.5)} label="Sao Paulo, new" shape=MarkerShape::Pin color="var(--chart-5)" pulse=true show_label=true />
                    <ChoroplethTooltip />
                </ChoroplethChart>
            </CardContent>
        </Card>
    }
}
// </choropleth-markers>

// <choropleth-background>
fn choropleth_background() -> impl IntoView {
    // online() is this gallery's sample data: a row per country, named as the map names it.
    view! {
        <Card class="w-full max-w-2xl">
            <CardHeader>
                <CardTitle>"People online"</CardTitle>
                <CardDescription>"Over a tinted sea"</CardDescription>
            </CardHeader>
            <CardContent>
                <ChoroplethChart data=online() zoom_enabled=true aria_label="People online">
                    <ChoroplethBackground />
                    <ChoroplethFeatures />
                    <ChoroplethTooltip value_label="Online" format_value=|value| format!("{value:.0}%") />
                </ChoroplethChart>
            </CardContent>
        </Card>
    }
}
// </choropleth-background>
