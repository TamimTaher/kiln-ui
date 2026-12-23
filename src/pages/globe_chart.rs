use crate::site::Doc;
use crate::ui::button::{Button, Size, Variant};
use crate::ui::card::{Card, CardAction, CardContent, CardDescription, CardHeader, CardTitle};
use crate::ui::charts::{Row, Status};
use crate::ui::globe_chart::{GlobeChart, GlobeGraticule, GlobeLand, GlobeMarkers, GlobeSphere, GlobeTooltip};
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "globe-chart",
    group: "Maps",
    title: "Globe",
    icon: crate::icons::GLOBE,
    summary: "The world on a sphere you turn by dragging, with markers that slip out of sight round the back.",
    intro: "A globe trades the whole picture for true shapes: no projection stretches Greenland, but you only see half the world at once. `GlobeChart` is an orthographic map that a drag turns; `GlobeSphere` is the sea and the rim, `GlobeGraticule` the lines of longitude and latitude, `GlobeLand` the countries, and `GlobeMarkers` a dot per row. It is drawn as SVG like the other maps, not on a canvas, so it scales with the page and takes the theme's colors.",
    file: "src/ui/globe_chart.rs",
    source: include_str!("../ui/globe_chart.rs"),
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
    usage: "use crate::ui::charts::Row;
use crate::ui::globe_chart::{GlobeChart, GlobeGraticule, GlobeLand, GlobeMarkers, GlobeSphere, GlobeTooltip};

// Each row is one marker: where it is.
let rows = vec![Row::named(\"Tokyo\", &[(\"longitude\", 139.7), (\"latitude\", 35.7)])];

view! {
    <GlobeChart data=rows aria_label=\"Offices around the world\">
        <GlobeSphere />
        <GlobeGraticule />
        <GlobeLand />
        <GlobeMarkers />
        <GlobeTooltip />
    </GlobeChart>
}",
    a11y: "The chart is announced as an image named by `aria_label`; add `aria_description` for the takeaway, since a screen reader can't see the shape of the data. Colors alone never carry the meaning: every value is also printed, in a label, a legend or the tooltip. With reduced motion the entrance is skipped. A map's shapes can't be read aloud, so say what it shows in `aria_description`, and give a table of the same values when they matter. Dragging has no keyboard equivalent on its own: pass a `rotation` signal and offer buttons, as under Touch screens.",
    keys: &[],
    demos: &[
        ("turning", "Turning the globe", "`center` is the longitude and latitude that face the reader at first. A drag turns the globe a third of a degree per pixel, and the tilt stops at 80 degrees north or south so it never rolls over a pole. Markers and countries round the back aren't drawn."),
        ("touch", "Touch screens", "A draggable globe keeps every touch that starts on it, so a thumb landing on it turns the globe instead of scrolling the page. On a phone, where the globe may fill the screen's width, that can trap the reader. Set `draggable` to false and the page scrolls as usual; pass a `rotation` signal and turn the globe with buttons instead."),
        ("sized", "Sized markers", "Give `GlobeMarkers` a `data_key` and each dot's area follows that value, the largest at `radius`. The tooltip then shows the value, named and printed by `GlobeTooltip`."),
        ("loading", "Loading state", "Pass `status` as `Status::Loading` while the data is on its way and the land pulses as a skeleton. Switch to Ready and the map fades in, in the same box."),
    ],
    demo_source: include_str!("globe_chart.rs"),
    render,
    api: &[
        (
            "GlobeChart",
            &[
                ("data", "Signal<Vec<Row>>", "[]", "The markers' rows: places with a longitude and a latitude."),
                ("center", "(f64, f64)", "(10.0, 20.0)", "The longitude and latitude that face the reader at first."),
                ("rotation", "Option<RwSignal<(f64, f64)>>", "None", "The same as a signal of your own, to turn the globe from outside."),
                ("draggable", "bool", "true", "Whether a drag turns the globe."),
                ("longitude_key", "&'static str", "\"longitude\"", "The key of each row's longitude."),
                ("latitude_key", "&'static str", "\"latitude\"", "The key of each row's latitude."),
                ("status", "Signal<Status>", "Ready", "`Status::Loading` draws a skeleton."),
                ("loading_label", "String", "\"\"", "A line of text over the loading skeleton."),
                ("aspect_ratio", "&'static str", "\"1 / 1\"", "The chart's shape, unless `style` gives it a height."),
                ("class", "String", "\"\"", "Extra classes for the container."),
                ("style", "String", "\"\"", "Inline style for the container."),
                ("aria_label", "String", "\"Globe\"", "The chart's name for screen readers."),
                ("aria_description", "String", "\"\"", "The takeaway, for screen readers."),
                ("children", "Children", "required", "The layers, drawn in the order written."),
            ],
        ),
        (
            "GlobeMarkers",
            &[
                ("data_key", "&'static str", "\"\"", "A field to size the dots by. Left out, every dot is `radius`."),
                ("radius", "f64", "5.0", "A dot's radius, or with `data_key` the largest value's."),
                ("color", "&'static str", "var(--chart-1)", "The dots' color."),
                ("fade_on_hover", "bool", "true", "Whether the other dots step back while one is hovered."),
                ("inactive_opacity", "f64", "0.3", "Their opacity then."),
            ],
        ),
        (
            "GlobeSphere",
            &[
                ("fill", "&'static str", "a tint of the first theme color", "The sea's color."),
                ("stroke", "&'static str", "var(--border)", "The rim's color."),
            ],
        ),
        (
            "GlobeLand",
            &[
                ("fill", "&'static str", "a muted gray", "The countries' color."),
                ("stroke", "&'static str", "var(--background)", "The borders' color."),
                ("stroke_width", "f64", "0.5", "The borders' width."),
            ],
        ),
        (
            "GlobeGraticule",
            &[
                ("step", "f64", "20.0", "Degrees between two lines."),
                ("stroke", "&'static str", "var(--border)", "The lines' color."),
                ("stroke_width", "f64", "0.6", "The lines' width."),
                ("outline", "bool", "true", "Draws the world's outline as well."),
            ],
        ),
        (
            "GlobeTooltip",
            &[
                ("value_label", "&'static str", "\"Value\"", "What the panel calls the value."),
                ("format_value", "Option<fn(f64) -> String>", "None", "Prints the value."),
            ],
        ),
    ],
};

demos!(hero, turning, touch, sized, loading);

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
// </hero>

// <turning>
fn turning() -> impl IntoView {
    view! {
        <Card class="w-full max-w-2xl">
            <CardHeader>
                <CardTitle>"Cities"</CardTitle>
                <CardDescription>"Starting over the Pacific"</CardDescription>
            </CardHeader>
            <CardContent>
                <GlobeChart data=cities() center={(165.0, -10.0)} class="mx-auto max-w-sm" aria_label="Cities on a globe, seen from over the Pacific">
                    <GlobeSphere />
                    <GlobeGraticule step=30.0 />
                    <GlobeLand />
                    <GlobeMarkers color="var(--chart-4)" />
                    <GlobeTooltip />
                </GlobeChart>
            </CardContent>
        </Card>
    }
}
// </turning>

// <touch>
fn touch() -> impl IntoView {
    let rotation = RwSignal::new((10.0, 20.0));
    view! {
        <Card class="w-full max-w-2xl">
            <CardHeader>
                <CardTitle>"Cities"</CardTitle>
                <CardDescription>"Turned with buttons, not by dragging"</CardDescription>
            </CardHeader>
            <CardContent>
                <div class="flex flex-col items-center gap-3">
                    <GlobeChart data=cities() rotation=rotation draggable=false class="w-full max-w-sm" aria_label="Cities on a globe turned with buttons">
                        <GlobeSphere />
                        <GlobeGraticule />
                        <GlobeLand />
                        <GlobeMarkers />
                        <GlobeTooltip />
                    </GlobeChart>
                    <div class="flex gap-2">
                        <Button variant=Variant::Outline size=Size::Sm on:click=move |_| rotation.update(|at| at.0 -= 40.0)>"Turn west"</Button>
                        <Button variant=Variant::Outline size=Size::Sm on:click=move |_| rotation.update(|at| at.0 += 40.0)>"Turn east"</Button>
                    </div>
                </div>
            </CardContent>
        </Card>
    }
}
// </touch>

// <sized>
fn sized() -> impl IntoView {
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
// </sized>

// <loading>
fn loading() -> impl IntoView {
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
// </loading>
