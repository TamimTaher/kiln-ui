use crate::site::Doc;
use crate::ui::button::{Button, Size, Variant};
use crate::ui::card::{Card, CardAction, CardContent, CardDescription, CardHeader, CardTitle};
use crate::ui::chart_frame::{ChartLegend, ChartLegendHoverProvider, palette};
use crate::ui::charts::{ChartTooltip, Grid, Row, Status, XAxis, YAxis};
use crate::ui::marimekko_chart::{MarimekkoChart, MarimekkoLabels, MarimekkoSegment};
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "marimekko-chart",
    group: "Proportion",
    title: "Marimekko Chart",
    icon: crate::icons::CHART_COLUMN,
    summary: "Market size and mix in one chart, each column as wide as its total and split into its parts. Hovering a segment lights that series in every column.",
    intro: "A Marimekko chart is a stacked bar chart whose bars have widths: a column is as wide as its total, so the area of each segment is its real size. Give each row a name and a number per series. Each `MarimekkoSegment` reads one series, and the chart works out the widths and the shares. Segments stack in the order you write them, the first at the bottom.",
    file: "src/ui/marimekko_chart.rs",
    source: include_str!("../ui/marimekko_chart.rs"),
    depends: &[],
    extra_files: &[
        ("src/ui/charts.rs", include_str!("../ui/charts.rs")),
        ("src/ui/chart_frame.rs", include_str!("../ui/chart_frame.rs")),
        ("src/ui/chart_plot.rs", include_str!("../ui/chart_plot.rs")),
        ("src/ui/class.rs", include_str!("../ui/class.rs")),
    ],
    crates: &["cargo add leptos --features csr", crate::site::CHART_WEB],
    usage: "use crate::ui::charts::{ChartTooltip, Grid, Row, XAxis, YAxis};
use crate::ui::marimekko_chart::{MarimekkoChart, MarimekkoLabels, MarimekkoSegment};

let rows = Row::categories(&[\"North America\", \"Europe\"], &[(\"self_serve\", &[420.0, 310.0]), (\"sales_led\", &[380.0, 190.0])]);

view! {
    <MarimekkoChart data=rows aria_label=\"Revenue by region and channel\">
        <Grid horizontal=true />
        <MarimekkoSegment data_key=\"self_serve\" label=\"Self-serve\" />
        <MarimekkoSegment data_key=\"sales_led\" label=\"Sales-led\" />
        <MarimekkoLabels show_values=true />
        <XAxis />
        <YAxis format_value=|value| format!(\"{value:.0}%\") />
        <ChartTooltip />
    </MarimekkoChart>
}",
    a11y: "The chart is announced as an image named by `aria_label`; add `aria_description` for the takeaway, since a screen reader can't see the shape of the data. Colors alone never carry the meaning: every value is also printed, in a label, a legend or the tooltip. With reduced motion the entrance is skipped.",
    keys: &[],
    demos: &[
        ("labels", "Labels and axes", "`MarimekkoLabels` writes each segment's share of its column inside it, once the segment is at least 34 by 22 px. `show_values` adds the value below the share where there is room for a second line. `XAxis` names each column with its share of the total underneath, and drops a name that doesn't fit its column. `YAxis` marks 0 to 100%."),
        ("legend", "With a legend", "Inside a `ChartLegendHoverProvider`, the chart and a `ChartLegend` listing the series in the same order share one hovered index: hovering a channel in either one lights it in every region. `on_hover_change` reports that index too."),
        ("loading", "Loading state", "Pass `status` as `Status::Loading` while the observations are on their way and the chart pulses a skeleton in their place. Switch to Ready and the marks appear in the same box."),
    ],
    demo_source: include_str!("marimekko_chart.rs"),
    render,
    api: &[
        (
            "MarimekkoChart",
            &[
                ("data", "Signal<Vec<Row>>", "required", "One row per column: its name and a number per series."),
                ("gap", "f64", "3.0", "Pixels between columns, and between a column's segments."),
                ("radius", "f64", "3.0", "The segments' corner radius."),
                ("format_value", "Option<fn(f64) -> String>", "None", "Prints a value."),
                ("on_hover_change", "Option<Callback<Option<usize>>>", "None", "Runs with the hovered segment's series index, or `None`."),
                ("status", "Signal<Status>", "Ready", "`Status::Loading` draws a skeleton."),
                ("loading_label", "String", "\"\"", "A line of text over the loading skeleton."),
                ("animation_duration", "f64", "900.0", "How long the entrance takes, in milliseconds; 0 skips it."),
                ("aspect_ratio", "&'static str", "\"2 / 1\"", "The chart's shape, unless `style` gives it a height."),
                ("class", "String", "\"\"", "Extra classes for the container."),
                ("style", "String", "\"\"", "Inline style for the container."),
                ("aria_label", "String", "\"\"", "The chart's name for screen readers."),
                ("aria_description", "String", "\"\"", "The takeaway, for screen readers."),
                ("children", "Children", "required", "The grid, the series, the axes and the tooltip."),
            ],
        ),
        (
            "MarimekkoSegment",
            &[
                ("data_key", "&'static str", "required", "The key it reads from each row."),
                ("label", "String", "\"\"", "The series' name in the tooltip."),
                ("fill", "Option<String>", "the next theme color", "The segment's color."),
            ],
        ),
        (
            "MarimekkoLabels",
            &[
                ("show_values", "bool", "false", "Adds the value under the share where there is room for a second line."),
            ],
        ),
        (
            "Grid",
            &[
                ("horizontal", "bool", "false", "Lines across the plot, one per value tick."),
                ("vertical", "bool", "false", "Lines down the plot, one per x tick."),
                ("num_ticks_rows", "usize", "5", "About how many value lines to draw."),
                ("num_ticks_columns", "usize", "6", "About how many x lines to draw."),
                ("row_tick_values", "Vec<f64>", "[]", "The exact values to draw lines at."),
                ("stroke", "String", "var(--chart-grid, var(--border))", "The lines' color."),
                ("stroke_opacity", "f64", "1.0", "The lines' opacity."),
                ("stroke_width", "f64", "1.0", "The lines' width."),
                ("stroke_dasharray", "&'static str", "\"4 4\"", "The lines' dash pattern."),
                ("highlight_row_values", "Vec<f64>", "[]", "Values whose line is drawn heavier, such as 0."),
                ("highlight_row_stroke", "String", "var(--muted-foreground)", "The heavier lines' color."),
                ("fade_horizontal", "bool", "false", "Fades the lines out toward the left and right edges."),
                ("shimmer", "bool", "true", "A light that runs along the lines while the chart loads."),
            ],
        ),
        (
            "XAxis",
            &[
                ("num_ticks", "Option<usize>", "None", "How many labels to print. Left out, it follows the chart's width."),
                ("labels", "Vec<String>", "[]", "Labels to print in place of the rows' own, one per row."),
                ("format_value", "Option<fn(f64) -> String>", "None", "Prints an x value: a date in milliseconds, or a value on a horizontal chart."),
                ("show_all_labels", "bool", "false", "Prints every row's label, however crowded."),
            ],
        ),
        (
            "YAxis",
            &[
                ("y_axis_id", "&'static str", "\"left\"", "The scale it labels. Series with the same `y_axis_id` use it."),
                ("orientation", "AxisSide", "Left", "Which side of the plot it sits on: Left or Right."),
                ("num_ticks", "usize", "5", "About how many labels to print."),
                ("format_large_numbers", "bool", "true", "Shortens thousands and millions to 1.2K and 3.4M."),
                ("format_value", "Option<fn(f64) -> String>", "None", "Prints a value."),
                ("width", "f64", "34.0", "Room for the labels, in pixels."),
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

demos!(hero, labels, legend, loading);

// <hero>
fn hero() -> impl IntoView {
    let rows = Row::categories(&["North America", "Europe", "Asia Pacific", "Latin America"], &[
        ("self_serve", &[420.0, 310.0, 180.0, 60.0]),
        ("sales_led", &[380.0, 190.0, 240.0, 40.0]),
        ("partners", &[90.0, 120.0, 160.0, 30.0]),
    ]);
    view! {
        <Card class="w-full max-w-2xl">
            <CardHeader>
                <CardTitle>"Marimekko Chart"</CardTitle>
                <CardDescription>"Revenue by region and channel, in $k"</CardDescription>
            </CardHeader>
            <CardContent>
                <MarimekkoChart data=rows format_value=|value| format!("${value:.0}k") aria_label="Revenue by region, split by sales channel">
                    <Grid horizontal=true />
                    <MarimekkoSegment data_key="self_serve" label="Self-serve" />
                    <MarimekkoSegment data_key="sales_led" label="Sales-led" />
                    <MarimekkoSegment data_key="partners" label="Partners" />
                    <MarimekkoLabels />
                    <XAxis />
                    <YAxis format_value=|value| format!("{value:.0}%") />
                    <ChartTooltip />
                </MarimekkoChart>
            </CardContent>
        </Card>
    }
}
// </hero>

// <labels>
fn labels() -> impl IntoView {
    let rows = Row::categories(&["North America", "Europe", "Asia Pacific", "Latin America"], &[
        ("self_serve", &[420.0, 310.0, 180.0, 60.0]),
        ("sales_led", &[380.0, 190.0, 240.0, 40.0]),
        ("partners", &[90.0, 120.0, 160.0, 30.0]),
    ]);
    view! {
        <Card class="w-full max-w-2xl">
            <CardHeader>
                <CardTitle>"Revenue"</CardTitle>
                <CardDescription>"Shares and values in the segments"</CardDescription>
            </CardHeader>
            <CardContent>
                <MarimekkoChart data=rows gap=4.0 radius=5.0 format_value=|value| format!("${value:.0}k") aria_label="Revenue by region and channel, with values">
                    <MarimekkoSegment data_key="self_serve" label="Self-serve" />
                    <MarimekkoSegment data_key="sales_led" label="Sales-led" />
                    <MarimekkoSegment data_key="partners" label="Partners" />
                    <MarimekkoLabels show_values=true />
                    <XAxis />
                    <ChartTooltip />
                </MarimekkoChart>
            </CardContent>
        </Card>
    }
}
// </labels>

// <legend>
fn legend() -> impl IntoView {
    let rows = Row::categories(&["North America", "Europe", "Asia Pacific", "Latin America"], &[
        ("self_serve", &[420.0, 310.0, 180.0, 60.0]),
        ("sales_led", &[380.0, 190.0, 240.0, 40.0]),
        ("partners", &[90.0, 120.0, 160.0, 30.0]),
    ]);
    view! {
        <ChartLegendHoverProvider>
            <div class="w-full max-w-2xl rounded-xl border border-border p-5">
                <MarimekkoChart data=rows aria_label="Revenue by region and channel">
                    <Grid horizontal=true />
                    <MarimekkoSegment data_key="self_serve" label="Self-serve" />
                    <MarimekkoSegment data_key="sales_led" label="Sales-led" />
                    <MarimekkoSegment data_key="partners" label="Partners" />
                    <XAxis />
                    <YAxis format_value=|value| format!("{value:.0}%") />
                    <ChartTooltip />
                </MarimekkoChart>
                <ChartLegend class="mt-3" items=["Self-serve", "Sales-led", "Partners"].into_iter().enumerate().map(|(i, name)| (name.to_string(), palette(i))).collect() />
            </div>
        </ChartLegendHoverProvider>
    }
}
// </legend>

// <loading>
fn loading() -> impl IntoView {
    let status = RwSignal::new(Status::Loading);
    let rows = Row::categories(&["North America", "Europe", "Asia Pacific", "Latin America"], &[
        ("self_serve", &[420.0, 310.0, 180.0, 60.0]),
        ("sales_led", &[380.0, 190.0, 240.0, 40.0]),
        ("partners", &[90.0, 120.0, 160.0, 30.0]),
    ]);
    view! {
        <Card class="w-full max-w-2xl">
            <CardHeader>
                <CardTitle>"Revenue"</CardTitle>
                <CardDescription>"Toggle the status"</CardDescription>
                <CardAction>
                    <Button variant=Variant::Outline size=Size::Sm on:click=move |_| status.update(|now| *now = if *now == Status::Loading { Status::Ready } else { Status::Loading })>
                        {move || if status.get() == Status::Loading { "Show data" } else { "Show loading" }}
                    </Button>
                </CardAction>
            </CardHeader>
            <CardContent>
                <MarimekkoChart data=rows status=status loading_label="Loading" aria_label="Revenue by region and channel">
                    <MarimekkoSegment data_key="self_serve" label="Self-serve" />
                    <MarimekkoSegment data_key="sales_led" label="Sales-led" />
                    <MarimekkoSegment data_key="partners" label="Partners" />
                    <XAxis />
                </MarimekkoChart>
            </CardContent>
        </Card>
    }
}
// </loading>
