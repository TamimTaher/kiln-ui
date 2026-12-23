use crate::site::Doc;
use crate::ui::button::{Button, Size, Variant};
use crate::ui::card::{Card, CardAction, CardContent, CardDescription, CardHeader, CardTitle};
use crate::ui::charts::{Row, Status};
use crate::ui::vector_field_chart::{VectorFieldArrows, VectorFieldChart, VectorFieldGrid, VectorFieldLegend, VectorFieldTooltip, VectorFieldXAxis, VectorFieldYAxis};
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "vector-field-chart",
    group: "Maps",
    title: "Vector Field",
    icon: crate::icons::CHART_COLUMN,
    summary: "Wind, currents or any gradient as one arrow per sample, its length and color set by the magnitude. Pass east and north components, or a direction and a speed.",
    intro: "A vector field draws a direction and a strength at many places at once. Each row is one arrow: its position under `x_data_key` and `y_data_key`, and its vector as `u`, east, and `v`, north. The samples don't need to form a grid. Each arrow is centered on its sample and drawn over the grid; the axes, the tooltip and the legend are optional.",
    file: "src/ui/vector_field_chart.rs",
    source: include_str!("../ui/vector_field_chart.rs"),
    depends: &[],
    extra_files: &[
        ("src/ui/charts.rs", include_str!("../ui/charts.rs")),
        ("src/ui/chart_frame.rs", include_str!("../ui/chart_frame.rs")),
        ("src/ui/chart_plot.rs", include_str!("../ui/chart_plot.rs")),
        ("src/ui/class.rs", include_str!("../ui/class.rs")),
    ],
    crates: &["cargo add leptos --features csr", crate::site::CHART_WEB],
    usage: "use crate::ui::charts::Row;
use crate::ui::vector_field_chart::{VectorFieldArrows, VectorFieldChart, VectorFieldGrid, VectorFieldLegend, VectorFieldTooltip, VectorFieldXAxis, VectorFieldYAxis};

// Each row is one arrow: where it is, and its east and north components.
let rows = vec![Row::named(\"\", &[(\"longitude\", 4.0), (\"latitude\", 52.0), (\"u\", 6.0), (\"v\", -2.0)])];

view! {
    <VectorFieldChart data=rows x_data_key=\"longitude\" y_data_key=\"latitude\" aria_label=\"Wind over the North Sea\">
        <VectorFieldGrid horizontal=true />
        <VectorFieldArrows />
        <VectorFieldXAxis />
        <VectorFieldYAxis />
        <VectorFieldTooltip value_label=\"Speed\" />
        <VectorFieldLegend title=\"Wind speed\" />
    </VectorFieldChart>
}",
    a11y: "The chart is announced as an image named by `aria_label`; add `aria_description` for the takeaway, since a screen reader can't see the shape of the data. Colors alone never carry the meaning: every value is also printed, in a label, a legend or the tooltip. With reduced motion the entrance is skipped.",
    keys: &[],
    demos: &[
        ("length", "Length and color", "An arrow's length follows the square root of its magnitude: the strongest is `max_length` long, 22 px, and one a quarter as strong is half that. Colors step through `colors`, weakest first, and `VectorFieldLegend` names the ranges; `color` paints every arrow the same instead. Lengths are in pixels, not data units, so arrows keep their size on a small screen."),
        ("angles", "Components or angles", "By default `u` and `v` on each row are the east and north components. If your data has a heading and a speed instead, pass `angle_data_key` and `magnitude_data_key`. The angle is where the arrow points, in degrees clockwise from up. Weather data usually gives the direction wind blows from: add 180° to it first, or the arrows point upwind."),
        ("loading", "Loading state", "Pass `status` as `Status::Loading` while the observations are on their way and the chart pulses a skeleton in their place. Switch to Ready and the marks appear in the same box."),
    ],
    demo_source: include_str!("vector_field_chart.rs"),
    render,
    api: &[
        (
            "VectorFieldChart",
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
            "VectorFieldArrows",
            &[
                ("u_data_key", "&'static str", "\"u\"", "The key of each sample's east component."),
                ("v_data_key", "&'static str", "\"v\"", "The key of its north component."),
                ("angle_data_key", "&'static str", "\"\"", "The key of a heading, in degrees clockwise from up, in place of components."),
                ("magnitude_data_key", "&'static str", "\"\"", "The key of the speed that goes with the heading."),
                ("max_length", "f64", "22.0", "The strongest arrow's length, in pixels."),
                ("color", "Option<&'static str>", "None", "One color for every arrow, in place of steps by magnitude."),
                ("colors", "Vec<&'static str>", "four steps", "The colors the arrows step through by magnitude, weakest first."),
                ("stroke_width", "f64", "1.5", "The arrows' width."),
                ("fade_on_hover", "bool", "true", "Whether the other arrows step back while one is hovered."),
                ("inactive_opacity", "f64", "0.3", "Their opacity then."),
            ],
        ),
        (
            "VectorFieldTooltip",
            &[
                ("value_label", "&'static str", "\"Value\"", "What the panel calls the value."),
                ("format_value", "Option<fn(f64) -> String>", "None", "Prints the value, in the panel and in the legend."),
            ],
        ),
        (
            "VectorFieldLegend",
            &[
                ("title", "String", "\"\"", "A word before the entries."),
            ],
        ),
        (
            "VectorFieldGrid, VectorFieldXAxis, VectorFieldYAxis",
            &[
                ("", "", "", "The kit's `Grid`, `XAxis` and `YAxis` under this chart's names; inside it they follow its scales."),
            ],
        ),
    ],
};

demos!(hero, length, angles, loading);

// <hero>
fn hero() -> impl IntoView {
    // A grid of samples: wind swirling around a low at (8, 52).
    let rows: Vec<Row> = (0..12)
        .flat_map(|column| (0..8).map(move |row| (2.0 + column as f64, 48.5 + row as f64)))
        .map(|(longitude, latitude)| {
            let (dx, dy) = (longitude - 8.0, latitude - 52.0);
            let far = (dx * dx + dy * dy).sqrt().max(0.6);
            // Faster near the low, turning counterclockwise around it.
            let speed = 26.0 / (1.0 + far * 0.55);
            Row::named("", &[("longitude", longitude), ("latitude", latitude), ("u", -dy / far * speed), ("v", dx / far * speed)])
        })
        .collect();
    view! {
        <Card class="w-full max-w-2xl">
            <CardHeader>
                <CardTitle>"Vector Field"</CardTitle>
                <CardDescription>"Wind around a low, in knots"</CardDescription>
            </CardHeader>
            <CardContent>
                <VectorFieldChart data=rows x_data_key="longitude" y_data_key="latitude" aria_label="Wind direction and speed around a low over the North Sea">
                    <VectorFieldGrid horizontal=true vertical=true />
                    <VectorFieldArrows />
                    <VectorFieldXAxis format_value=|value| format!("{value:.0}°E") />
                    <VectorFieldYAxis format_value=|value| format!("{value:.0}°N") />
                    <VectorFieldTooltip value_label="Speed" format_value=|value| format!("{value:.0} kn") />
                    <VectorFieldLegend title="Wind speed" />
                </VectorFieldChart>
            </CardContent>
        </Card>
    }
}
// </hero>

// <length>
fn length() -> impl IntoView {
    // A grid of samples: wind swirling around a low at (8, 52).
    let rows: Vec<Row> = (0..12)
        .flat_map(|column| (0..8).map(move |row| (2.0 + column as f64, 48.5 + row as f64)))
        .map(|(longitude, latitude)| {
            let (dx, dy) = (longitude - 8.0, latitude - 52.0);
            let far = (dx * dx + dy * dy).sqrt().max(0.6);
            // Faster near the low, turning counterclockwise around it.
            let speed = 26.0 / (1.0 + far * 0.55);
            Row::named("", &[("longitude", longitude), ("latitude", latitude), ("u", -dy / far * speed), ("v", dx / far * speed)])
        })
        .collect();
    view! {
        <Card class="w-full max-w-2xl">
            <CardHeader>
                <CardTitle>"Wind"</CardTitle>
                <CardDescription>"Longer arrows, in one color"</CardDescription>
            </CardHeader>
            <CardContent>
                <VectorFieldChart data=rows x_data_key="longitude" y_data_key="latitude" aria_label="Wind direction and speed, as arrows of one color">
                    <VectorFieldArrows max_length=30.0 color="var(--foreground)" stroke_width=1.2 />
                    <VectorFieldXAxis />
                    <VectorFieldYAxis />
                    <VectorFieldTooltip value_label="Speed" />
                </VectorFieldChart>
            </CardContent>
        </Card>
    }
}
// </length>

// <angles>
fn angles() -> impl IntoView {
    let rows: Vec<Row> = (0..14)
        .flat_map(|along| (0..5).map(move |across| (along as f64, across as f64)))
        .map(|(x, y)| {
            // The stream runs east, bending with the channel, fastest in the middle.
            let heading = 90.0 + 28.0 * (x / 2.2).sin();
            let knots = 0.6 + 2.4 * (1.0 - ((y - 2.0) / 2.6).powi(2));
            Row::named("", &[("x", x), ("y", y), ("heading", heading), ("knots", knots)])
        })
        .collect();
    view! {
        <Card class="w-full max-w-2xl">
            <CardHeader>
                <CardTitle>"Current"</CardTitle>
                <CardDescription>"From a heading and a speed"</CardDescription>
            </CardHeader>
            <CardContent>
                <VectorFieldChart data=rows aria_label="Current direction and speed along a channel">
                    <VectorFieldGrid horizontal=true />
                    <VectorFieldArrows angle_data_key="heading" magnitude_data_key="knots" />
                    <VectorFieldXAxis label="Kilometers along the channel" />
                    <VectorFieldYAxis />
                    <VectorFieldTooltip value_label="Speed" format_value=|value| format!("{value:.1} kn") />
                    <VectorFieldLegend title="Knots" />
                </VectorFieldChart>
            </CardContent>
        </Card>
    }
}
// </angles>

// <loading>
fn loading() -> impl IntoView {
    let status = RwSignal::new(Status::Loading);
    // A grid of samples: wind swirling around a low at (8, 52).
    let rows: Vec<Row> = (0..12)
        .flat_map(|column| (0..8).map(move |row| (2.0 + column as f64, 48.5 + row as f64)))
        .map(|(longitude, latitude)| {
            let (dx, dy) = (longitude - 8.0, latitude - 52.0);
            let far = (dx * dx + dy * dy).sqrt().max(0.6);
            // Faster near the low, turning counterclockwise around it.
            let speed = 26.0 / (1.0 + far * 0.55);
            Row::named("", &[("longitude", longitude), ("latitude", latitude), ("u", -dy / far * speed), ("v", dx / far * speed)])
        })
        .collect();
    view! {
        <Card class="w-full max-w-2xl">
            <CardHeader>
                <CardTitle>"Wind"</CardTitle>
                <CardDescription>"Toggle the status"</CardDescription>
                <CardAction>
                    <Button variant=Variant::Outline size=Size::Sm on:click=move |_| status.update(|now| *now = if *now == Status::Loading { Status::Ready } else { Status::Loading })>
                        {move || if status.get() == Status::Loading { "Show data" } else { "Show loading" }}
                    </Button>
                </CardAction>
            </CardHeader>
            <CardContent>
                <VectorFieldChart data=rows x_data_key="longitude" y_data_key="latitude" status=status loading_label="Loading" aria_label="Wind direction and speed">
                    <VectorFieldArrows />
                    <VectorFieldXAxis />
                    <VectorFieldYAxis />
                </VectorFieldChart>
            </CardContent>
        </Card>
    }
}
// </loading>
