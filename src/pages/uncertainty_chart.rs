use crate::site::Doc;
use crate::ui::bar_chart::{BarXAxis, BarYAxis};
use crate::ui::button::{Button, Size, Variant};
use crate::ui::card::{Card, CardAction, CardContent, CardDescription, CardHeader, CardTitle};
use crate::ui::charts::{ChartTooltip, DAY, Grid, Orientation, Row, Status, XAxis, YAxis, date};
use crate::ui::uncertainty_chart::{ErrorBar, ErrorBarChart, Ribbon, RibbonChart, RibbonLine};
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "uncertainty-chart",
    group: "Comparison",
    title: "Uncertainty Chart",
    icon: crate::icons::CHART_COLUMN,
    summary: "Error bars for estimates with their confidence intervals, and ribbons for percentile bands or a forecast over time. You compute the bounds and the chart draws them.",
    intro: "An estimate without its interval reads as a fact. Two charts share this page. `ErrorBarChart` puts an interval on each category: `ErrorBar` draws the range from `low_key` to `high_key`, a cap on each end and a dot on the estimate, and `reference` adds a dashed line at one value, such as the control. `RibbonChart`, for ranges over time, is the kit's plot on a date axis with `Ribbon` bands and `RibbonLine`s.",
    file: "src/ui/uncertainty_chart.rs",
    source: include_str!("../ui/uncertainty_chart.rs"),
    depends: &[],
    extra_files: &[
        ("src/ui/charts.rs", include_str!("../ui/charts.rs")),
        ("src/ui/chart_layers.rs", include_str!("../ui/chart_layers.rs")),
        ("src/ui/line_chart.rs", include_str!("../ui/line_chart.rs")),
        ("src/ui/bar_chart.rs", include_str!("../ui/bar_chart.rs")),
        ("src/ui/chart_frame.rs", include_str!("../ui/chart_frame.rs")),
        ("src/ui/chart_plot.rs", include_str!("../ui/chart_plot.rs")),
        ("src/ui/class.rs", include_str!("../ui/class.rs")),
    ],
    crates: &["cargo add leptos --features csr", crate::site::CHART_WEB],
    usage: "use crate::ui::bar_chart::{BarXAxis, BarYAxis};
use crate::ui::charts::{ChartTooltip, Grid, Row};
use crate::ui::uncertainty_chart::{ErrorBar, ErrorBarChart};

// Each row has an estimate and the interval's two bounds.
let rows = vec![
    Row::named(\"Control\", &[(\"rate\", 4.1), (\"low\", 3.6), (\"high\", 4.6)]),
    Row::named(\"Short form\", &[(\"rate\", 4.9), (\"low\", 4.3), (\"high\", 5.5)]),
];

view! {
    <ErrorBarChart data=rows reference=4.1 aria_label=\"Conversion rate by variant with 95% intervals\">
        <Grid horizontal=true />
        <ErrorBar data_key=\"rate\" low_key=\"low\" high_key=\"high\" />
        <BarXAxis />
        <BarYAxis />
        <ChartTooltip />
    </ErrorBarChart>
}",
    a11y: "The chart is announced as an image named by `aria_label`; add `aria_description` for the takeaway, since a screen reader can't see the shape of the data. It takes focus, and the arrow keys walk the rows with the tooltip following. With reduced motion the entrance is skipped and scales jump to their new range.",
    keys: &[("Tab", "Moves focus to the chart."), ("ArrowRight", "Moves to the next row. ArrowDown does the same."), ("ArrowLeft", "Moves to the previous row. ArrowUp does the same."), ("Home", "Jumps to the first row in view."), ("End", "Jumps to the last row in view."), ("Escape", "Clears the hovered row and any selection.")],
    demos: &[
        ("forest", "Forest plots", "With `orientation` set to Horizontal the intervals run left to right and the categories go down the side, the usual layout for a forest plot. Set `reference` to 0 to draw the line of no effect, and give `BarYAxis` the `width` long labels need."),
        ("ribbons", "Ribbons over time", "`RibbonChart` takes rows with dates and uses `XAxis` and `YAxis`. Each `Ribbon` fills the space between `low_key` and `high_key`, and each `RibbonLine` draws a line through `data_key`. Ribbons draw in the order you write them: put the widest first with the lowest `fill_opacity`, so nested bands read from the outside in."),
        ("forecast", "Forecasts", "A line or a ribbon skips the rows where its fields are missing, so the actuals can stop where the forecast starts. Give the forecast's first row the last actual value, with both bounds equal to it, and the intervals fan out from there. Mark the forecast with `stroke_dasharray` on its `RibbonLine`."),
        ("loading", "Loading state", "Pass `status` as `Status::Loading` while the rows are on their way: the marks step aside for the grid's shimmer and `loading_label`, and the chart ignores the pointer. Switch to Ready and the data appears on the same chart."),
    ],
    demo_source: include_str!("uncertainty_chart.rs"),
    render,
    api: &[
        (
            "ErrorBarChart",
            &[
                ("data", "Signal<Vec<Row>>", "required", "The rows, one per category."),
                ("orientation", "Orientation", "Vertical", "Horizontal lays the intervals left to right, for a forest plot."),
                ("reference", "Option<f64>", "None", "A value to draw a dashed line at, such as the control or zero."),
                ("status", "Signal<Status>", "Ready", "`Status::Loading` draws a skeleton."),
                ("loading_label", "String", "\"\"", "A line of text over the loading skeleton."),
                ("animation_duration", "f64", "1100.0", "How long the entrance takes, in milliseconds; 0 skips it."),
                ("margin", "Option<Margin>", "None", "Room around the plot. Left out, the axes ask for what they need."),
                ("aspect_ratio", "&'static str", "\"2 / 1\"", "The chart's shape, unless `style` gives it a height."),
                ("class", "String", "\"\"", "Extra classes for the container."),
                ("style", "String", "\"\"", "Inline style for the container."),
                ("aria_label", "String", "\"Chart\"", "The chart's name for screen readers."),
                ("aria_description", "String", "\"\"", "The takeaway, for screen readers."),
                ("children", "Children", "required", "The marks, axes and tooltip."),
            ],
        ),
        (
            "ErrorBar",
            &[
                ("data_key", "&'static str", "required", "The key of the estimate."),
                ("low_key", "&'static str", "required", "The key of the interval's lower bound."),
                ("high_key", "&'static str", "required", "The key of the interval's upper bound."),
                ("label", "String", "\"Estimate\"", "The estimate's name in the tooltip."),
                ("interval_label", "&'static str", "\"95% interval\"", "What the tooltip calls the bounds."),
                ("color", "String", "var(--chart-1)", "The interval's and the dot's color."),
                ("show_caps", "bool", "true", "A cap on each end of the interval."),
                ("cap_width", "f64", "10.0", "The caps' width, in pixels."),
                ("stroke_width", "f64", "2.0", "The interval's width."),
                ("radius", "f64", "5.0", "The dot's radius."),
                ("faded_opacity", "f64", "0.3", "The other intervals' opacity while one is hovered."),
            ],
        ),
        (
            "RibbonChart",
            &[
                ("data", "Signal<Vec<Row>>", "required", "The rows, in x order."),
                ("status", "Signal<Status>", "Ready", "`Status::Loading` turns the marks into a skeleton."),
                ("animation_duration", "f64", "1100.0", "How long the entrance takes, in milliseconds; 0 skips it."),
                ("margin", "Option<Margin>", "None", "Room around the plot. Left out, the axes ask for what they need."),
                ("aspect_ratio", "&'static str", "\"2 / 1\"", "The chart's shape, unless `style` gives it a height."),
                ("x_domain", "Signal<Option<(f64, f64)>>", "None", "The x range to plot, in place of the rows' own."),
                ("y_domains", "Vec<(&'static str, YDomain)>", "[]", "A range per scale id, in place of the automatic one."),
                ("y_domain_tween", "bool", "true", "Whether a scale glides to its new range when the rows change."),
                ("reveal_signature", "Signal<String>", "\"\"", "Change it to play the entrance again."),
                ("loading_label", "String", "\"\"", "A line of text over the loading skeleton."),
                ("sync_id", "&'static str", "\"\"", "Charts with the same id share one hovered row."),
                ("sync_y", "bool", "false", "With `sync_id`, puts the charts on one y scale."),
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
            "Ribbon",
            &[
                ("low_key", "&'static str", "required", "The key of the band's lower edge."),
                ("high_key", "&'static str", "required", "The key of the band's upper edge."),
                ("fill", "String", "var(--chart-1)", "The band's color."),
                ("fill_opacity", "f64", "0.16", "The band's opacity."),
            ],
        ),
        (
            "RibbonLine",
            &[
                ("data_key", "&'static str", "required", "The key it reads from each row."),
                ("label", "String", "\"\"", "The series' name in the tooltip."),
                ("stroke", "String", "var(--chart-1)", "The line's color."),
                ("stroke_width", "f64", "2.0", "The line's width."),
                ("stroke_dasharray", "&'static str", "\"\"", "A dash pattern for the whole line, such as \"5 5\" for a forecast."),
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

demos!(hero, forest, ribbons, forecast, loading);

// <hero>
fn hero() -> impl IntoView {
    let rows = vec![
        Row::named("Control", &[("rate", 4.1), ("low", 3.6), ("high", 4.6)]),
        Row::named("Short form", &[("rate", 4.9), ("low", 4.3), ("high", 5.5)]),
        Row::named("One page", &[("rate", 5.6), ("low", 4.8), ("high", 6.4)]),
        Row::named("Social proof", &[("rate", 4.4), ("low", 3.7), ("high", 5.1)]),
    ];
    view! {
        <Card class="w-full max-w-2xl">
            <CardHeader>
                <CardTitle>"Uncertainty Chart"</CardTitle>
                <CardDescription>"Conversion rate by variant, with 95% intervals"</CardDescription>
            </CardHeader>
            <CardContent>
                <ErrorBarChart data=rows reference=4.1 aria_label="Conversion rate by variant with 95% intervals, against the control">
                    <Grid horizontal=true />
                    <ErrorBar data_key="rate" low_key="low" high_key="high" label="Conversion" />
                    <BarXAxis />
                    <BarYAxis format_value=|value| format!("{value:.1}%") />
                    <ChartTooltip format_value=|value| format!("{value:.1}%") />
                </ErrorBarChart>
            </CardContent>
        </Card>
    }
}
// </hero>

// <forest>
fn forest() -> impl IntoView {
    let rows = vec![
        Row::named("Onboarding tour", &[("effect", 2.4), ("low", 0.9), ("high", 3.9)]),
        Row::named("Weekly digest", &[("effect", 1.1), ("low", -0.4), ("high", 2.6)]),
        Row::named("Dark mode", &[("effect", 0.2), ("low", -1.2), ("high", 1.6)]),
        Row::named("Annual discount", &[("effect", 3.3), ("low", 1.6), ("high", 5.0)]),
        Row::named("Shorter trial", &[("effect", -1.8), ("low", -3.4), ("high", -0.2)]),
    ];
    view! {
        <Card class="w-full max-w-2xl">
            <CardHeader>
                <CardTitle>"Effect on retention"</CardTitle>
                <CardDescription>"Difference from control, in points"</CardDescription>
            </CardHeader>
            <CardContent>
                <ErrorBarChart data=rows orientation=Orientation::Horizontal reference=0.0 aspect_ratio="16 / 9" aria_label="Effect of each change on retention, with intervals around zero">
                    <Grid vertical=true />
                    <ErrorBar data_key="effect" low_key="low" high_key="high" label="Effect" />
                    <BarXAxis />
                    <BarYAxis width=124.0 />
                    <ChartTooltip />
                </ErrorBarChart>
            </CardContent>
        </Card>
    }
}
// </forest>

// <ribbons>
fn ribbons() -> impl IntoView {
    let rows: Vec<Row> = (0..30)
        .map(|i| {
            let t = i as f64;
            let median = 210.0 + 28.0 * (t / 4.5).sin() + 1.5 * t;
            let wide = 70.0 + 22.0 * (t / 3.0).cos().abs();
            Row::at(date(2026, 10, 1) + t * DAY, &[("p50", median), ("p25", median - wide * 0.4), ("p75", median + wide * 0.45), ("p5", median - wide), ("p95", median + wide * 1.3)])
        })
        .collect();
    view! {
        <Card class="w-full max-w-2xl">
            <CardHeader>
                <CardTitle>"Response time"</CardTitle>
                <CardDescription>"The median inside its 50% and 90% bands"</CardDescription>
            </CardHeader>
            <CardContent>
                <RibbonChart data=rows aria_label="Median response time inside its 50 and 90 percent bands">
                    <Grid horizontal=true />
                    <Ribbon low_key="p5" high_key="p95" fill_opacity=0.12 />
                    <Ribbon low_key="p25" high_key="p75" fill_opacity=0.24 />
                    <RibbonLine data_key="p50" label="Median" />
                    <XAxis />
                    <YAxis />
                    <ChartTooltip format_value=|value| format!("{value:.0} ms") />
                </RibbonChart>
            </CardContent>
        </Card>
    }
}
// </ribbons>

// <forecast>
fn forecast() -> impl IntoView {
    let rows: Vec<Row> = (0..31)
        .map(|i| {
            let (day, t) = (date(2026, 10, 1) + i as f64 * DAY, i as f64);
            let trend = 640.0 + 9.0 * t;
            let orders = trend + 70.0 * (t / 2.6).sin();
            match i {
                0..=19 => Row::at(day, &[("orders", orders)]),
                20 => Row::at(day, &[("orders", orders), ("forecast", orders), ("low", orders), ("high", orders)]),
                _ => Row::at(day, &[("forecast", trend), ("low", trend - 22.0 * (t - 20.0)), ("high", trend + 22.0 * (t - 20.0))]),
            }
        })
        .collect();
    view! {
        <Card class="w-full max-w-2xl">
            <CardHeader>
                <CardTitle>"Demand"</CardTitle>
                <CardDescription>"Three weeks of orders and ten days ahead"</CardDescription>
            </CardHeader>
            <CardContent>
                <RibbonChart data=rows aria_label="Orders so far and a ten day forecast with its interval">
                    <Grid horizontal=true />
                    <Ribbon low_key="low" high_key="high" />
                    <RibbonLine data_key="orders" label="Orders" />
                    <RibbonLine data_key="forecast" label="Forecast" stroke_dasharray="5 5" />
                    <XAxis />
                    <YAxis />
                    <ChartTooltip />
                </RibbonChart>
            </CardContent>
        </Card>
    }
}
// </forecast>

// <loading>
fn loading() -> impl IntoView {
    let status = RwSignal::new(Status::Loading);
    let rows = vec![
        Row::named("Control", &[("rate", 4.1), ("low", 3.6), ("high", 4.6)]),
        Row::named("Short form", &[("rate", 4.9), ("low", 4.3), ("high", 5.5)]),
        Row::named("One page", &[("rate", 5.6), ("low", 4.8), ("high", 6.4)]),
        Row::named("Social proof", &[("rate", 4.4), ("low", 3.7), ("high", 5.1)]),
    ];
    view! {
        <Card class="w-full max-w-2xl">
            <CardHeader>
                <CardTitle>"Conversion rate"</CardTitle>
                <CardDescription>"Toggle the status"</CardDescription>
                <CardAction>
                    <Button variant=Variant::Outline size=Size::Sm on:click=move |_| status.update(|now| *now = if *now == Status::Loading { Status::Ready } else { Status::Loading })>
                        {move || if status.get() == Status::Loading { "Show data" } else { "Show loading" }}
                    </Button>
                </CardAction>
            </CardHeader>
            <CardContent>
                <ErrorBarChart data=rows status=status loading_label="Loading" aria_label="Conversion rate by variant">
                    <Grid horizontal=true />
                    <ErrorBar data_key="rate" low_key="low" high_key="high" />
                    <BarXAxis />
                    <BarYAxis />
                    <ChartTooltip />
                </ErrorBarChart>
            </CardContent>
        </Card>
    }
}
// </loading>
