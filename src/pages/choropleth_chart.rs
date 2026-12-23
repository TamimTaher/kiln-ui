use crate::site::Doc;
use crate::ui::button::{Button, Size, Variant};
use crate::ui::card::{Card, CardAction, CardContent, CardDescription, CardHeader, CardTitle};
use crate::ui::chart_layers::ChartPattern;
use crate::ui::charts::{Row, Status};
use crate::ui::choropleth_chart::{ChoroplethBackground, ChoroplethChart, ChoroplethDotGrid, ChoroplethFeatures, ChoroplethGraticule, ChoroplethMarker, ChoroplethTooltip, Lattice, MarkerShape};
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "choropleth-chart",
    group: "Maps",
    title: "Choropleth Chart",
    icon: crate::icons::GLOBE,
    summary: "A world map with each country shaded by its value. Zoom and pan it, lean it back, pin markers to it, or draw the land as dots.",
    intro: "A choropleth answers where: every country is filled with a step of one color, darker for a higher value. A row belongs to the country whose name it carries, and a country without a row stays gray. `ChoroplethChart` holds the projection and the camera; `ChoroplethFeatures` draws the countries, and the graticule, the markers and the tooltip are layers you add around it. The outlines are Natural Earth's 1:110m countries and ship with the component, so nothing is fetched.",
    file: "src/ui/choropleth_chart.rs",
    source: include_str!("../ui/choropleth_chart.rs"),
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
use crate::ui::choropleth_chart::{ChoroplethChart, ChoroplethFeatures, ChoroplethGraticule, ChoroplethTooltip};

// A row per country, named as the map names it.
let rows = vec![Row::named(\"France\", &[(\"value\", 87.0)]), Row::named(\"Brazil\", &[(\"value\", 81.0)])];

view! {
    <ChoroplethChart data=rows aria_label=\"People online by country\">
        <ChoroplethGraticule />
        <ChoroplethFeatures />
        <ChoroplethTooltip value_label=\"Online\" />
    </ChoroplethChart>
}",
    a11y: "The chart is announced as an image named by `aria_label`; add `aria_description` for the takeaway, since a screen reader can't see the shape of the data. Colors alone never carry the meaning: every value is also printed, in a label, a legend or the tooltip. With reduced motion the entrance is skipped. A map's shapes can't be read aloud, so say what it shows in `aria_description`, and give a table of the same values when they matter.",
    keys: &[],
    demos: &[
        ("shading", "Shading by value", "The rows' lowest and highest values are cut into equal steps, one per color in `colors`, lowest first. Pass `domain` to fix the range instead, so two maps shade alike or a percentage always runs from 0 to 100. Few steps are easier to tell apart than many: five is the default."),
        ("zoom", "Zoom and pan", "`zoom_enabled` lets the wheel zoom between `zoom_min` and `zoom_max`, and a drag pan. `click_to_zoom` on the features flies to the country you click, and a second click on it flies back. Borders and markers keep their width while the map grows."),
        ("tilted", "A tilted camera", "`tilt` leans the map back and `yaw` turns it, both in degrees, for a map that reads as a surface on a landing page. Hovering still works, since the countries are tilted and not a picture of them. Keep the angles small where values must be compared: a leaned map shrinks the far countries."),
        ("markers", "Markers", "A `ChoroplethMarker` pins a mark to a longitude and a latitude: a circle, a square, a diamond or a pin. `pulse` adds a ring that keeps spreading, `glow` a halo, and `show_label` writes the name beside it; without it the label is in the tooltip."),
        ("dots", "Dot grid", "`ChoroplethDotGrid` draws the land as dots instead of outlines, each shaded by its country's value. `gap` is the distance between dots in degrees, `lattice` lays them in rows and columns or as a honeycomb, and `show_ocean` dots the sea as well."),
        ("patterns", "Patterns", "Shade and hatching can say two things at once. Put a `ChartPattern` in the chart, point `pattern` at it and name the field that marks a row in `pattern_key`: those countries get the pattern over their fill. Here it marks the values that are estimates."),
        ("loading", "Loading state", "Pass `status` as `Status::Loading` while the data is on its way and the land pulses as a skeleton. Switch to Ready and the map fades in, in the same box."),
    ],
    demo_source: include_str!("choropleth_chart.rs"),
    render,
    api: &[
        (
            "ChoroplethChart",
            &[
                ("data", "Signal<Vec<Row>>", "[]", "A row per country, named as the map names it, with its value."),
                ("projection", "Projection", "EqualEarth", "How the world is laid flat: EqualEarth, NaturalEarth, Mercator or Orthographic."),
                ("rotate", "(f64, f64)", "(0.0, 0.0)", "The longitude and latitude that sit in the middle."),
                ("rotation", "Option<RwSignal<(f64, f64)>>", "None", "The same as a signal of your own, to turn the map from outside."),
                ("zoom_enabled", "bool", "false", "Wheel to zoom and drag to pan."),
                ("zoom_min", "f64", "0.5", "The furthest out the wheel zooms."),
                ("zoom_max", "f64", "4.0", "The furthest in the wheel zooms."),
                ("tilt", "f64", "0.0", "Leans the map back, in degrees."),
                ("yaw", "f64", "0.0", "Turns the leaned map, in degrees."),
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
            "ChoroplethFeatures",
            &[
                ("data_key", "&'static str", "\"value\"", "The key of each row's value."),
                ("colors", "Vec<&'static str>", "five steps", "The colors to shade with, lowest first."),
                ("domain", "Option<(f64, f64)>", "None", "The range the steps span, in place of the rows' lowest and highest."),
                ("fill", "&'static str", "a light gray", "The color of a country without a row."),
                ("stroke", "&'static str", "var(--background)", "The borders' color."),
                ("stroke_width", "f64", "0.5", "The borders' width."),
                ("faded_opacity", "f64", "0.45", "The other countries' opacity while one is hovered."),
                ("pattern_key", "&'static str", "\"\"", "A field that marks a row's country to get the pattern: any number but 0."),
                ("pattern", "&'static str", "\"\"", "The pattern's fill, such as `url(#hatch)`."),
                ("click_to_zoom", "bool", "false", "A click flies to the country; a second click flies back."),
            ],
        ),
        (
            "ChoroplethDotGrid",
            &[
                ("gap", "f64", "3.0", "Degrees between two dots."),
                ("dot_size", "f64", "1.7", "A dot's radius, in pixels."),
                ("lattice", "Lattice", "Square", "Square for rows and columns, Hex for a honeycomb."),
                ("show_ocean", "bool", "false", "Dots over the sea as well."),
                ("data_key", "&'static str", "\"value\"", "The key of each row's value."),
                ("colors", "Vec<&'static str>", "five steps", "The colors to shade with, lowest first."),
                ("domain", "Option<(f64, f64)>", "None", "The range the steps span."),
                ("color", "&'static str", "a mid gray", "The dots of a country without a row."),
                ("ocean_color", "&'static str", "a light gray", "The dots over the sea."),
            ],
        ),
        (
            "ChoroplethMarker",
            &[
                ("coordinates", "(f64, f64)", "required", "The place: its longitude, then its latitude."),
                ("label", "String", "\"\"", "The marker's name, for the tooltip and the label."),
                ("shape", "MarkerShape", "Circle", "Circle, Square, Diamond or Pin."),
                ("size", "f64", "5.0", "Half the marker's width, in pixels."),
                ("color", "&'static str", "var(--chart-2)", "The marker's color."),
                ("pulse", "bool", "false", "A ring that keeps spreading out from the marker."),
                ("glow", "bool", "false", "A soft halo under the marker."),
                ("show_label", "bool", "false", "Writes the label beside the marker."),
            ],
        ),
        (
            "ChoroplethGraticule",
            &[
                ("step", "f64", "20.0", "Degrees between two lines."),
                ("stroke", "&'static str", "var(--border)", "The lines' color."),
                ("stroke_width", "f64", "0.6", "The lines' width."),
                ("outline", "bool", "true", "Draws the world's outline as well."),
            ],
        ),
        (
            "ChoroplethBackground",
            &[
                ("fill", "&'static str", "a tint of the first theme color", "The sea's color, inside the world's outline."),
                ("stroke", "&'static str", "var(--border)", "The outline's color."),
            ],
        ),
        (
            "ChoroplethTooltip",
            &[
                ("value_label", "&'static str", "\"Value\"", "What the panel calls the value."),
                ("format_value", "Option<fn(f64) -> String>", "None", "Prints the value."),
            ],
        ),
    ],
};

demos!(hero, shading, zoom, tilted, markers, dots, patterns, loading);

/// The page's sample data: the share of people online per country, in percent. A 1 under `estimate` marks a guess.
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

// <hero>
fn hero() -> impl IntoView {
    view! {
        <Card class="w-full max-w-2xl">
            <CardHeader>
                <CardTitle>"Choropleth Chart"</CardTitle>
                <CardDescription>"People online, percent of the population"</CardDescription>
            </CardHeader>
            <CardContent>
                <ChoroplethChart data=online() aria_label="Share of people online by country" aria_description="Highest across Europe, North America and the Gulf, lowest in the Sahel and central Africa.">
                    <ChoroplethBackground />
                    <ChoroplethGraticule />
                    <ChoroplethFeatures />
                    <ChoroplethTooltip value_label="Online" format_value=|value| format!("{value:.0}%") />
                </ChoroplethChart>
            </CardContent>
        </Card>
    }
}
// </hero>

// <shading>
fn shading() -> impl IntoView {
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
// </shading>

// <zoom>
fn zoom() -> impl IntoView {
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
// </zoom>

// <tilted>
fn tilted() -> impl IntoView {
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
// </tilted>

// <markers>
fn markers() -> impl IntoView {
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
// </markers>

// <dots>
fn dots() -> impl IntoView {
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
// </dots>

// <patterns>
fn patterns() -> impl IntoView {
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
// </patterns>

// <loading>
fn loading() -> impl IntoView {
    let status = RwSignal::new(Status::Loading);
    view! {
        <Card class="w-full max-w-2xl">
            <CardHeader>
                <CardTitle>"People online"</CardTitle>
                <CardDescription>"Toggle the status"</CardDescription>
                <CardAction>
                    <Button variant=Variant::Outline size=Size::Sm on:click=move |_| status.update(|now| *now = if *now == Status::Loading { Status::Ready } else { Status::Loading })>
                        {move || if status.get() == Status::Loading { "Show data" } else { "Show loading" }}
                    </Button>
                </CardAction>
            </CardHeader>
            <CardContent>
                <ChoroplethChart data=online() status=status loading_label="Loading" aria_label="Share of people online by country">
                    <ChoroplethFeatures />
                </ChoroplethChart>
            </CardContent>
        </Card>
    }
}
// </loading>
