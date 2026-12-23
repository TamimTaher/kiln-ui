use crate::site::Doc;
use crate::ui::button::{Button, Size, Variant};
use crate::ui::card::{Card, CardAction, CardContent, CardDescription, CardHeader, CardTitle};
use crate::ui::chart_frame::{ChartLegend, ChartLegendHoverProvider, palette};
use crate::ui::charts::{ChartTooltip, Curve, DAY, Grid, Row, Status, XAxis, YAxis, date};
use crate::ui::stream_chart::{Stream, StreamChart, StreamLabels, StreamOffset, StreamOrder};
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "stream-chart",
    group: "Proportion",
    title: "Stream Chart",
    icon: crate::icons::CHART_COLUMN,
    summary: "How a mix shifts over time, as layers around a moving baseline or as shares of 100%. Labels sit inside each layer where it's thickest.",
    intro: "A stream chart is a stacked area chart freed from its flat baseline: the layers flow around a moving center, which keeps each one's thickness easy to follow as the mix changes. One row per date, with a number for each layer. `StreamChart` stacks the layers and handles hover; each `Stream` is one layer, and `StreamLabels` names them. Layers stack by size, the largest in the middle, unless you pass `order` as None.",
    file: "src/ui/stream_chart.rs",
    source: include_str!("../ui/stream_chart.rs"),
    depends: &[],
    extra_files: &[
        ("src/ui/charts.rs", include_str!("../ui/charts.rs")),
        ("src/ui/chart_frame.rs", include_str!("../ui/chart_frame.rs")),
        ("src/ui/chart_plot.rs", include_str!("../ui/chart_plot.rs")),
        ("src/ui/class.rs", include_str!("../ui/class.rs")),
    ],
    crates: &["cargo add leptos --features csr", crate::site::CHART_WEB],
    usage: "use crate::ui::charts::{date, ChartTooltip, Grid, Row, XAxis};
use crate::ui::stream_chart::{Stream, StreamChart, StreamLabels};

// One row per date, with a number for each layer.
let rows = Row::every(date(2026, 1, 5), 7.0 * 86_400_000.0, &[(\"pop\", &[30.0, 34.0, 41.0, 38.0]), (\"rock\", &[18.0, 15.0, 14.0, 19.0])]);

view! {
    <StreamChart data=rows aria_label=\"Listening by genre\">
        <Grid vertical=true />
        <Stream data_key=\"pop\" label=\"Pop\" />
        <Stream data_key=\"rock\" label=\"Rock\" />
        <StreamLabels />
        <XAxis />
        <ChartTooltip />
    </StreamChart>
}",
    a11y: "The chart is announced as an image named by `aria_label`; add `aria_description` for the takeaway, since a screen reader can't see the shape of the data. Colors alone never carry the meaning: every value is also printed, in a label, a legend or the tooltip. With reduced motion the entrance is skipped.",
    keys: &[],
    demos: &[
        ("offset", "Baseline and shares", "`offset` decides where the stack sits. Wiggle, the default, moves the baseline to keep the layers calm; Silhouette centers them on zero; Expand fills every date to 100%; and None is a plain stacked area. Values only line up with an axis on the last two, so draw `YAxis` and the horizontal grid lines for Expand and None and leave them out otherwise."),
        ("order", "Order and curve", "`order` set to InsideOut, the default, puts the largest layers in the middle, which keeps a stream readable. None keeps the order you wrote them in, which is steadier on an Expand chart. `curve` is Smooth by default, which eases past the data points; pick Monotone when the layers should pass through each value."),
        ("legend", "With a legend", "Inside a `ChartLegendHoverProvider`, the chart and a `ChartLegend` share one hovered index: a legend row lights its layer, and hovering a layer lights its row. `on_hover_change` reports the hovered layer's index, or `None` when the pointer leaves."),
        ("loading", "Loading state", "Pass `status` as `Status::Loading` while the observations are on their way and the chart pulses a skeleton in their place. Switch to Ready and the marks appear in the same box."),
    ],
    demo_source: include_str!("stream_chart.rs"),
    render,
    api: &[
        (
            "StreamChart",
            &[
                ("data", "Signal<Vec<Row>>", "required", "One row per date, with a number for each layer."),
                ("offset", "StreamOffset", "Wiggle", "Wiggle, Silhouette, Expand or None."),
                ("order", "StreamOrder", "InsideOut", "InsideOut puts the largest layers in the middle; None keeps the written order."),
                ("curve", "Curve", "Smooth", "Smooth eases past the points; Monotone passes through each value."),
                ("format_value", "Option<fn(f64) -> String>", "None", "Prints a value."),
                ("on_hover_change", "Option<Callback<Option<usize>>>", "None", "Runs with the hovered layer's index, or `None`."),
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
            "Stream",
            &[
                ("data_key", "&'static str", "required", "The key it reads from each row."),
                ("label", "String", "\"\"", "The series' name in the tooltip."),
                ("fill", "Option<String>", "the next theme color", "The layer's color."),
            ],
        ),
        (
            "StreamLabels",
            &[
                ("min_thickness", "f64", "16.0", "The thinnest a layer can be at its thickest point and still get its name, in pixels."),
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

demos!(hero, offset, order, legend, loading);

// <hero>
fn hero() -> impl IntoView {
    let rows: Vec<Row> = (0..36)
        .map(|week| {
            let t = week as f64;
            let wave = |phase: f64, size: f64, pace: f64| (size * (1.0 + (t / pace + phase).sin()) + 4.0).round();
            Row::at(date(2026, 1, 5) + t * 7.0 * DAY, &[("pop", wave(0.0, 22.0, 5.0)), ("hip_hop", wave(1.4, 18.0, 4.0)), ("rock", wave(2.6, 12.0, 6.5)), ("electronic", wave(4.0, 15.0, 3.6)), ("jazz", wave(5.1, 6.0, 7.0))])
        })
        .collect();
    view! {
        <Card class="w-full max-w-2xl">
            <CardHeader>
                <CardTitle>"Stream Chart"</CardTitle>
                <CardDescription>"Hours listened by genre, week by week"</CardDescription>
            </CardHeader>
            <CardContent>
                <StreamChart data=rows aria_label="Hours listened by genre, week by week">
                    <Grid vertical=true />
                    <Stream data_key="pop" label="Pop" />
                    <Stream data_key="hip_hop" label="Hip-hop" />
                    <Stream data_key="rock" label="Rock" />
                    <Stream data_key="electronic" label="Electronic" />
                    <Stream data_key="jazz" label="Jazz" />
                    <StreamLabels />
                    <XAxis />
                    <ChartTooltip />
                </StreamChart>
            </CardContent>
        </Card>
    }
}
// </hero>

// <offset>
fn offset() -> impl IntoView {
    let rows = Signal::stored((0..36)
        .map(|week| {
            let t = week as f64;
            let wave = |phase: f64, size: f64, pace: f64| (size * (1.0 + (t / pace + phase).sin()) + 4.0).round();
            Row::at(date(2026, 1, 5) + t * 7.0 * DAY, &[("pop", wave(0.0, 22.0, 5.0)), ("hip_hop", wave(1.4, 18.0, 4.0)), ("rock", wave(2.6, 12.0, 6.5)), ("electronic", wave(4.0, 15.0, 3.6)), ("jazz", wave(5.1, 6.0, 7.0))])
        })
        .collect::<Vec<Row>>());
    view! {
        <div class="grid w-full max-w-3xl gap-4 sm:grid-cols-2">
            <div class="rounded-xl border border-border p-4">
                <p class="mb-2 text-sm font-medium">"Expand: shares of 100%"</p>
                <StreamChart data=rows offset=StreamOffset::Expand order=StreamOrder::None curve=Curve::Monotone aria_label="Share of listening by genre">
                    <Grid horizontal=true />
                    <Stream data_key="pop" label="Pop" />
                    <Stream data_key="hip_hop" label="Hip-hop" />
                    <Stream data_key="rock" label="Rock" />
                    <Stream data_key="electronic" label="Electronic" />
                    <Stream data_key="jazz" label="Jazz" />
                    <XAxis num_ticks=3 />
                    <YAxis format_value=|share| format!("{:.0}%", share * 100.0) />
                    <ChartTooltip />
                </StreamChart>
            </div>
            <div class="rounded-xl border border-border p-4">
                <p class="mb-2 text-sm font-medium">"Silhouette: centered on zero"</p>
                <StreamChart data=rows offset=StreamOffset::Silhouette aria_label="Hours listened by genre, centered">
                    <Stream data_key="pop" label="Pop" />
                    <Stream data_key="hip_hop" label="Hip-hop" />
                    <Stream data_key="rock" label="Rock" />
                    <Stream data_key="electronic" label="Electronic" />
                    <Stream data_key="jazz" label="Jazz" />
                    <XAxis num_ticks=3 />
                    <ChartTooltip />
                </StreamChart>
            </div>
        </div>
    }
}
// </offset>

// <order>
fn order() -> impl IntoView {
    let rows: Vec<Row> = (0..36)
        .map(|week| {
            let t = week as f64;
            let wave = |phase: f64, size: f64, pace: f64| (size * (1.0 + (t / pace + phase).sin()) + 4.0).round();
            Row::at(date(2026, 1, 5) + t * 7.0 * DAY, &[("pop", wave(0.0, 22.0, 5.0)), ("hip_hop", wave(1.4, 18.0, 4.0)), ("rock", wave(2.6, 12.0, 6.5)), ("electronic", wave(4.0, 15.0, 3.6)), ("jazz", wave(5.1, 6.0, 7.0))])
        })
        .collect();
    view! {
        <Card class="w-full max-w-2xl">
            <CardHeader>
                <CardTitle>"Hours listened"</CardTitle>
                <CardDescription>"A plain stack, in written order, through every value"</CardDescription>
            </CardHeader>
            <CardContent>
                <StreamChart data=rows offset=StreamOffset::None order=StreamOrder::None curve=Curve::Monotone aria_label="Hours listened by genre, stacked from zero">
                    <Grid horizontal=true />
                    <Stream data_key="pop" label="Pop" />
                    <Stream data_key="hip_hop" label="Hip-hop" />
                    <Stream data_key="rock" label="Rock" />
                    <Stream data_key="electronic" label="Electronic" />
                    <Stream data_key="jazz" label="Jazz" />
                    <StreamLabels />
                    <XAxis />
                    <YAxis />
                    <ChartTooltip />
                </StreamChart>
            </CardContent>
        </Card>
    }
}
// </order>

// <legend>
fn legend() -> impl IntoView {
    let rows: Vec<Row> = (0..36)
        .map(|week| {
            let t = week as f64;
            let wave = |phase: f64, size: f64, pace: f64| (size * (1.0 + (t / pace + phase).sin()) + 4.0).round();
            Row::at(date(2026, 1, 5) + t * 7.0 * DAY, &[("pop", wave(0.0, 22.0, 5.0)), ("hip_hop", wave(1.4, 18.0, 4.0)), ("rock", wave(2.6, 12.0, 6.5)), ("electronic", wave(4.0, 15.0, 3.6)), ("jazz", wave(5.1, 6.0, 7.0))])
        })
        .collect();
    view! {
        <ChartLegendHoverProvider>
            <div class="w-full max-w-2xl rounded-xl border border-border p-5">
                <StreamChart data=rows aria_label="Hours listened by genre">
                    <Stream data_key="pop" label="Pop" />
                    <Stream data_key="hip_hop" label="Hip-hop" />
                    <Stream data_key="rock" label="Rock" />
                    <Stream data_key="electronic" label="Electronic" />
                    <Stream data_key="jazz" label="Jazz" />
                    <XAxis />
                    <ChartTooltip />
                </StreamChart>
                <ChartLegend class="mt-3" items=["Pop", "Hip-hop", "Rock", "Electronic", "Jazz"].into_iter().enumerate().map(|(i, name)| (name.to_string(), palette(i))).collect() />
            </div>
        </ChartLegendHoverProvider>
    }
}
// </legend>

// <loading>
fn loading() -> impl IntoView {
    let status = RwSignal::new(Status::Loading);
    let rows: Vec<Row> = (0..36)
        .map(|week| {
            let t = week as f64;
            let wave = |phase: f64, size: f64, pace: f64| (size * (1.0 + (t / pace + phase).sin()) + 4.0).round();
            Row::at(date(2026, 1, 5) + t * 7.0 * DAY, &[("pop", wave(0.0, 22.0, 5.0)), ("hip_hop", wave(1.4, 18.0, 4.0)), ("rock", wave(2.6, 12.0, 6.5)), ("electronic", wave(4.0, 15.0, 3.6)), ("jazz", wave(5.1, 6.0, 7.0))])
        })
        .collect();
    view! {
        <Card class="w-full max-w-2xl">
            <CardHeader>
                <CardTitle>"Hours listened"</CardTitle>
                <CardDescription>"Toggle the status"</CardDescription>
                <CardAction>
                    <Button variant=Variant::Outline size=Size::Sm on:click=move |_| status.update(|now| *now = if *now == Status::Loading { Status::Ready } else { Status::Loading })>
                        {move || if status.get() == Status::Loading { "Show data" } else { "Show loading" }}
                    </Button>
                </CardAction>
            </CardHeader>
            <CardContent>
                <StreamChart data=rows status=status loading_label="Loading" aria_label="Hours listened by genre">
                    <Stream data_key="pop" label="Pop" />
                    <Stream data_key="hip_hop" label="Hip-hop" />
                    <Stream data_key="rock" label="Rock" />
                    <Stream data_key="electronic" label="Electronic" />
                    <Stream data_key="jazz" label="Jazz" />
                    <XAxis />
                </StreamChart>
            </CardContent>
        </Card>
    }
}
// </loading>
