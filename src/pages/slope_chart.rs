use crate::site::Doc;
use crate::ui::button::{Button, Size, Variant};
use crate::ui::card::{Card, CardAction, CardContent, CardDescription, CardHeader, CardTitle};
use crate::ui::charts::{ChartTooltip, Row, Status};
use crate::ui::slope_chart::{Slope, SlopeChart};
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "slope-chart",
    group: "Comparison",
    title: "Slope Chart",
    icon: crate::icons::CHART_COLUMN,
    summary: "Before and after for each category, as one line between two columns. Rises and falls get their own colors, and the end labels push apart rather than overlap.",
    intro: "A slope chart compares two moments and nothing in between: each category is one line from its value in the first column to its value in the second, so the steepness is the change. There is no value axis; the labels at each end of a line carry the values. `SlopeChart` is the kit's frame, `Slope` draws the whole chart, and `ChartTooltip` adds the panel on hover.",
    file: "src/ui/slope_chart.rs",
    source: include_str!("../ui/slope_chart.rs"),
    depends: &[],
    extra_files: &[
        ("src/ui/charts.rs", include_str!("../ui/charts.rs")),
        ("src/ui/chart_frame.rs", include_str!("../ui/chart_frame.rs")),
        ("src/ui/chart_plot.rs", include_str!("../ui/chart_plot.rs")),
        ("src/ui/class.rs", include_str!("../ui/class.rs")),
    ],
    crates: &["cargo add leptos --features csr", crate::site::CHART_WEB],
    usage: "use crate::ui::charts::{ChartTooltip, Row};
use crate::ui::slope_chart::{Slope, SlopeChart};

// One row per line: a name and the two values.
let rows = Row::categories(&[\"Norway\", \"Germany\", \"Japan\"], &[(\"y2025\", &[88.0, 54.0, 38.0]), (\"y2026\", &[91.0, 61.0, 36.0])]);

view! {
    <SlopeChart data=rows aria_label=\"Electric share of new cars, 2025 and 2026\">
        <Slope from=\"y2025\" from_label=\"2025\" to=\"y2026\" to_label=\"2026\" />
        <ChartTooltip />
    </SlopeChart>
}",
    a11y: "The chart is announced as an image named by `aria_label`; add `aria_description` for the takeaway, since a screen reader can't see the shape of the data. Colors alone never carry the meaning here: every value is also printed, in a label or in the tooltip. With reduced motion the entrance is skipped.",
    keys: &[],
    demos: &[
        ("lower", "When lower is better", "Lines that rise use `increase_color` and lines that fall use `decrease_color`; a line that stays level counts as rising. When a drop is the good outcome, as with response times or costs, give `decrease_color` the accent and mute `increase_color`."),
        ("loading", "Loading state", "Pass `status` as `Status::Loading` while the rows are on their way and the chart pulses a skeleton in their place. Switch to Ready and the lines appear on the same chart."),
    ],
    demo_source: include_str!("slope_chart.rs"),
    render,
    api: &[
        (
            "SlopeChart",
            &[
                ("data", "Signal<Vec<Row>>", "[]", "The rows."),
                ("status", "Signal<Status>", "Ready", "`Status::Loading` draws a skeleton."),
                ("loading_label", "String", "\"\"", "A line of text over the loading skeleton."),
                ("animation_duration", "f64", "900.0", "How long the entrance takes, in milliseconds; 0 skips it."),
                ("aspect_ratio", "&'static str", "\"2 / 1\"", "The chart's shape, unless `style` gives it a height."),
                ("hover_index", "Option<RwSignal<Option<usize>>>", "None", "The hovered item, to read or to set from outside."),
                ("on_hover_change", "Option<Callback<Option<usize>>>", "None", "Runs when the hovered item changes."),
                ("class", "String", "\"\"", "Extra classes for the container."),
                ("style", "String", "\"\"", "Inline style for the container."),
                ("aria_label", "String", "\"Chart\"", "The chart's name for screen readers."),
                ("aria_description", "String", "\"\"", "The takeaway, for screen readers."),
                ("children", "Children", "required", "The chart's parts."),
            ],
        ),
        (
            "Slope",
            &[
                ("from", "&'static str", "required", "The key of the first column's value."),
                ("to", "&'static str", "required", "The key of the second column's value."),
                ("from_label", "String", "\"\"", "The first column's heading."),
                ("to_label", "String", "\"\"", "The second column's heading."),
                ("increase_color", "String", "var(--chart-1)", "The color of a line that rises or stays level."),
                ("decrease_color", "String", "var(--chart-negative, var(--destructive))", "The color of a line that falls."),
                ("stroke_width", "f64", "2.0", "The lines' width."),
                ("show_labels", "bool", "true", "The name and value at each end of a line."),
                ("format_value", "Option<fn(f64) -> String>", "None", "Prints a value."),
                ("faded_opacity", "f64", "0.2", "The other lines' opacity while one is hovered."),
            ],
        ),
        (
            "ChartTooltip",
            &[
                ("show_date_pill", "bool", "true", "The hovered row's name in a pill on the x axis."),
                ("show_crosshair", "bool", "true", "The line, or on a bar chart the band, at the hovered row."),
                ("show_dots", "bool", "true", "A dot on each series at the hovered row."),
                ("dot_variant", "DotVariant", "Dot", "Dot fills the dot with the series' color; Ring outlines it."),
                ("dot_size", "f64", "4.0", "The dots' radius."),
                ("indicator_color", "String", "var(--chart-crosshair)", "The crosshair's color."),
                ("indicator_dasharray", "&'static str", "\"\"", "The crosshair's dash pattern."),
                ("indicator_to_point", "bool", "false", "Stops the crosshair at the highest dot instead of the top of the plot."),
                ("content", "Option<Callback<(Row, usize), AnyView>>", "None", "The panel's whole contents, from the hovered row and its index."),
                ("rows", "Option<Callback<Row, Vec<TooltipRow>>>", "None", "The panel's rows, in place of one per series."),
                ("format_value", "Option<fn(f64) -> String>", "None", "Prints a value in the panel."),
                ("date_labels", "Vec<String>", "[]", "The pill's and the panel's title per row, in place of the rows' own."),
                ("pinnable", "bool", "false", "A click pins the panel on the hovered row until the next click."),
                ("animation_duration", "f64", "100.0", "How long the panel takes to glide to the next row, in milliseconds; 0 jumps."),
                ("class", "String", "\"\"", "Extra classes for the panel."),
            ],
        ),
    ],
};

demos!(hero, lower, loading);

// <hero>
fn hero() -> impl IntoView {
    let rows = Row::categories(&["Norway", "Germany", "Japan", "Brazil", "India", "Kenya"], &[
        ("y2025", &[88.0, 54.0, 38.0, 46.0, 29.0, 21.0]),
        ("y2026", &[91.0, 61.0, 36.0, 55.0, 41.0, 20.0]),
    ]);
    view! {
        <Card class="w-full max-w-2xl">
            <CardHeader>
                <CardTitle>"Slope Chart"</CardTitle>
                <CardDescription>"Electric share of new cars, in percent"</CardDescription>
            </CardHeader>
            <CardContent>
                <SlopeChart data=rows aspect_ratio="16 / 10" aria_label="Electric share of new cars by country, 2025 and 2026">
                    <Slope from="y2025" from_label="2025" to="y2026" to_label="2026" format_value=|value| format!("{value:.0}%") />
                    <ChartTooltip />
                </SlopeChart>
            </CardContent>
        </Card>
    }
}
// </hero>

// <lower>
fn lower() -> impl IntoView {
    let rows = Row::categories(&["Checkout", "Search", "Home", "Product", "Account"], &[
        ("before", &[4.2, 3.1, 2.4, 2.9, 1.6]),
        ("after", &[2.1, 1.4, 2.6, 1.7, 1.5]),
    ]);
    view! {
        <Card class="w-full max-w-2xl">
            <CardHeader>
                <CardTitle>"Page load time"</CardTitle>
                <CardDescription>"Before and after the rewrite, in seconds"</CardDescription>
            </CardHeader>
            <CardContent>
                <SlopeChart data=rows aspect_ratio="16 / 10" aria_label="Page load time by page before and after the rewrite">
                    <Slope from="before" from_label="Before" to="after" to_label="After" increase_color="var(--muted-foreground)" decrease_color="var(--chart-1)" format_value=|value| format!("{value:.1}s") />
                    <ChartTooltip />
                </SlopeChart>
            </CardContent>
        </Card>
    }
}
// </lower>

// <loading>
fn loading() -> impl IntoView {
    let status = RwSignal::new(Status::Loading);
    let rows = Row::categories(&["Norway", "Germany", "Japan", "Brazil", "India", "Kenya"], &[
        ("y2025", &[88.0, 54.0, 38.0, 46.0, 29.0, 21.0]),
        ("y2026", &[91.0, 61.0, 36.0, 55.0, 41.0, 20.0]),
    ]);
    view! {
        <Card class="w-full max-w-2xl">
            <CardHeader>
                <CardTitle>"Electric share"</CardTitle>
                <CardDescription>"Toggle the status"</CardDescription>
                <CardAction>
                    <Button variant=Variant::Outline size=Size::Sm on:click=move |_| status.update(|now| *now = if *now == Status::Loading { Status::Ready } else { Status::Loading })>
                        {move || if status.get() == Status::Loading { "Show data" } else { "Show loading" }}
                    </Button>
                </CardAction>
            </CardHeader>
            <CardContent>
                <SlopeChart data=rows status=status loading_label="Loading" aspect_ratio="16 / 10" aria_label="Electric share of new cars">
                    <Slope from="y2025" from_label="2025" to="y2026" to_label="2026" />
                    <ChartTooltip />
                </SlopeChart>
            </CardContent>
        </Card>
    }
}
// </loading>
