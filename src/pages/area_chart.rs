use crate::site::Doc;
use crate::ui::area_chart::{Area, AreaChart, PatternArea};
use crate::ui::button::{Button, Size, Variant};
use crate::ui::card::{Card, CardAction, CardContent, CardDescription, CardHeader, CardTitle};
use crate::ui::chart_layers::{Deadline, LinearGradient, PatternPreset, ReferenceArea, Weekends};
use crate::ui::charts::{AxisSide, ChartTooltip, DAY, Grid, Row, Status, XAxis, YAxis, compact, date, format_date};
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "area-chart",
    group: "Cartesian",
    title: "Area Chart",
    icon: crate::icons::CHART_COLUMN,
    summary: "Amounts over time, filled down to the baseline. Fills take a gradient, a pattern or a fade, and the line chart's bands, markers and brushes work here too.",
    intro: "An area chart is a line chart with weight: the fill under each series shows how much, not only which way. `AreaChart` is the same plot the line chart uses, and each `Area` draws a fill down to the baseline with a line along its top. Children draw in the order you write them, so a fill written later covers the ones before it.",
    file: "src/ui/area_chart.rs",
    source: include_str!("../ui/area_chart.rs"),
    depends: &[],
    extra_files: &[
        ("src/ui/charts.rs", include_str!("../ui/charts.rs")),
        ("src/ui/chart_layers.rs", include_str!("../ui/chart_layers.rs")),
        ("src/ui/chart_frame.rs", include_str!("../ui/chart_frame.rs")),
        ("src/ui/chart_plot.rs", include_str!("../ui/chart_plot.rs")),
        ("src/ui/class.rs", include_str!("../ui/class.rs")),
    ],
    crates: &["cargo add leptos --features csr", crate::site::CHART_WEB],
    usage: "use crate::ui::area_chart::{Area, AreaChart};
use crate::ui::charts::{ChartTooltip, Grid, Row, XAxis, YAxis};

let rows = Row::daily((2026, 10, 1), &[
    (\"desktop\", &[2600.0, 2740.0, 2510.0, 2980.0, 3120.0]),
    (\"mobile\", &[1500.0, 1620.0, 1480.0, 1710.0, 1790.0]),
]);

view! {
    <AreaChart data=rows aria_label=\"Desktop and mobile visitors\">
        <Grid horizontal=true />
        <Area data_key=\"desktop\" label=\"Desktop\" />
        <Area data_key=\"mobile\" label=\"Mobile\" fill=\"var(--chart-3)\" />
        <XAxis />
        <YAxis />
        <ChartTooltip />
    </AreaChart>
}",
    a11y: "The chart is announced as an image named by `aria_label`; add `aria_description` for the takeaway, since a screen reader can't see the shape of the data. It takes focus, and the arrow keys walk the rows with the tooltip following. With reduced motion the entrance is skipped and scales jump to their new range.",
    keys: &[("Tab", "Moves focus to the chart."), ("ArrowRight", "Moves to the next row. ArrowDown does the same."), ("ArrowLeft", "Moves to the previous row. ArrowUp does the same."), ("Home", "Jumps to the first row in view."), ("End", "Jumps to the last row in view."), ("Escape", "Clears the hovered row and any selection.")],
    demos: &[
        ("fill", "Fill and fade", "An `Area` fades from `fill_opacity`, 0.4, at the top to `gradient_to_opacity`, 0, at the baseline; raise the first and the fill gets heavier. `show_line` set to false drops the line along the top. `fade_bottom=60.0` keeps the fill flat and fades only its bottom 60%, and `fade_edges` fades both ends of the series out toward the edges of the plot."),
        ("gradients", "Gradients and patterns", "`fill` accepts `url(#id)`. Put a `LinearGradient` with a few stops inside the chart and point the area at it. For hatching or dots, add a `PatternArea` with a `pattern_preset`, then an `Area` on the same key with `fill_opacity=0.0`: the pattern fills the shape, and the Area draws the line and the tooltip row."),
        ("two_scales", "Two scales", "Give an `Area` a `y_axis_id` and add a `YAxis` with the same id and `orientation` set to Right. Each axis fits its own series, so sessions and a conversion rate share the date axis."),
        ("forecast", "Forecasts and targets", "`dash_from_index` turns the top line dashed from that row on, which reads as an estimate, and `show_markers` puts a dot on every row. `ReferenceArea` with `y1` and `y2` shades a target range across the plot; with `x1` and `x2` it shades a stretch of dates instead, such as a launch week."),
        ("weekends", "Weekends and deadlines", "`Weekends` stripes Saturdays and Sundays behind the data; pass `weekend_days=vec![5, 6]` where the weekend falls on Friday and Saturday. `Deadline` draws a line at a date and shades everything after it, with `fill_type` choosing between a pattern, a gradient and a solid."),
        ("values", "Values on the chart", "`show_value` writes values above a few points of the series, spaced evenly along it. `value_label_max_count` caps how many, and `value_label_formatter` prints them."),
        ("multiples", "Small multiples", "Render one `AreaChart` per region with the same `sync_id` and they share a cursor: hover a week in one panel and every panel shows it. `sync_y` puts them all on one y scale, so a peak in one panel compares directly with the others."),
        ("large", "Large data", "A long series is thinned to a few points per pixel column before it is drawn, so 20,000 rows fill and draw as fast as a few hundred, and hover still finds every row."),
        ("loading", "Loading state", "Pass `status` as `Status::Loading` while the rows are on their way: the area becomes a pulsing skeleton over a shimmering grid, and the chart ignores the pointer. Switch to Ready and the data appears on the same chart. When there are no rows to pass at all, render `AreaChartLoading` in its place."),
    ],
    demo_source: include_str!("area_chart.rs"),
    render,
    api: &[
        (
            "AreaChart",
            &[
                ("data", "Signal<Vec<Row>>", "required", "The rows, in x order."),
                ("status", "Signal<Status>", "Ready", "`Status::Loading` turns the marks into a skeleton."),
                ("animation_duration", "f64", "1100.0", "How long the entrance takes, in milliseconds; 0 skips it."),
                ("margin", "Option<Margin>", "None", "Room around the plot. Left out, the axes ask for what they need."),
                ("aspect_ratio", "&'static str", "\"2 / 1\"", "The chart's shape, unless `style` gives it a height."),
                ("x_domain", "Signal<Option<(f64, f64)>>", "None", "The x range to plot, in place of the rows' own."),
                ("y_domains", "Vec<(&'static str, YDomain)>", "[]", "A range per scale id, in place of the automatic one."),
                ("normalize_area_stack", "bool", "false", "Plots stacked areas as a percentage of each row's total and keeps the original values in the tooltip."),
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
            "Area",
            &[
                ("data_key", "&'static str", "required", "The key it reads from each row."),
                ("label", "String", "\"\"", "The series' name in the tooltip."),
                ("stroke", "Option<String>", "the fill", "The top line's color."),
                ("stroke_width", "f64", "2.0", "The top line's width."),
                ("fill", "String", "var(--chart-1)", "The fill: a color, or `url(#id)` for a gradient or pattern in the chart."),
                ("fill_opacity", "f64", "0.4", "The fill's opacity at the top."),
                ("gradient_to_opacity", "f64", "0.0", "The fill's opacity at the baseline."),
                ("fade_bottom", "Option<f64>", "None", "Keeps the fill flat and fades only this share of it, from 0 to 100, at the bottom."),
                ("show_line", "bool", "true", "The line along the top of the fill."),
                ("curve", "Curve", "Monotone", "How the top runs between rows."),
                ("y_axis_id", "&'static str", "\"left\"", "The scale it is measured on."),
                ("stacked", "bool", "false", "Stacks it on the stacked areas written before it."),
                ("show_value", "bool", "false", "Writes values above a few points."),
                ("value_label_max_count", "usize", "6", "The most value labels to write."),
                ("value_label_formatter", "Option<fn(f64) -> String>", "None", "Prints a value label."),
                ("show_markers", "bool", "false", "A dot on every row."),
                ("dash_from_index", "Option<usize>", "None", "The row from which the top line is dashed."),
                ("dash_array", "&'static str", "\"5 5\"", "The dash pattern."),
                ("fade_edges", "bool", "false", "Fades both ends out toward the plot's edges."),
                ("animate", "bool", "true", "Whether it draws in from the left on entry."),
            ],
        ),
        (
            "PatternArea",
            &[
                ("data_key", "&'static str", "required", "The series whose shape it fills."),
                ("pattern_preset", "PatternPreset", "Diagonal", "Diagonal, Dots, Grid, Horizontal, Vertical or Cross."),
                ("pattern_color", "String", "var(--chart-1)", "The pattern's color."),
                ("fill_opacity", "f64", "0.6", "The pattern's opacity."),
                ("curve", "Curve", "Monotone", "How the top runs between rows; match the Area's."),
                ("y_axis_id", "&'static str", "\"left\"", "The scale it is measured on."),
                ("fade_edges", "bool", "false", "Fades both ends out toward the plot's edges."),
            ],
        ),
        (
            "LinearGradient",
            &[
                ("id", "&'static str", "required", "The id a `fill` or `stroke` points at with `url(#id)`."),
                ("stops", "Vec<(f64, &'static str, f64)>", "required", "Each stop's offset from 0 to 1, its color and its opacity."),
                ("horizontal", "bool", "false", "Left to right instead of top to bottom."),
            ],
        ),
        (
            "ReferenceArea",
            &[
                ("y1", "Option<f64>", "None", "One edge of a value range."),
                ("y2", "Option<f64>", "None", "The other edge of a value range."),
                ("x1", "Option<f64>", "None", "One edge of an x range, such as a date in milliseconds."),
                ("x2", "Option<f64>", "None", "The other edge of an x range."),
                ("fill", "String", "var(--chart-2)", "The shade's color."),
                ("fill_opacity", "f64", "0.14", "The shade's opacity."),
                ("pattern", "bool", "false", "A hatch in place of the flat shade."),
                ("show_markers", "bool", "false", "A small triangle on each edge of a value range."),
                ("label", "String", "\"\"", "A word at the range's top left corner."),
                ("y_axis_id", "&'static str", "\"left\"", "The scale the values are on."),
            ],
        ),
        (
            "Weekends",
            &[
                ("weekend_days", "Vec<u32>", "[0, 6]", "The days that count as the weekend, with Sunday as 0."),
                ("fill", "String", "var(--muted-foreground)", "The stripes' color."),
                ("fill_opacity", "f64", "0.08", "The stripes' opacity."),
            ],
        ),
        (
            "Deadline",
            &[
                ("date", "f64", "required", "The date, in milliseconds since 1970."),
                ("fill_type", "FillType", "Pattern", "How what comes after is shaded: Pattern, Gradient or Solid."),
                ("color", "String", "var(--chart-negative, var(--destructive))", "The line's and the shade's color."),
                ("label", "String", "\"\"", "A word beside the line."),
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
        (
            "AreaChartLoading",
            &[
                ("label", "String", "\"\"", "A short line of text over the skeleton."),
                ("aspect_ratio", "&'static str", "\"2 / 1\"", "The skeleton's shape."),
                ("class", "String", "\"\"", "Extra classes for the container."),
            ],
        ),
    ],
};

demos!(hero, fill, gradients, two_scales, forecast, weekends, values, multiples, large, loading);

// <hero>
fn hero() -> impl IntoView {
    let rows = Row::daily((2026, 10, 1), &[
        ("desktop", &[2730.0, 3012.0, 3161.0, 3114.0, 2877.0, 2522.0, 2277.0, 2407.0, 2551.0, 2799.0, 3230.0, 3357.0, 3245.0, 3106.0, 2800.0, 2645.0, 2438.0, 2846.0, 3082.0, 3365.0, 3497.0]),
        ("mobile", &[1395.0, 1718.0, 2020.0, 1695.0, 1333.0, 1262.0, 1378.0, 1479.0, 1837.0, 2037.0, 1949.0, 1441.0, 1422.0, 1542.0, 1679.0, 2017.0, 2091.0, 1996.0, 1527.0, 1528.0, 1652.0]),
    ]);
    view! {
        <Card class="w-full max-w-2xl">
            <CardHeader>
                <CardTitle>"Area Chart"</CardTitle>
                <CardDescription>"Desktop and mobile visitors, October 2026"</CardDescription>
            </CardHeader>
            <CardContent>
                <AreaChart data=rows aria_label="Desktop and mobile visitors in October 2026">
                    <Grid horizontal=true />
                    <Area data_key="desktop" label="Desktop" />
                    <Area data_key="mobile" label="Mobile" fill="var(--chart-3)" />
                    <XAxis />
                    <YAxis />
                    <ChartTooltip />
                </AreaChart>
            </CardContent>
        </Card>
    }
}
// </hero>

// <fill>
fn fill() -> impl IntoView {
    let rows = Row::daily((2026, 10, 1), &[
        ("desktop", &[2730.0, 3012.0, 3161.0, 3114.0, 2877.0, 2522.0, 2277.0, 2407.0, 2551.0, 2799.0, 3230.0, 3357.0, 3245.0, 3106.0, 2800.0, 2645.0, 2438.0, 2846.0, 3082.0, 3365.0, 3497.0]),
        ("mobile", &[1395.0, 1718.0, 2020.0, 1695.0, 1333.0, 1262.0, 1378.0, 1479.0, 1837.0, 2037.0, 1949.0, 1441.0, 1422.0, 1542.0, 1679.0, 2017.0, 2091.0, 1996.0, 1527.0, 1528.0, 1652.0]),
    ]);
    view! {
        <Card class="w-full max-w-2xl">
            <CardHeader>
                <CardTitle>"Visitors"</CardTitle>
                <CardDescription>"A heavy fill that fades low down, and one with no line"</CardDescription>
            </CardHeader>
            <CardContent>
                <AreaChart data=rows aria_label="Desktop and mobile visitors">
                    <Grid horizontal=true />
                    <Area data_key="desktop" label="Desktop" fill_opacity=0.6 fade_bottom=60.0 />
                    <Area data_key="mobile" label="Mobile" fill="var(--chart-3)" fill_opacity=0.5 show_line=false fade_edges=true />
                    <XAxis />
                    <YAxis />
                    <ChartTooltip />
                </AreaChart>
            </CardContent>
        </Card>
    }
}
// </fill>

// <gradients>
fn gradients() -> impl IntoView {
    let rows = Row::daily((2026, 10, 1), &[
        ("desktop", &[2730.0, 3012.0, 3161.0, 3114.0, 2877.0, 2522.0, 2277.0, 2407.0, 2551.0, 2799.0, 3230.0, 3357.0, 3245.0, 3106.0, 2800.0, 2645.0, 2438.0, 2846.0, 3082.0, 3365.0, 3497.0]),
        ("mobile", &[1395.0, 1718.0, 2020.0, 1695.0, 1333.0, 1262.0, 1378.0, 1479.0, 1837.0, 2037.0, 1949.0, 1441.0, 1422.0, 1542.0, 1679.0, 2017.0, 2091.0, 1996.0, 1527.0, 1528.0, 1652.0]),
    ]);
    view! {
        <Card class="w-full max-w-2xl">
            <CardHeader>
                <CardTitle>"Visitors"</CardTitle>
                <CardDescription>"A three-stop gradient, and a hatch"</CardDescription>
            </CardHeader>
            <CardContent>
                <AreaChart data=rows aria_label="Desktop and mobile visitors">
                    <Grid horizontal=true />
                    <LinearGradient id="area-dusk" stops=vec![(0.0, "var(--chart-4)", 0.7), (0.55, "var(--chart-2)", 0.35), (1.0, "var(--chart-1)", 0.05)] />
                    <Area data_key="desktop" label="Desktop" fill="url(#area-dusk)" fill_opacity=1.0 stroke="var(--chart-4)" />
                    <PatternArea data_key="mobile" pattern_preset=PatternPreset::Diagonal pattern_color="var(--chart-1)" />
                    <Area data_key="mobile" label="Mobile" fill_opacity=0.0 />
                    <XAxis />
                    <YAxis />
                    <ChartTooltip />
                </AreaChart>
            </CardContent>
        </Card>
    }
}
// </gradients>

// <two_scales>
fn two_scales() -> impl IntoView {
    let rows = Row::daily((2026, 10, 1), &[
        ("sessions", &[5166.0, 6000.0, 6039.0, 5885.0, 5070.0, 4985.0, 4254.0, 4625.0, 5576.0, 6275.0, 6255.0, 5977.0, 5582.0, 4923.0, 5147.0, 5387.0, 5679.0, 6387.0]),
        ("conversion", &[2.9, 3.1, 3.3, 2.8, 2.6, 2.3, 2.8, 3.3, 3.2, 3.1, 2.5, 2.7, 3.2, 3.5, 3.6, 3.1, 2.6, 2.9]),
    ]);
    view! {
        <Card class="w-full max-w-2xl">
            <CardHeader>
                <CardTitle>"Sessions and conversion"</CardTitle>
                <CardDescription>"Counts on the left, percent on the right"</CardDescription>
            </CardHeader>
            <CardContent>
                <AreaChart data=rows aria_label="Sessions and conversion rate">
                    <Grid horizontal=true />
                    <Area data_key="sessions" label="Sessions" />
                    <Area data_key="conversion" label="Conversion" fill="var(--chart-4)" fill_opacity=0.15 y_axis_id="right" />
                    <XAxis />
                    <YAxis />
                    <YAxis y_axis_id="right" orientation=AxisSide::Right format_value=|value| format!("{value:.1}%") />
                    <ChartTooltip />
                </AreaChart>
            </CardContent>
        </Card>
    }
}
// </two_scales>

// <forecast>
fn forecast() -> impl IntoView {
    let rows = Row::daily((2026, 10, 1), &[("contracts", &[179.0, 223.0, 218.0, 217.0, 201.0, 174.0, 174.0, 181.0, 209.0, 245.0, 251.0, 244.0, 220.0, 210.0, 189.0, 214.0, 222.0, 261.0])]);
    view! {
        <Card class="w-full max-w-2xl">
            <CardHeader>
                <CardTitle>"Signed contracts"</CardTitle>
                <CardDescription>"The target range, and five days of estimate"</CardDescription>
            </CardHeader>
            <CardContent>
                <AreaChart data=rows aria_label="Signed contracts against the target range">
                    <Grid horizontal=true />
                    <ReferenceArea y1=180.0 y2=240.0 label="Target" />
                    <Area data_key="contracts" label="Contracts" dash_from_index=13 show_markers=true />
                    <XAxis />
                    <YAxis />
                    <ChartTooltip />
                </AreaChart>
            </CardContent>
        </Card>
    }
}
// </forecast>

// <weekends>
fn weekends() -> impl IntoView {
    let rows = Row::daily((2026, 10, 1), &[("closed", &[42.0, 47.0, 9.0, 6.0, 51.0, 58.0, 55.0, 49.0, 46.0, 12.0, 8.0, 57.0, 61.0, 63.0, 54.0, 50.0, 10.0, 7.0, 59.0, 66.0, 62.0, 57.0, 53.0, 14.0, 9.0, 41.0, 38.0, 35.0])]);
    view! {
        <Card class="w-full max-w-2xl">
            <CardHeader>
                <CardTitle>"Tickets closed"</CardTitle>
                <CardDescription>"Weekends shaded, and the release freeze"</CardDescription>
            </CardHeader>
            <CardContent>
                <AreaChart data=rows aria_label="Tickets closed per day, with weekends and the release freeze marked">
                    <Grid horizontal=true />
                    <Weekends />
                    <Area data_key="closed" label="Closed" />
                    <Deadline date=date(2026, 10, 23) label="Freeze" />
                    <XAxis />
                    <YAxis />
                    <ChartTooltip />
                </AreaChart>
            </CardContent>
        </Card>
    }
}
// </weekends>

// <values>
fn values() -> impl IntoView {
    let rows = Row::categories(
        &["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"],
        &[("revenue", &[47090.0, 54872.0, 60688.0, 60909.0, 58554.0, 55668.0, 54936.0, 53926.0, 61070.0, 69259.0, 76428.0, 79589.0])],
    );
    view! {
        <Card class="w-full max-w-2xl">
            <CardHeader>
                <CardTitle>"Monthly revenue"</CardTitle>
                <CardDescription>"Every other month labeled"</CardDescription>
            </CardHeader>
            <CardContent>
                <AreaChart data=rows aria_label="Monthly revenue">
                    <Grid horizontal=true />
                    <Area data_key="revenue" label="Revenue" show_value=true value_label_max_count=6 value_label_formatter=|value| format!("${}", compact(value)) />
                    <XAxis />
                    <ChartTooltip />
                </AreaChart>
            </CardContent>
        </Card>
    }
}
// </values>

// <multiples>
fn multiples() -> impl IntoView {
    let rows = Signal::stored(Row::every(date(2026, 7, 6), 7.0 * DAY, &[
        ("emea", &[833.0, 1010.0, 1020.0, 823.0, 679.0, 775.0, 859.0, 1060.0, 1037.0, 878.0, 750.0, 781.0, 984.0, 1145.0]),
        ("amer", &[1312.0, 1436.0, 1475.0, 1350.0, 1262.0, 987.0, 1150.0, 1415.0, 1639.0, 1601.0, 1500.0, 1243.0, 1157.0, 1204.0]),
        ("apac", &[509.0, 715.0, 663.0, 500.0, 525.0, 623.0, 819.0, 804.0, 618.0, 605.0, 767.0, 931.0, 907.0, 757.0]),
    ]));
    view! {
        <div class="grid w-full max-w-3xl gap-3 sm:grid-cols-3">
            {[("emea", "EMEA", "var(--chart-1)"), ("amer", "Americas", "var(--chart-2)"), ("apac", "APAC", "var(--chart-4)")]
                .into_iter()
                .map(|(key, name, color)| {
                    view! {
                        <div class="rounded-xl border border-border p-3">
                            <p class="mb-2 text-sm font-medium">{name}</p>
                            <AreaChart data=rows sync_id="regions" sync_y=true aspect_ratio="4 / 3" aria_label=format!("{name} orders per week")>
                                <Grid horizontal=true />
                                <Area data_key=key label=name fill=color />
                                <XAxis num_ticks=2 />
                                <ChartTooltip show_date_pill=false />
                            </AreaChart>
                        </div>
                    }
                })
                .collect_view()}
        </div>
    }
}
// </multiples>

// <large>
fn large() -> impl IntoView {
    let rows: Vec<Row> = (0..20_000)
        .map(|i| {
            let t = i as f64;
            Row::at(date(2026, 10, 1) + t * 60_000.0, &[("memory", 5.2 + 1.1 * (t / 1440.0 * 6.283).sin() + 0.4 * (t / 311.0).sin() + 0.15 * (t / 17.0).cos())])
        })
        .collect();
    view! {
        <Card class="w-full max-w-2xl">
            <CardHeader>
                <CardTitle>"Memory in use"</CardTitle>
                <CardDescription>"20,000 readings, one a minute"</CardDescription>
            </CardHeader>
            <CardContent>
                <AreaChart data=rows aria_label="Memory in use, one reading a minute for two weeks">
                    <Grid horizontal=true />
                    <Area data_key="memory" label="Memory (GB)" animate=false />
                    <XAxis format_value=format_date />
                    <YAxis />
                    <ChartTooltip format_value=|value| format!("{value:.2} GB") />
                </AreaChart>
            </CardContent>
        </Card>
    }
}
// </large>

// <loading>
fn loading() -> impl IntoView {
    let status = RwSignal::new(Status::Loading);
    let rows = Row::daily((2026, 10, 1), &[("visitors", &[1564.0, 1784.0, 1811.0, 1681.0, 1361.0, 1382.0, 1335.0, 1668.0, 1796.0, 1845.0, 1780.0, 1551.0, 1306.0, 1505.0, 1640.0, 1741.0, 1917.0, 1871.0])]);
    view! {
        <Card class="w-full max-w-2xl">
            <CardHeader>
                <CardTitle>"Visitors"</CardTitle>
                <CardDescription>"Toggle the status"</CardDescription>
                <CardAction>
                    <Button variant=Variant::Outline size=Size::Sm on:click=move |_| status.update(|now| *now = if *now == Status::Loading { Status::Ready } else { Status::Loading })>
                        {move || if status.get() == Status::Loading { "Show data" } else { "Show loading" }}
                    </Button>
                </CardAction>
            </CardHeader>
            <CardContent>
                <AreaChart data=rows status=status loading_label="Loading" aria_label="Visitors">
                    <Grid horizontal=true />
                    <Area data_key="visitors" label="Visitors" />
                    <XAxis />
                    <YAxis />
                    <ChartTooltip />
                </AreaChart>
            </CardContent>
        </Card>
    }
}
// </loading>
