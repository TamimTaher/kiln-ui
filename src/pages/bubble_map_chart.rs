use crate::site::Doc;
use crate::ui::bubble_map_chart::{BubbleMapBubbles, BubbleMapChart, BubbleMapGraticule, BubbleMapLand, BubbleMapLegend, BubbleMapTooltip};
use crate::ui::button::{Button, Size, Variant};
use crate::ui::card::{Card, CardAction, CardContent, CardDescription, CardHeader, CardTitle};
use crate::ui::chart_geo::{Fit, Projection};
use crate::ui::charts::{Row, Status};
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "bubble-map-chart",
    group: "Maps",
    title: "Bubble Map",
    icon: crate::icons::GLOBE,
    summary: "Values at places: a circle per row on a map, its area scaled to the value. Show the whole world or fit the map to your points.",
    intro: "A bubble map is for data that lives at points rather than in regions: cities, stores, stations. Each row has a longitude, a latitude and a value, and `BubbleMapBubbles` draws it as a circle whose area follows the value, the big ones underneath so a small one is never hidden. `BubbleMapChart` holds the projection; the land, the graticule, the tooltip and the legend are layers. The country outlines ship with the component.",
    file: "src/ui/bubble_map_chart.rs",
    source: include_str!("../ui/bubble_map_chart.rs"),
    depends: &[],
    extra_files: &[
        ("src/ui/charts.rs", include_str!("../ui/charts.rs")),
        ("src/ui/chart_frame.rs", include_str!("../ui/chart_frame.rs")),
        ("src/ui/chart_geo.rs", include_str!("../ui/chart_geo.rs")),
        ("src/ui/world_countries.rs", include_str!("../ui/world_countries.rs")),
        ("src/ui/chart_plot.rs", include_str!("../ui/chart_plot.rs")),
        ("src/ui/class.rs", include_str!("../ui/class.rs")),
    ],
    crates: &["cargo add leptos --features csr", crate::site::CHART_WEB],
    usage: "use crate::ui::bubble_map_chart::{BubbleMapBubbles, BubbleMapChart, BubbleMapLand, BubbleMapTooltip};
use crate::ui::charts::Row;

// Each row is one place: where it is, and its value.
let rows = vec![
    Row::named(\"Tokyo\", &[(\"longitude\", 139.7), (\"latitude\", 35.7), (\"orders\", 1000.0)]),
    Row::named(\"London\", &[(\"longitude\", -0.1), (\"latitude\", 51.5), (\"orders\", 880.0)]),
];

view! {
    <BubbleMapChart data=rows aria_label=\"Weekly orders by city\">
        <BubbleMapLand />
        <BubbleMapBubbles data_key=\"orders\" />
        <BubbleMapTooltip value_label=\"Orders\" />
    </BubbleMapChart>
}",
    a11y: "The chart is announced as an image named by `aria_label`; add `aria_description` for the takeaway, since a screen reader can't see the shape of the data. Colors alone never carry the meaning: every value is also printed, in a label, a legend or the tooltip. With reduced motion the entrance is skipped. A map's shapes can't be read aloud, so say what it shows in `aria_description`, and give a table of the same values when they matter.",
    keys: &[],
    demos: &[
        ("sizing", "Sizing", "The largest value gets a circle of `max_radius`, 22 px, and the others scale by area: a quarter of the value is half the radius. Scaling the radius directly would make big values look far bigger than they are. `min_radius` keeps the smallest ones visible and easy to point at."),
        ("categories", "Categories", "`color_key` names a field that holds each row's category as an index into `groups`. Each group takes the next theme color, the tooltip names it, and `BubbleMapLegend` lists them under the map."),
        ("regions", "Regions and projections", "`fit` set to `Fit::Data` zooms the map to the rows' places with some room around them, so a regional data set fills the box. `projection` picks how the world is laid flat: Equal Earth keeps areas true, Natural Earth is a softer compromise, and Mercator keeps shapes, which suits a single region. `rotate` moves another longitude to the middle."),
        ("loading", "Loading state", "Pass `status` as `Status::Loading` while the data is on its way and the land pulses as a skeleton. Switch to Ready and the map fades in, in the same box."),
    ],
    demo_source: include_str!("bubble_map_chart.rs"),
    render,
    api: &[
        (
            "BubbleMapChart",
            &[
                ("data", "Signal<Vec<Row>>", "[]", "The rows: places with a longitude and a latitude."),
                ("longitude_key", "&'static str", "\"longitude\"", "The key of each row's longitude, in degrees east."),
                ("latitude_key", "&'static str", "\"latitude\"", "The key of each row's latitude, in degrees north."),
                ("projection", "Projection", "EqualEarth", "How the world is laid flat: EqualEarth, NaturalEarth, Mercator or Orthographic."),
                ("rotate", "(f64, f64)", "(0.0, 0.0)", "The longitude and latitude that sit in the middle."),
                ("rotation", "Option<RwSignal<(f64, f64)>>", "None", "The same as a signal of your own, to turn the map from outside."),
                ("fit", "Fit", "World", "World shows the whole world; Data zooms to the rows' places."),
                ("zoom_enabled", "bool", "false", "Wheel to zoom and drag to pan."),
                ("zoom_min", "f64", "0.5", "The furthest out the wheel zooms."),
                ("zoom_max", "f64", "4.0", "The furthest in the wheel zooms."),
                ("status", "Signal<Status>", "Ready", "`Status::Loading` draws a skeleton."),
                ("loading_label", "String", "\"\"", "A line of text over the loading skeleton."),
                ("animation_duration", "f64", "900.0", "How long the entrance takes, in milliseconds; 0 skips it."),
                ("aspect_ratio", "&'static str", "\"2 / 1\"", "The chart's shape, unless `style` gives it a height."),
                ("class", "String", "\"\"", "Extra classes for the container."),
                ("style", "String", "\"\"", "Inline style for the container."),
                ("aria_label", "String", "\"Map\"", "The chart's name for screen readers."),
                ("aria_description", "String", "\"\"", "The takeaway, for screen readers."),
                ("children", "Children", "required", "The layers, drawn in the order written."),
            ],
        ),
        (
            "BubbleMapBubbles",
            &[
                ("data_key", "&'static str", "required", "The key of each row's value."),
                ("max_radius", "f64", "22.0", "The largest value's radius, in pixels."),
                ("min_radius", "f64", "2.0", "The smallest radius a bubble may have."),
                ("color_key", "&'static str", "\"\"", "A field holding each row's category, as an index into `groups`."),
                ("groups", "Vec<&'static str>", "[]", "The categories' names, in the order their indices count."),
                ("color", "&'static str", "var(--chart-1)", "One fill for every bubble, when there are no categories."),
                ("fill_opacity", "f64", "0.65", "The fill's opacity, so overlapping bubbles show through."),
                ("stroke", "&'static str", "var(--background)", "The bubbles' outline."),
                ("fade_on_hover", "bool", "true", "Whether the other bubbles step back while one is hovered."),
                ("inactive_opacity", "f64", "0.25", "Their opacity then."),
            ],
        ),
        (
            "BubbleMapLand",
            &[
                ("fill", "&'static str", "a muted gray", "The countries' color."),
                ("stroke", "&'static str", "var(--background)", "The borders' color."),
                ("stroke_width", "f64", "0.5", "The borders' width."),
            ],
        ),
        (
            "BubbleMapGraticule",
            &[
                ("step", "f64", "20.0", "Degrees between two lines."),
                ("stroke", "&'static str", "var(--border)", "The lines' color."),
                ("stroke_width", "f64", "0.6", "The lines' width."),
                ("outline", "bool", "true", "Draws the world's outline as well."),
            ],
        ),
        (
            "BubbleMapTooltip",
            &[
                ("value_label", "&'static str", "\"Value\"", "What the panel calls the value."),
                ("format_value", "Option<fn(f64) -> String>", "None", "Prints the value."),
            ],
        ),
        (
            "BubbleMapLegend",
            &[
                ("title", "String", "\"\"", "A word before the entries."),
            ],
        ),
    ],
};

demos!(hero, sizing, categories, regions, loading);

/// The page's sample data: a row per city with its place, its weekly orders in thousands and its region's index.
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

// <hero>
fn hero() -> impl IntoView {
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
// </hero>

// <sizing>
fn sizing() -> impl IntoView {
    view! {
        <Card class="w-full max-w-2xl">
            <CardHeader>
                <CardTitle>"Weekly orders"</CardTitle>
                <CardDescription>"A larger top bubble and a floor of 4 px"</CardDescription>
            </CardHeader>
            <CardContent>
                <BubbleMapChart data=cities() aria_label="Weekly orders by city, with larger bubbles">
                    <BubbleMapLand />
                    <BubbleMapBubbles data_key="orders" max_radius=32.0 min_radius=4.0 color="var(--chart-3)" fill_opacity=0.5 />
                    <BubbleMapTooltip value_label="Orders" format_value=|value| format!("{value:.0}K") />
                </BubbleMapChart>
            </CardContent>
        </Card>
    }
}
// </sizing>

// <categories>
fn categories() -> impl IntoView {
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
// </categories>

// <regions>
fn regions() -> impl IntoView {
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
// </regions>

// <loading>
fn loading() -> impl IntoView {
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
// </loading>
