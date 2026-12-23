use crate::site::Doc;
use crate::ui::button::{Button, Size, Variant};
use crate::ui::card::{Card, CardAction, CardContent, CardDescription, CardHeader, CardTitle};
use crate::ui::chart_frame::{ChartLegend, ChartLegendHoverProvider, Datum, palette};
use crate::ui::charts::{ChartTooltip, Status};
use crate::ui::waffle_chart::{WaffleChart, WaffleFill, WaffleShape};
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "waffle-chart",
    group: "Proportion",
    title: "Waffle Chart",
    icon: crate::icons::CHART_COLUMN,
    summary: "Shares as cells you can count, easier to compare than pie slices when the parts are small. Give it a total and the leftover cells become a progress track.",
    intro: "A waffle chart is a part-to-whole chart made of squares: 100 of them by default, so each is one percent, and you can count a share instead of judging an angle. Each item has a label and a value, filled in the order you list them. `WaffleChart` draws the whole grid from the data; its only child is an optional `ChartTooltip`, and a legend, if you want one, goes beside it.",
    file: "src/ui/waffle_chart.rs",
    source: include_str!("../ui/waffle_chart.rs"),
    depends: &[],
    extra_files: &[
        ("src/ui/charts.rs", include_str!("../ui/charts.rs")),
        ("src/ui/chart_frame.rs", include_str!("../ui/chart_frame.rs")),
        ("src/ui/chart_plot.rs", include_str!("../ui/chart_plot.rs")),
        ("src/ui/class.rs", include_str!("../ui/class.rs")),
    ],
    crates: &["cargo add leptos --features csr", crate::site::CHART_WEB],
    usage: "use crate::ui::chart_frame::Datum;
use crate::ui::charts::ChartTooltip;
use crate::ui::waffle_chart::WaffleChart;

let data = vec![Datum::new(\"Wind\", 38.0), Datum::new(\"Solar\", 24.0), Datum::new(\"Hydro\", 19.0)];

view! {
    <WaffleChart data=data class=\"max-w-xs\" aria_label=\"Electricity by source\">
        <ChartTooltip />
    </WaffleChart>
}",
    a11y: "The chart is announced as an image named by `aria_label`; add `aria_description` for the takeaway, since a screen reader can't see the shape of the data. Colors alone never carry the meaning: every value is also printed, in a label, a legend or the tooltip. With reduced motion the entrance is skipped.",
    keys: &[],
    demos: &[
        ("total", "Progress against a total", "Set `total` above the sum of your values and the cells past the sum stay empty, as a muted track; a total below the sum is ignored. With 4,260 seats sold of 6,000, 71% of the cells fill. `shape` set to Circle draws dots instead of rounded squares."),
        ("grid", "Grid size and fill order", "`columns` and `rows` set the grid, 10 by 10 by default, so each cell is the total divided by their product. `fill` set to Columns fills top to bottom, column by column, and each category reads as a band from left to right. Values round to whole cells, and the rounding keeps the total right. A category smaller than half a cell can end up with none, so make the grid fine enough for your smallest one."),
        ("legend", "With a legend", "Inside a `ChartLegendHoverProvider`, the chart and a `ChartLegend` share one hovered index: hovering a category in either one lights it in the other. `on_hover_change` reports the same index if you want it elsewhere."),
        ("loading", "Loading state", "Pass `status` as `Status::Loading` while the values are on their way and the grid's place pulses a few blocks. Switch to Ready and the cells appear in the same box."),
    ],
    demo_source: include_str!("waffle_chart.rs"),
    render,
    api: &[
        (
            "WaffleChart",
            &[
                ("data", "Signal<Vec<Datum>>", "required", "The categories: a label and a value each, filled in order."),
                ("total", "Option<f64>", "None", "What every cell together stands for. Above the values' sum, the cells past the sum stay empty."),
                ("columns", "usize", "10", "How many cells across."),
                ("rows", "usize", "10", "How many cells down."),
                ("gap", "f64", "3.0", "Pixels between cells."),
                ("shape", "WaffleShape", "Square", "Square, or Circle."),
                ("radius", "f64", "3.0", "A square cell's corner radius."),
                ("fill", "WaffleFill", "Rows", "Rows fills left to right, row by row; Columns top to bottom, column by column."),
                ("colors", "Vec<&'static str>", "[]", "A color per category, in place of the theme's."),
                ("format_value", "Option<fn(f64) -> String>", "None", "Prints a value."),
                ("value_label", "&'static str", "\"Value\"", "What the tooltip calls the value."),
                ("hovered_index", "Option<RwSignal<Option<usize>>>", "None", "The hovered item, to read, to set, or to share with a legend."),
                ("on_hover_change", "Option<Callback<Option<usize>>>", "None", "Runs when the hovered item changes."),
                ("status", "Signal<Status>", "Ready", "`Status::Loading` draws a skeleton."),
                ("loading_label", "String", "\"\"", "A line of text over the loading skeleton."),
                ("animation_duration", "f64", "900.0", "How long the entrance takes, in milliseconds; 0 skips it."),
                ("aspect_ratio", "&'static str", "the grid's own", "The chart's shape. Left out, it follows the grid: square for 10 by 10."),
                ("class", "String", "\"\"", "Extra classes for the container: its size."),
                ("style", "String", "\"\"", "Inline style for the container."),
                ("aria_label", "String", "the chart's kind", "The chart's name for screen readers."),
                ("aria_description", "String", "\"\"", "The takeaway, for screen readers."),
                ("children", "Option<Children>", "None", "A `ChartTooltip`."),
            ],
        ),
        (
            "ChartLegend",
            &[
                ("items", "Vec<(String, String)>", "required", "Each row's label and color, in the chart's order."),
                ("values", "Vec<String>", "[]", "A value to print after each label."),
                ("vertical", "bool", "false", "One row per line instead of a wrapping row."),
                ("class", "String", "\"\"", "Extra classes for the list."),
            ],
        ),
        (
            "ChartLegendHoverProvider",
            &[
                ("hover", "Option<RwSignal<Option<usize>>>", "None", "The shared index, to read or set it yourself."),
                ("children", "Children", "required", "The chart and its legend."),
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

demos!(hero, total, grid, legend, loading);

// <hero>
fn hero() -> impl IntoView {
    let data = vec![Datum::new("Wind", 38.0), Datum::new("Solar", 24.0), Datum::new("Hydro", 19.0), Datum::new("Gas", 14.0), Datum::new("Other", 5.0)];
    view! {
        <ChartLegendHoverProvider>
            <div class="flex w-full max-w-md items-center gap-6 rounded-xl border border-border p-5">
                <WaffleChart data=data class="w-48 shrink-0" value_label="Share" format_value=|value| format!("{value:.0}%") aria_label="Electricity generated by source">
                    <ChartTooltip />
                </WaffleChart>
                <ChartLegend vertical=true class="flex-1" items=["Wind", "Solar", "Hydro", "Gas", "Other"].into_iter().enumerate().map(|(i, name)| (name.to_string(), palette(i))).collect() values=vec!["38%".to_string(), "24%".to_string(), "19%".to_string(), "14%".to_string(), "5%".to_string()] />
            </div>
        </ChartLegendHoverProvider>
    }
}
// </hero>

// <total>
fn total() -> impl IntoView {
    let data = vec![Datum::new("Standard", 3120.0), Datum::new("Premium", 1140.0)];
    view! {
        <Card class="w-full max-w-sm">
            <CardHeader>
                <CardTitle>"Seats sold"</CardTitle>
                <CardDescription>"4,260 of 6,000"</CardDescription>
            </CardHeader>
            <CardContent>
                <WaffleChart data=data total=6000.0 shape=WaffleShape::Circle value_label="Seats" class="mx-auto max-w-56" aria_label="4,260 of 6,000 seats sold">
                    <ChartTooltip />
                </WaffleChart>
            </CardContent>
        </Card>
    }
}
// </total>

// <grid>
fn grid() -> impl IntoView {
    let data = vec![Datum::new("Wind", 38.0), Datum::new("Solar", 24.0), Datum::new("Hydro", 19.0), Datum::new("Gas", 14.0), Datum::new("Other", 5.0)];
    view! {
        <Card class="w-full max-w-2xl">
            <CardHeader>
                <CardTitle>"Electricity by source"</CardTitle>
                <CardDescription>"Twenty by five, filled by columns"</CardDescription>
            </CardHeader>
            <CardContent>
                <WaffleChart data=data columns=20 rows=5 fill=WaffleFill::Columns gap=2.0 value_label="Share" aria_label="Electricity generated by source, as bands">
                    <ChartTooltip />
                </WaffleChart>
            </CardContent>
        </Card>
    }
}
// </grid>

// <legend>
fn legend() -> impl IntoView {
    let data = vec![Datum::new("Wind", 38.0), Datum::new("Solar", 24.0), Datum::new("Hydro", 19.0), Datum::new("Gas", 14.0), Datum::new("Other", 5.0)];
    view! {
        <ChartLegendHoverProvider>
            <div class="w-full max-w-sm rounded-xl border border-border p-5">
                <WaffleChart data=data rows=6 columns=14 gap=2.0 aria_label="Electricity generated by source" />
                <ChartLegend class="mt-4" items=["Wind", "Solar", "Hydro", "Gas", "Other"].into_iter().enumerate().map(|(i, name)| (name.to_string(), palette(i))).collect() />
            </div>
        </ChartLegendHoverProvider>
    }
}
// </legend>

// <loading>
fn loading() -> impl IntoView {
    let status = RwSignal::new(Status::Loading);
    let data = vec![Datum::new("Wind", 38.0), Datum::new("Solar", 24.0), Datum::new("Hydro", 19.0), Datum::new("Gas", 14.0), Datum::new("Other", 5.0)];
    view! {
        <Card class="w-full max-w-sm">
            <CardHeader>
                <CardTitle>"Electricity by source"</CardTitle>
                <CardDescription>"Toggle the status"</CardDescription>
                <CardAction>
                    <Button variant=Variant::Outline size=Size::Sm on:click=move |_| status.update(|now| *now = if *now == Status::Loading { Status::Ready } else { Status::Loading })>
                        {move || if status.get() == Status::Loading { "Show data" } else { "Show loading" }}
                    </Button>
                </CardAction>
            </CardHeader>
            <CardContent>
                <WaffleChart data=data status=status loading_label="Loading" class="mx-auto max-w-56" aria_label="Electricity generated by source" />
            </CardContent>
        </Card>
    }
}
// </loading>
