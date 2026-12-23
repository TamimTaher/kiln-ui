use crate::site::Doc;
use crate::ui::bar_chart::{BarXAxis, BarYAxis};
use crate::ui::button::{Button, Size, Variant};
use crate::ui::card::{Card, CardAction, CardContent, CardDescription, CardHeader, CardTitle};
use crate::ui::charts::{ChartTooltip, Grid, Row, Status};
use crate::ui::waterfall_chart::{Waterfall, WaterfallChart, with_closing_total};
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "waterfall-chart",
    group: "Comparison",
    title: "Waterfall Chart",
    icon: crate::icons::CHART_COLUMN,
    summary: "Revenue bridges, cash flow and income statements. Pass each step's signed change and the chart keeps the running total, colors gains and losses, and draws totals from zero.",
    intro: "A waterfall chart explains how one number became another. Each row is a step: its name and its signed change. `WaterfallChart` is the kit's plot with a slot per row, and `Waterfall` reads the rows left to right, keeps the running total, hangs each bar from where the last one ended, and draws a row flagged as a total from zero.",
    file: "src/ui/waterfall_chart.rs",
    source: include_str!("../ui/waterfall_chart.rs"),
    depends: &[],
    extra_files: &[
        ("src/ui/charts.rs", include_str!("../ui/charts.rs")),
        ("src/ui/bar_chart.rs", include_str!("../ui/bar_chart.rs")),
        ("src/ui/chart_frame.rs", include_str!("../ui/chart_frame.rs")),
        ("src/ui/chart_plot.rs", include_str!("../ui/chart_plot.rs")),
        ("src/ui/class.rs", include_str!("../ui/class.rs")),
    ],
    crates: &["cargo add leptos --features csr", crate::site::CHART_WEB],
    usage: "use crate::ui::bar_chart::{BarXAxis, BarYAxis};
use crate::ui::charts::{ChartTooltip, Grid, Row};
use crate::ui::waterfall_chart::{Waterfall, WaterfallChart};

// A step is its signed change. A row with `total` set is drawn from zero:
// with a value it resets the running total, without one it shows it.
let rows = vec![
    Row::named(\"Opening\", &[(\"value\", 420.0), (\"total\", 1.0)]),
    Row::named(\"New\", &[(\"value\", 96.0)]),
    Row::named(\"Churn\", &[(\"value\", -61.0)]),
    Row::named(\"Closing\", &[(\"total\", 1.0)]),
];

view! {
    <WaterfallChart data=rows aria_label=\"Recurring revenue bridge\">
        <Grid horizontal=true />
        <Waterfall data_key=\"value\" />
        <BarXAxis />
        <BarYAxis />
        <ChartTooltip />
    </WaterfallChart>
}",
    a11y: "The chart is announced as an image named by `aria_label`; add `aria_description` for the takeaway, since a screen reader can't see the shape of the data. It takes focus, and the arrow keys walk the rows with the tooltip following. With reduced motion the entrance is skipped and scales jump to their new range.",
    keys: &[("Tab", "Moves focus to the chart."), ("ArrowRight", "Moves to the next row. ArrowDown does the same."), ("ArrowLeft", "Moves to the previous row. ArrowUp does the same."), ("Home", "Jumps to the first row in view."), ("End", "Jumps to the last row in view."), ("Escape", "Clears the hovered row and any selection.")],
    demos: &[
        ("totals", "Totals and subtotals", "A row with `total` set is drawn from zero. Give it a value and it resets the running total to that value, which is how a bridge starts from an opening balance. Leave the value out and the bar shows the running total so far, as a subtotal. To flag totals with another field, pass its name as `total_key`."),
        ("labels", "Labels, connectors and a closing total", "Each bar is labeled with its change, and a total with its value; dashed connectors run from the end of one bar to the next. On a dense chart, turn them off with `show_values` and `show_connectors` set to false. If your data has no closing row, `with_closing_total` appends one. `format_value` prints the labels."),
        ("loading", "Loading state", "Pass `status` as `Status::Loading` while the rows are on their way: the marks step aside for the grid's shimmer and `loading_label`, and the chart ignores the pointer. Switch to Ready and the data appears on the same chart."),
    ],
    demo_source: include_str!("waterfall_chart.rs"),
    render,
    api: &[
        (
            "WaterfallChart",
            &[
                ("data", "Signal<Vec<Row>>", "required", "The rows, in x order."),
                ("status", "Signal<Status>", "Ready", "`Status::Loading` turns the marks into a skeleton."),
                ("animation_duration", "f64", "1100.0", "How long the entrance takes, in milliseconds; 0 skips it."),
                ("margin", "Option<Margin>", "None", "Room around the plot. Left out, the axes ask for what they need."),
                ("aspect_ratio", "&'static str", "\"2 / 1\"", "The chart's shape, unless `style` gives it a height."),
                ("y_domains", "Vec<(&'static str, YDomain)>", "[]", "A range per scale id, in place of the automatic one."),
                ("y_domain_tween", "bool", "true", "Whether a scale glides to its new range when the rows change."),
                ("reveal_signature", "Signal<String>", "\"\"", "Change it to play the entrance again."),
                ("loading_label", "String", "\"\"", "A line of text over the loading skeleton."),
                ("active_index", "Option<RwSignal<Option<usize>>>", "None", "The hovered row, to read or to set from outside."),
                ("on_active_index_change", "Option<Callback<Option<usize>>>", "None", "Runs when the hovered row changes."),
                ("aria_label", "String", "\"Chart\"", "The chart's name for screen readers."),
                ("aria_description", "String", "\"\"", "The takeaway, for screen readers."),
                ("class", "String", "\"\"", "Extra classes for the container: size and spacing."),
                ("style", "String", "\"\"", "Inline style for the container. A height replaces the aspect ratio."),
                ("children", "Children", "required", "The marks, axes and tooltip, drawn in the order written."),
            ],
        ),
        (
            "Waterfall",
            &[
                ("data_key", "&'static str", "required", "The key of each step's signed change."),
                ("total_key", "&'static str", "\"total\"", "The key that flags a row as a total: any value but zero."),
                ("label", "String", "\"Change\"", "The change's name in the tooltip."),
                ("positive_fill", "String", "var(--chart-positive)", "The color of a gain."),
                ("negative_fill", "String", "var(--chart-negative, var(--destructive))", "The color of a loss."),
                ("total_fill", "String", "var(--chart-1)", "The color of a total."),
                ("show_connectors", "bool", "true", "Dashed lines from the end of one bar to the next."),
                ("show_values", "bool", "true", "A label on each bar: its change, or a total's value."),
                ("format_value", "Option<fn(f64) -> String>", "None", "Prints a label."),
                ("radius", "f64", "4.0", "The corners' radius."),
                ("faded_opacity", "f64", "0.35", "The other bars' opacity while one is hovered."),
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
            "BarXAxis",
            &[
                ("num_ticks", "Option<usize>", "None", "How many labels to print. Left out, it follows the chart's width."),
                ("labels", "Vec<String>", "[]", "Labels to print in place of the rows' own, one per row."),
                ("format_value", "Option<fn(f64) -> String>", "None", "Prints an x value: a date in milliseconds, or a value on a horizontal chart."),
                ("show_all_labels", "bool", "false", "Prints every row's label, however crowded."),
            ],
        ),
        (
            "BarYAxis",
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

demos!(hero, totals, labels, loading);

// <hero>
fn hero() -> impl IntoView {
    let rows = vec![
        Row::named("Opening", &[("value", 420.0), ("total", 1.0)]),
        Row::named("New", &[("value", 96.0)]),
        Row::named("Expansion", &[("value", 58.0)]),
        Row::named("Contraction", &[("value", -24.0)]),
        Row::named("Churn", &[("value", -61.0)]),
        Row::named("Closing", &[("total", 1.0)]),
    ];
    view! {
        <Card class="w-full max-w-2xl">
            <CardHeader>
                <CardTitle>"Waterfall Chart"</CardTitle>
                <CardDescription>"Recurring revenue, quarter over quarter, in $k"</CardDescription>
            </CardHeader>
            <CardContent>
                <WaterfallChart data=rows aria_label="Recurring revenue bridge for the quarter">
                    <Grid horizontal=true />
                    <Waterfall data_key="value" format_value=|value| format!("${value:.0}k") />
                    <BarXAxis />
                    <BarYAxis />
                    <ChartTooltip />
                </WaterfallChart>
            </CardContent>
        </Card>
    }
}
// </hero>

// <totals>
fn totals() -> impl IntoView {
    let rows = vec![
        Row::named("Revenue", &[("value", 1280.0), ("sum", 1.0)]),
        Row::named("COGS", &[("value", -410.0)]),
        Row::named("Gross", &[("sum", 1.0)]),
        Row::named("R&D", &[("value", -260.0)]),
        Row::named("Sales", &[("value", -310.0)]),
        Row::named("Operating", &[("sum", 1.0)]),
        Row::named("Tax", &[("value", -72.0)]),
        Row::named("Net", &[("sum", 1.0)]),
    ];
    view! {
        <Card class="w-full max-w-2xl">
            <CardHeader>
                <CardTitle>"Income statement"</CardTitle>
                <CardDescription>"Subtotals at gross profit and operating income, in $k"</CardDescription>
            </CardHeader>
            <CardContent>
                <WaterfallChart data=rows aria_label="Income statement from revenue to net income">
                    <Grid horizontal=true />
                    <Waterfall data_key="value" total_key="sum" />
                    <BarXAxis show_all_labels=true />
                    <BarYAxis />
                    <ChartTooltip />
                </WaterfallChart>
            </CardContent>
        </Card>
    }
}
// </totals>

// <labels>
fn labels() -> impl IntoView {
    let rows = with_closing_total(
        vec![
            Row::named("Start", &[("value", 86.0), ("total", 1.0)]),
            Row::named("Sales", &[("value", 64.0)]),
            Row::named("Payroll", &[("value", -38.0)]),
            Row::named("Rent", &[("value", -12.0)]),
            Row::named("Tools", &[("value", -7.0)]),
            Row::named("Refunds", &[("value", -4.0)]),
            Row::named("Interest", &[("value", 2.0)]),
        ],
        "End",
        "total",
    );
    view! {
        <Card class="w-full max-w-2xl">
            <CardHeader>
                <CardTitle>"Cash this month"</CardTitle>
                <CardDescription>"No labels or connectors, and a total added at the end"</CardDescription>
            </CardHeader>
            <CardContent>
                <WaterfallChart data=rows aria_label="Cash movements this month, ending in the closing balance">
                    <Grid horizontal=true />
                    <Waterfall data_key="value" show_values=false show_connectors=false />
                    <BarXAxis />
                    <BarYAxis />
                    <ChartTooltip />
                </WaterfallChart>
            </CardContent>
        </Card>
    }
}
// </labels>

// <loading>
fn loading() -> impl IntoView {
    let status = RwSignal::new(Status::Loading);
    let rows = vec![
        Row::named("Opening", &[("value", 420.0), ("total", 1.0)]),
        Row::named("New", &[("value", 96.0)]),
        Row::named("Expansion", &[("value", 58.0)]),
        Row::named("Contraction", &[("value", -24.0)]),
        Row::named("Churn", &[("value", -61.0)]),
        Row::named("Closing", &[("total", 1.0)]),
    ];
    view! {
        <Card class="w-full max-w-2xl">
            <CardHeader>
                <CardTitle>"Recurring revenue"</CardTitle>
                <CardDescription>"Toggle the status"</CardDescription>
                <CardAction>
                    <Button variant=Variant::Outline size=Size::Sm on:click=move |_| status.update(|now| *now = if *now == Status::Loading { Status::Ready } else { Status::Loading })>
                        {move || if status.get() == Status::Loading { "Show data" } else { "Show loading" }}
                    </Button>
                </CardAction>
            </CardHeader>
            <CardContent>
                <WaterfallChart data=rows status=status loading_label="Loading" aria_label="Recurring revenue bridge">
                    <Grid horizontal=true />
                    <Waterfall data_key="value" />
                    <BarXAxis />
                    <BarYAxis />
                    <ChartTooltip />
                </WaterfallChart>
            </CardContent>
        </Card>
    }
}
// </loading>
