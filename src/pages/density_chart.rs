use crate::site::Doc;
use crate::ui::button::{Button, Size, Variant};
use crate::ui::card::{Card, CardAction, CardContent, CardDescription, CardHeader, CardTitle};
use crate::ui::charts::{Row, Status};
use crate::ui::density_chart::{DensityChart, DensityContours, DensityGrid, DensityLegend, DensityPoints, DensityTooltip, DensityXAxis, DensityYAxis};
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "density-chart",
    group: "Distribution",
    title: "Density Chart",
    icon: crate::icons::CHART_COLUMN,
    summary: "See where a scatter's points pile up, as nested contour bands under the dots. Each group can get its own estimate and color, and the dots are optional.",
    intro: "A density chart lays an estimate of where the points concentrate under a scatter plot, drawn as nested bands like the contours of a hill. Rows are observations: a number under `x_data_key` and one under `y_data_key`, and a row's name is its group. The bands always sit under the points, and only the points react to the pointer, so a chart without `DensityPoints` has no tooltip.",
    file: "src/ui/density_chart.rs",
    source: include_str!("../ui/density_chart.rs"),
    depends: &[],
    extra_files: &[
        ("src/ui/charts.rs", include_str!("../ui/charts.rs")),
        ("src/ui/chart_frame.rs", include_str!("../ui/chart_frame.rs")),
        ("src/ui/chart_plot.rs", include_str!("../ui/chart_plot.rs")),
        ("src/ui/class.rs", include_str!("../ui/class.rs")),
    ],
    crates: &["cargo add leptos --features csr", crate::site::CHART_WEB],
    usage: "use crate::ui::charts::Row;
use crate::ui::density_chart::{DensityChart, DensityContours, DensityGrid, DensityPoints, DensityTooltip, DensityXAxis, DensityYAxis};

let rows = vec![Row::named(\"\", &[(\"days\", 38.0), (\"fare\", 240.0)]), Row::named(\"\", &[(\"days\", 12.0), (\"fare\", 410.0)])];

view! {
    <DensityChart data=rows x_data_key=\"days\" y_data_key=\"fare\" aria_label=\"Fare against days booked ahead\">
        <DensityGrid horizontal=true />
        <DensityContours />
        <DensityPoints x_label=\"Days ahead\" y_label=\"Fare\" />
        <DensityXAxis label=\"Days booked ahead\" />
        <DensityYAxis />
        <DensityTooltip />
    </DensityChart>
}",
    a11y: "The chart is announced as an image named by `aria_label`; add `aria_description` for the takeaway, since a screen reader can't see the shape of the data. Colors alone never carry the meaning: every value is also printed, in a label, a legend or the tooltip. With reduced motion the entrance is skipped.",
    keys: &[],
    demos: &[
        ("smoothing", "Smoothing and levels", "`bandwidth` on `DensityContours` is the smoothing radius in pixels, 20 by default. Raise it for broad, soft shapes, or lower it to keep nearby clusters apart. Because it is in pixels, the same data looks smoother on a small chart. `thresholds` is the number of levels, 8."),
        ("groups", "Groups", "Give the rows names and each name is a group with its own estimate, in the theme's chart colors in order of appearance. `DensityLegend` lists the groups under the plot, and the tooltip uses the hovered point's group as its title."),
        ("contours", "Contours on their own", "Leave out `DensityPoints` and the axes to show only where things land, like taps on a screen. More levels with a lower `fill_opacity` give finer bands. Without points there is nothing to hover, so add an `aria_description` that says what the shape shows."),
        ("loading", "Loading state", "Pass `status` as `Status::Loading` while the observations are on their way and the chart pulses a skeleton in their place. Switch to Ready and the marks appear in the same box."),
    ],
    demo_source: include_str!("density_chart.rs"),
    render,
    api: &[
        (
            "DensityChart",
            &[
                ("data", "Signal<Vec<Row>>", "required", "The raw observations, one row each. A row's name is its category."),
                ("x_data_key", "&'static str", "\"x\"", "The key of each row's x value."),
                ("y_data_key", "&'static str", "\"y\"", "The key of each row's y value."),
                ("x_domain", "Option<(f64, f64)>", "None", "The x axis's range, in place of the data's own."),
                ("y_domain", "Option<(f64, f64)>", "None", "The y axis's range, in place of the data's own."),
                ("status", "Signal<Status>", "Ready", "`Status::Loading` draws a skeleton."),
                ("loading_label", "String", "\"\"", "A line of text over the loading skeleton."),
                ("animation_duration", "f64", "900.0", "How long the entrance takes, in milliseconds; 0 skips it."),
                ("aspect_ratio", "&'static str", "\"16 / 10\"", "The chart's shape, unless `style` gives it a height."),
                ("class", "String", "\"\"", "Extra classes for the container."),
                ("style", "String", "\"\"", "Inline style for the container."),
                ("aria_label", "String", "\"\"", "The chart's name for screen readers."),
                ("aria_description", "String", "\"\"", "The takeaway, for screen readers."),
                ("children", "Children", "required", "The grid, the series, the axes and the tooltip."),
            ],
        ),
        (
            "DensityContours",
            &[
                ("bandwidth", "f64", "20.0", "The smoothing radius, in pixels."),
                ("thresholds", "usize", "8", "How many levels the bands step through."),
                ("fill_opacity", "f64", "0.11", "One band's opacity. Bands add up toward the middle."),
                ("stroke_width", "f64", "1.0", "The outlines' width; 0 draws none."),
                ("stroke_opacity", "f64", "0.5", "The outlines' opacity."),
                ("color", "Option<&'static str>", "None", "One color for every group, in place of the theme's in turn."),
            ],
        ),
        (
            "DensityPoints",
            &[
                ("radius", "f64", "2.5", "The dots' radius."),
                ("opacity", "f64", "0.75", "The dots' opacity."),
                ("fade_on_hover", "bool", "true", "Whether the other dots step back while one is hovered."),
                ("inactive_opacity", "f64", "0.25", "How far they fade."),
                ("color", "Option<&'static str>", "None", "One color for every group."),
                ("x_label", "&'static str", "\"x\"", "What the tooltip calls the x value."),
                ("y_label", "&'static str", "\"y\"", "What the tooltip calls the y value."),
            ],
        ),
        (
            "DensityTooltip",
            &[
                ("value_label", "&'static str", "\"Value\"", "What the panel calls the value."),
                ("format_value", "Option<fn(f64) -> String>", "None", "Prints the value, in the panel and in the legend."),
            ],
        ),
        (
            "DensityLegend",
            &[
                ("title", "String", "\"\"", "A word before the entries."),
            ],
        ),
        (
            "DensityGrid, DensityXAxis, DensityYAxis",
            &[
                ("", "", "", "The kit's `Grid`, `XAxis` and `YAxis` under this chart's names; inside it they follow its scales."),
            ],
        ),
    ],
};

demos!(hero, smoothing, groups, contours, loading);

/// The page's sample data: `count` bell-shaped values around `middle`, the same every time for one seed.
fn bell(seed: u32, count: usize, middle: f64, spread: f64) -> Vec<f64> {
    let mut state = seed.wrapping_mul(2_654_435_761).wrapping_add(1);
    (0..count)
        .map(|_| {
            let mut sum = 0.0;
            for _ in 0..4 {
                state = state.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
                sum += f64::from(state >> 8) / 16_777_216.0;
            }
            middle + spread * (sum - 2.0) * 1.7
        })
        .collect()
}

// <hero>
fn hero() -> impl IntoView {
    // bell(seed, count, middle, spread) is this page's sample data: bell-shaped values, the same every time.
    let rows: Vec<Row> = bell(73, 260, 38.0, 14.0).into_iter().zip(bell(74, 260, 240.0, 60.0)).map(|(days, fare)| Row::named("", &[("days", days.max(1.0)), ("fare", fare.max(60.0))])).collect();
    view! {
        <Card class="w-full max-w-2xl">
            <CardHeader>
                <CardTitle>"Density Chart"</CardTitle>
                <CardDescription>"Fare against days booked ahead"</CardDescription>
            </CardHeader>
            <CardContent>
                <DensityChart data=rows x_data_key="days" y_data_key="fare" aria_label="Fare paid against days booked ahead, for 260 bookings">
                    <DensityGrid horizontal=true />
                    <DensityContours />
                    <DensityPoints x_label="Days ahead" y_label="Fare" />
                    <DensityXAxis label="Days booked ahead" />
                    <DensityYAxis />
                    <DensityTooltip />
                </DensityChart>
            </CardContent>
        </Card>
    }
}
// </hero>

// <smoothing>
fn smoothing() -> impl IntoView {
    // bell(seed, count, middle, spread) is this page's sample data: bell-shaped values, the same every time.
    let rows = Signal::stored(bell(73, 260, 38.0, 14.0).into_iter().zip(bell(74, 260, 240.0, 60.0)).map(|(days, fare)| Row::named("", &[("days", days.max(1.0)), ("fare", fare.max(60.0))])).collect::<Vec<Row>>());
    view! {
        <div class="grid w-full max-w-3xl gap-4 sm:grid-cols-2">
            {[("Tight: 10 px, 5 levels", 10.0, 5), ("Broad: 38 px, 12 levels", 38.0, 12)]
                .into_iter()
                .map(|(name, bandwidth, levels)| {
                    view! {
                        <div class="rounded-xl border border-border p-4">
                            <p class="mb-2 text-sm font-medium">{name}</p>
                            <DensityChart data=rows x_data_key="days" y_data_key="fare" aria_label=format!("Fare against days booked ahead. {name}")>
                                <DensityContours bandwidth=bandwidth thresholds=levels />
                                <DensityPoints radius=1.5 opacity=0.5 />
                                <DensityXAxis />
                            </DensityChart>
                        </div>
                    }
                })
                .collect_view()}
        </div>
    }
}
// </smoothing>

// <groups>
fn groups() -> impl IntoView {
    // bell(seed, count, middle, spread) is this page's sample data: bell-shaped values, the same every time.
    let rows: Vec<Row> = [("Economy", 71, 38.0, 14.0, 240.0, 60.0), ("Business", 72, 16.0, 8.0, 610.0, 110.0)]
        .into_iter()
        .flat_map(|(class, seed, days, days_spread, fare, fare_spread)| bell(seed, 160, days, days_spread).into_iter().zip(bell(seed + 9, 160, fare, fare_spread)).map(move |(days, fare)| Row::named(class, &[("days", days.max(1.0)), ("fare", fare.max(60.0))])))
        .collect();
    view! {
        <Card class="w-full max-w-2xl">
            <CardHeader>
                <CardTitle>"Economy and business"</CardTitle>
                <CardDescription>"Two classes, two estimates"</CardDescription>
            </CardHeader>
            <CardContent>
                <DensityChart data=rows x_data_key="days" y_data_key="fare" aria_label="Fare against days booked ahead, for economy and business bookings">
                    <DensityGrid horizontal=true />
                    <DensityContours />
                    <DensityPoints x_label="Days ahead" y_label="Fare" />
                    <DensityXAxis label="Days booked ahead" />
                    <DensityYAxis />
                    <DensityTooltip format_value=|value| format!("{value:.0}") />
                    <DensityLegend />
                </DensityChart>
            </CardContent>
        </Card>
    }
}
// </groups>

// <contours>
fn contours() -> impl IntoView {
    // bell(seed, count, middle, spread) is this page's sample data: bell-shaped values, the same every time.
    let rows: Vec<Row> = bell(75, 220, 50.0, 13.0)
        .into_iter()
        .zip(bell(76, 220, 20.0, 9.0))
        .chain(bell(77, 70, 82.0, 6.0).into_iter().zip(bell(78, 70, 88.0, 5.0)))
        .map(|(x, y)| Row::named("", &[("x", x), ("y", y)]))
        .collect();
    view! {
        <div class="w-full max-w-xs rounded-xl border border-border p-4">
            <p class="mb-2 text-sm font-medium">"Where people tap"</p>
            <DensityChart data=rows aspect_ratio="3 / 4" x_domain=(0.0, 100.0) y_domain=(0.0, 100.0) aria_label="Taps on the home screen" aria_description="Taps gather at the bottom center, around the main button, with a smaller cluster at the top right.">
                <DensityContours thresholds=14 fill_opacity=0.07 stroke_width=0.0 bandwidth=16.0 />
            </DensityChart>
        </div>
    }
}
// </contours>

// <loading>
fn loading() -> impl IntoView {
    let status = RwSignal::new(Status::Loading);
    // bell(seed, count, middle, spread) is this page's sample data: bell-shaped values, the same every time.
    let rows: Vec<Row> = bell(73, 260, 38.0, 14.0).into_iter().zip(bell(74, 260, 240.0, 60.0)).map(|(days, fare)| Row::named("", &[("days", days.max(1.0)), ("fare", fare.max(60.0))])).collect();
    view! {
        <Card class="w-full max-w-2xl">
            <CardHeader>
                <CardTitle>"Bookings"</CardTitle>
                <CardDescription>"Toggle the status"</CardDescription>
                <CardAction>
                    <Button variant=Variant::Outline size=Size::Sm on:click=move |_| status.update(|now| *now = if *now == Status::Loading { Status::Ready } else { Status::Loading })>
                        {move || if status.get() == Status::Loading { "Show data" } else { "Show loading" }}
                    </Button>
                </CardAction>
            </CardHeader>
            <CardContent>
                <DensityChart data=rows x_data_key="days" y_data_key="fare" status=status loading_label="Loading" aria_label="Fare against days booked ahead">
                    <DensityContours />
                    <DensityPoints />
                    <DensityXAxis />
                    <DensityYAxis />
                </DensityChart>
            </CardContent>
        </Card>
    }
}
// </loading>
