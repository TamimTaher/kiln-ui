use crate::site::Doc;
use crate::ui::button::{Button, Size, Variant};
use crate::ui::card::{Card, CardAction, CardContent, CardDescription, CardHeader, CardTitle};
use crate::ui::chart_geo::Projection;
use crate::ui::charts::{Row, Status};
use crate::ui::route_map_chart::{Route, RouteMapChart, RouteMapGraticule, RouteMapLand, RouteMapLegend, RouteMapPlaces, RouteMapRoutes, RouteMapTooltip};
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "route-map-chart",
    group: "Maps",
    title: "Route Map",
    icon: crate::icons::GLOBE,
    summary: "Connections between places as great-circle arcs: flights, shipping lanes, migrations. Busier routes are drawn wider.",
    intro: "A route map shows what connects to what, and how strongly. The chart's rows are the places, each with a longitude and a latitude; `RouteMapRoutes` takes the routes, each naming two places and optionally a value and a group. A route is drawn along the great circle between its ends, the shortest way over the globe, which is why a flight from London to Los Angeles bows north. `RouteMapPlaces` dots the places on top.",
    file: "src/ui/route_map_chart.rs",
    source: include_str!("../ui/route_map_chart.rs"),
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
use crate::ui::route_map_chart::{Route, RouteMapChart, RouteMapLand, RouteMapPlaces, RouteMapRoutes, RouteMapTooltip};

// The rows are the places; a route names two of them.
let places = vec![
    Row::named(\"London\", &[(\"longitude\", -0.45), (\"latitude\", 51.47)]),
    Row::named(\"New York\", &[(\"longitude\", -73.78), (\"latitude\", 40.64)]),
];
let routes = vec![Route::new(\"London\", \"New York\", 180.0)];

view! {
    <RouteMapChart data=places aria_label=\"Weekly flights between hubs\">
        <RouteMapLand />
        <RouteMapRoutes routes=routes />
        <RouteMapPlaces />
        <RouteMapTooltip value_label=\"Weekly flights\" />
    </RouteMapChart>
}",
    a11y: "The chart is announced as an image named by `aria_label`; add `aria_description` for the takeaway, since a screen reader can't see the shape of the data. Colors alone never carry the meaning: every value is also printed, in a label, a legend or the tooltip. With reduced motion the entrance is skipped. A map's shapes can't be read aloud, so say what it shows in `aria_description`, and give a table of the same values when they matter.",
    keys: &[],
    demos: &[
        ("widths", "Routes and widths", "A route's width comes from its value, in four steps between the two ends of `width_range`, on a square-root scale: routes of similar weight look alike, and the busiest doesn't drown the rest. A route with no value is drawn at the thin end. A route that names a place missing from the rows is skipped."),
        ("hovering", "Hovering routes", "Pointing at a route fades the others to `inactive_opacity` and shows its two ends, its value and its group; `fade_on_hover` set to false keeps them all lit. Each line has a wider unseen twin for the pointer, so a 1 px route is no harder to catch than a 4 px one."),
        ("regions", "Regions and colors", "`color_by_group` gives each group its own theme color in order of appearance, and `RouteMapLegend` names them. The root takes the same `projection`, `rotate` and `fit` as the other maps: here the Pacific sits in the middle, so its routes aren't cut at the map's edge."),
        ("loading", "Loading state", "Pass `status` as `Status::Loading` while the data is on its way and the land pulses as a skeleton. Switch to Ready and the map fades in, in the same box."),
    ],
    demo_source: include_str!("route_map_chart.rs"),
    render,
    api: &[
        (
            "RouteMapChart",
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
            "RouteMapRoutes",
            &[
                ("routes", "Vec<Route>", "required", "The connections, each naming two places by their rows' names."),
                ("color", "&'static str", "var(--chart-1)", "One color for every route."),
                ("color_by_group", "bool", "false", "Gives each group its own theme color instead."),
                ("width_range", "(f64, f64)", "(1.0, 4.0)", "The thinnest and the thickest a route is drawn, in pixels."),
                ("opacity", "f64", "0.75", "The routes' opacity, so crossings show through."),
                ("inactive_opacity", "f64", "0.2", "The other routes' opacity while one is hovered."),
                ("fade_on_hover", "bool", "true", "Whether the other routes fade on hover."),
            ],
        ),
        (
            "Route",
            &[
                ("from", "&'static str", "required", "The name of the place it leaves."),
                ("to", "&'static str", "required", "The name of the place it reaches."),
                ("value", "f64", "required", "How busy it is; 0 draws it at the thinnest."),
                ("group", "&'static str", "\"\"", "What it belongs to, such as a carrier. Set with `.group(..)`."),
            ],
        ),
        (
            "RouteMapPlaces",
            &[
                ("radius", "f64", "3.5", "The dots' radius."),
                ("color", "&'static str", "var(--foreground)", "The dots' color."),
                ("show_labels", "bool", "false", "Writes each place's name beside its dot."),
            ],
        ),
        (
            "RouteMapLand",
            &[
                ("fill", "&'static str", "a muted gray", "The countries' color."),
                ("stroke", "&'static str", "var(--background)", "The borders' color."),
                ("stroke_width", "f64", "0.5", "The borders' width."),
            ],
        ),
        (
            "RouteMapGraticule",
            &[
                ("step", "f64", "20.0", "Degrees between two lines."),
                ("stroke", "&'static str", "var(--border)", "The lines' color."),
                ("stroke_width", "f64", "0.6", "The lines' width."),
                ("outline", "bool", "true", "Draws the world's outline as well."),
            ],
        ),
        (
            "RouteMapTooltip",
            &[
                ("value_label", "&'static str", "\"Value\"", "What the panel calls the value."),
                ("format_value", "Option<fn(f64) -> String>", "None", "Prints the value."),
            ],
        ),
        (
            "RouteMapLegend",
            &[
                ("title", "String", "\"\"", "A word before the entries."),
            ],
        ),
    ],
};

demos!(hero, widths, hovering, regions, loading);

/// The page's sample data: a row per airport, with where it is.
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

// <hero>
fn hero() -> impl IntoView {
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
// </hero>

// <widths>
fn widths() -> impl IntoView {
    view! {
        <Card class="w-full max-w-2xl">
            <CardHeader>
                <CardTitle>"Weekly flights"</CardTitle>
                <CardDescription>"From hairlines to 7 px"</CardDescription>
            </CardHeader>
            <CardContent>
                <RouteMapChart data=airports() aria_label="Weekly flights between hubs, with wider lines for busier routes">
                    <RouteMapLand />
                    <RouteMapRoutes routes=routes() width_range={(0.75, 7.0)} color="var(--chart-2)" opacity=0.6 />
                    <RouteMapPlaces show_labels=true />
                    <RouteMapTooltip value_label="Weekly flights" />
                </RouteMapChart>
            </CardContent>
        </Card>
    }
}
// </widths>

// <hovering>
fn hovering() -> impl IntoView {
    view! {
        <Card class="w-full max-w-2xl">
            <CardHeader>
                <CardTitle>"Weekly flights"</CardTitle>
                <CardDescription>"The others nearly disappear on hover"</CardDescription>
            </CardHeader>
            <CardContent>
                <RouteMapChart data=airports() aria_label="Weekly flights between hubs">
                    <RouteMapLand />
                    <RouteMapRoutes routes=routes() inactive_opacity=0.06 />
                    <RouteMapPlaces radius=3.0 />
                    <RouteMapTooltip value_label="Weekly flights" format_value=|value| format!("{value:.0} a week") />
                </RouteMapChart>
            </CardContent>
        </Card>
    }
}
// </hovering>

// <regions>
fn regions() -> impl IntoView {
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
// </regions>

// <loading>
fn loading() -> impl IntoView {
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
// </loading>
