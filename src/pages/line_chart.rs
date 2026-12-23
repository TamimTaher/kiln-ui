use crate::site::Doc;
use crate::ui::button::{Button, Size, Variant};
use crate::ui::card::{Card, CardAction, CardContent, CardDescription, CardHeader, CardTitle};
use crate::ui::chart_layers::{Band, ChartMarkers, ProjectionLine, SegmentBackground, SegmentLineFrom, SegmentLineTo};
use crate::ui::chart_tools::{ChartBrushLayout, ChartExportButton, ChartZoom, ExportFormat};
use crate::ui::charts::{AxisSide, ChartMarker, ChartTooltip, DAY, Grid, Row, Status, XAxis, YAxis, compact, date, format_date, format_number, use_chart};
use crate::ui::line_chart::{Line, LineChart};
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "line-chart",
    group: "Cartesian",
    title: "Line Chart",
    icon: crate::icons::CHART_COLUMN,
    summary: "Trends over time, one series or several, each on its own scale if it needs one. Bands, forecasts, event markers, a brush and linked cursors are children you add.",
    intro: "A line chart shows how values move over time. `LineChart` holds the rows and sizes the plot; every `Line` inside it draws one series, and the grid, the axes and the tooltip are children too, drawn in the order you write them. The same root takes the kit's other layers: a shaded band for a forecast's range, markers for events, a selection by drag, a brush strip or wheel zoom for long ranges, and a cursor shared between charts.",
    file: "src/ui/line_chart.rs",
    source: include_str!("../ui/line_chart.rs"),
    depends: &[],
    extra_files: &[
        ("src/ui/charts.rs", include_str!("../ui/charts.rs")),
        ("src/ui/chart_layers.rs", include_str!("../ui/chart_layers.rs")),
        ("src/ui/chart_tools.rs", include_str!("../ui/chart_tools.rs")),
        ("src/ui/chart_frame.rs", include_str!("../ui/chart_frame.rs")),
        ("src/ui/chart_plot.rs", include_str!("../ui/chart_plot.rs")),
        ("src/ui/class.rs", include_str!("../ui/class.rs")),
    ],
    crates: &["cargo add leptos --features csr", crate::site::CHART_WEB],
    usage: "use crate::ui::charts::{ChartTooltip, Grid, Row, XAxis, YAxis};
use crate::ui::line_chart::{Line, LineChart};

// Each row is a date and a number per series.
let rows = Row::daily((2026, 10, 1), &[
    (\"revenue\", &[4200.0, 4350.0, 4100.0, 4800.0, 5150.0]),
    (\"costs\", &[2900.0, 3050.0, 2980.0, 3120.0, 3300.0]),
]);

view! {
    // Children draw in the order written: the grid first, the tooltip on top.
    <LineChart data=rows aria_label=\"Revenue and costs\">
        <Grid horizontal=true />
        <Line data_key=\"revenue\" label=\"Revenue\" />
        <Line data_key=\"costs\" label=\"Costs\" stroke=\"var(--chart-2)\" />
        <XAxis />
        <YAxis />
        <ChartTooltip />
    </LineChart>
}",
    a11y: "The chart is announced as an image named by `aria_label`; add `aria_description` for the takeaway, since a screen reader can't see the shape of the data. It takes focus, and the arrow keys walk the rows with the tooltip following. With reduced motion the entrance is skipped and scales jump to their new range.",
    keys: &[("Tab", "Moves focus to the chart."), ("ArrowRight", "Moves to the next row. ArrowDown does the same."), ("ArrowLeft", "Moves to the previous row. ArrowUp does the same."), ("Home", "Jumps to the first row in view."), ("End", "Jumps to the last row in view."), ("Escape", "Clears the hovered row and any selection.")],
    demos: &[
        ("two_scales", "Two scales", "Give a `Line` a `y_axis_id` and add a `YAxis` with the same id and `orientation` set to Right. Each axis fits its own series, so revenue in dollars and a conversion rate in percent share one date axis. `format_value` on each axis prints its unit; a series without an id is on `left`."),
        ("provisional", "Provisional data", "`dash_from_index` turns a `Line` dashed from that row on: for days that haven't settled yet, or a stretch you estimated. `dash_array` sets the pattern."),
        ("markers", "Event markers", "`ChartMarkers` pins events to their dates above the plot. Events on the same day stack into one marker that spreads out on hover, and the tooltip lists the events of the hovered date."),
        ("forecast", "Ranges and forecasts", "`Band` shades the space between two fields of each row, `lower_key` and `upper_key`, such as a forecast's low and high estimate. Write it before the `Line` so the line stays on top. For a path beyond the data, `ProjectionLine` draws a dotted line through the rows that carry its key, starting from the last point of `from_key`."),
        ("select", "Selecting a range", "Add `SegmentBackground`, `SegmentLineFrom` and `SegmentLineTo`, and a drag across the plot selects a stretch of days. Anything inside the chart reads the selected rows from `use_chart().selected()`; here a small component prints their total over the plot."),
        ("brush", "Brush and zoom", "`ChartBrushLayout` puts a small overview strip under the chart. Dragging or resizing its window sets the range the chart plots, which keeps a year of daily data readable. To zoom without a strip, add `ChartZoom` to a chart: Ctrl or Cmd with the wheel zooms around the pointer, a drag pans, and a double-click or the Reset button goes back."),
        ("linked", "Linked charts", "Charts with the same `sync_id` share one cursor: hover a day on one and the others show it too. Add `sync_y` when small multiples should use the same y scale. To move the focus from outside, from a table row say, give the charts one `active_index` signal and set it."),
        ("export", "Saving as an image", "Put `ChartExportButton` in the card's header and it saves the chart in that card as a PNG, or as an SVG with `format` set to Svg. The file shows the chart as it stands, in the current theme's colors. For your own control, call `download_chart` with the element around the chart."),
        ("large", "Large data", "A long series stays fast as SVG: the drawn path is thinned to a few points per pixel column, keeping each column's lowest and highest value so spikes survive, and hover still finds every row. Here 30,000 readings, one a minute for three weeks."),
        ("loading", "Loading state", "Pass `status` as `Status::Loading` while the rows are on their way. The line turns into a pulsing skeleton over a shimmering grid and the chart ignores the pointer. Switch to Ready and the data appears on the same chart, without a remount. `loading_label` puts a short line of text over the skeleton. When there are no rows to pass at all, render `LineChartLoading` in the chart's place."),
        ("animation", "Animation", "The line draws in from the left over `animation_duration`, 1100 ms unless you say otherwise; 0 skips the entrance. New data doesn't replay it: the line redraws in place and the y scale glides to its new range. Change `reveal_signature` when you do want the entrance again. With reduced motion turned on, the chart goes straight to its final frame."),
    ],
    demo_source: include_str!("line_chart.rs"),
    render,
    api: &[
        (
            "LineChart",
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
            "Line",
            &[
                ("data_key", "&'static str", "required", "The key it reads from each row."),
                ("label", "String", "\"\"", "The series' name in the tooltip."),
                ("stroke", "String", "var(--chart-line-primary, var(--chart-1))", "The line's color."),
                ("stroke_width", "f64", "2.0", "The line's width."),
                ("curve", "Curve", "Monotone", "How the line runs between rows: Monotone, Linear, Step or Smooth."),
                ("y_axis_id", "&'static str", "\"left\"", "The scale it is measured on. A `YAxis` with the same id labels it."),
                ("dash_from_index", "Option<usize>", "None", "The row from which the line is dashed."),
                ("dash_array", "&'static str", "\"5 5\"", "The dash pattern."),
                ("show_markers", "bool", "false", "A dot on every row."),
                ("point_marker", "Option<Callback<Row, AnyView>>", "None", "Draws custom SVG with its origin at the point."),
                ("point_label", "Option<Callback<Row, String>>", "None", "Adds a text label beside each point."),
                ("fade_edges", "bool", "false", "Fades both ends of the line out toward the plot's edges."),
                ("glow", "bool", "false", "A soft halo in the line's color."),
                ("animate", "bool", "true", "Whether the line draws in from the left on entry."),
                ("from_zero", "bool", "true", "Whether the scale has to reach zero."),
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
            "Band",
            &[
                ("lower_key", "&'static str", "required", "The key of the range's lower edge."),
                ("upper_key", "&'static str", "required", "The key of the range's upper edge."),
                ("fill", "String", "var(--chart-1)", "The shade's color."),
                ("fill_opacity", "f64", "0.16", "The shade's opacity."),
                ("curve", "Curve", "Monotone", "How the edges run between rows."),
                ("y_axis_id", "&'static str", "\"left\"", "The scale it is measured on."),
            ],
        ),
        (
            "ProjectionLine",
            &[
                ("data_key", "&'static str", "required", "The key the forecast reads."),
                ("from_key", "&'static str", "\"\"", "The series it continues: the line starts at that series' last point."),
                ("stroke", "String", "var(--chart-1)", "The line's color."),
                ("stroke_width", "f64", "2.0", "The line's width."),
                ("dash_array", "&'static str", "\"2 6\"", "The dot pattern."),
                ("y_axis_id", "&'static str", "\"left\"", "The scale it is measured on."),
            ],
        ),
        (
            "ChartMarkers",
            &[
                ("items", "Vec<ChartMarker>", "required", "The events: each has an `x`, a `label`, an `icon` of one or two characters and a `color`."),
            ],
        ),
        (
            "SegmentBackground",
            &[
                ("fill", "String", "var(--chart-1)", "The selected stretch's shade."),
                ("fill_opacity", "f64", "0.12", "The shade's opacity."),
            ],
        ),
        (
            "SegmentLineFrom / SegmentLineTo",
            &[
                ("stroke", "String", "var(--chart-1)", "The line's color."),
                ("stroke_dasharray", "&'static str", "\"\"", "The line's dash pattern."),
            ],
        ),
        (
            "ChartBrushLayout",
            &[
                ("data", "Signal<Vec<Row>>", "required", "The same rows the chart gets."),
                ("data_key", "&'static str", "required", "The series the strip draws."),
                ("height", "f64", "44.0", "The strip's height, in pixels."),
                ("initial", "(f64, f64)", "(0.6, 1.0)", "The window to start with, as shares of the whole range."),
                ("stroke", "String", "var(--chart-1)", "The strip's line color."),
                ("class", "String", "\"\"", "Extra classes for the layout."),
                ("children", "Children", "required", "The chart."),
            ],
        ),
        (
            "ChartZoom",
            &[
                ("show_reset", "bool", "true", "A Reset button over the plot while it is zoomed."),
            ],
        ),
        (
            "ChartExportButton",
            &[
                ("format", "ExportFormat", "Png", "The file to save: Png or Svg."),
                ("filename", "&'static str", "\"chart\"", "The file's name, without its extension."),
                ("scale", "f64", "2.0", "How many pixels a PNG gets per CSS pixel."),
                ("background", "Option<String>", "the page's", "The color behind the chart."),
                ("label", "String", "\"Save chart as image\"", "The button's name for screen readers."),
                ("class", "String", "\"\"", "Extra classes for the button."),
                ("children", "Option<Children>", "None", "What the button shows, in place of the download icon."),
            ],
        ),
        (
            "LineChartLoading",
            &[
                ("label", "String", "\"\"", "A short line of text over the skeleton."),
                ("aspect_ratio", "&'static str", "\"2 / 1\"", "The skeleton's shape."),
                ("class", "String", "\"\"", "Extra classes for the container."),
            ],
        ),
    ],
};

demos!(hero, two_scales, provisional, markers, forecast, select, brush, linked, export, large, loading, animation);

// <hero>
fn hero() -> impl IntoView {
    let rows = Row::daily((2026, 10, 1), &[
        ("users", &[1470.0, 1547.0, 1703.0, 1588.0, 1542.0, 1335.0, 1225.0, 1409.0, 1618.0, 1705.0, 1752.0, 1821.0, 1653.0, 1500.0, 1441.0, 1430.0, 1599.0, 1804.0, 1863.0, 1914.0, 1640.0]),
        ("pageviews", &[3753.0, 4133.0, 4386.0, 4161.0, 3891.0, 3821.0, 3612.0, 3908.0, 4230.0, 4577.0, 4801.0, 4576.0, 4433.0, 3870.0, 3570.0, 3821.0, 4619.0, 4865.0, 4823.0, 4823.0, 4428.0]),
    ]);
    view! {
        <Card class="w-full max-w-2xl">
            <CardHeader>
                <CardTitle>"Line Chart"</CardTitle>
                <CardDescription>"Users and pageviews, October 2026"</CardDescription>
            </CardHeader>
            <CardContent>
                <LineChart data=rows aria_label="Users and pageviews in October 2026">
                    <Grid horizontal=true />
                    <Line data_key="users" label="Users" />
                    <Line data_key="pageviews" label="Pageviews" stroke="var(--chart-3)" />
                    <XAxis />
                    <YAxis />
                    <ChartTooltip />
                </LineChart>
            </CardContent>
        </Card>
    }
}
// </hero>

// <two_scales>
fn two_scales() -> impl IntoView {
    let rows = Row::daily((2026, 10, 1), &[
        ("revenue", &[18074.0, 21093.0, 21824.0, 21774.0, 21451.0, 17763.0, 17211.0, 16610.0, 17932.0, 20274.0, 24090.0, 23961.0, 23942.0, 22565.0, 21460.0, 19265.0, 18342.0, 20652.0]),
        ("conversion", &[3.0, 3.5, 3.7, 3.3, 2.7, 2.8, 3.3, 3.6, 3.7, 3.1, 2.9, 3.0, 3.2, 4.0, 4.0, 3.3, 3.1, 3.0]),
    ]);
    view! {
        <Card class="w-full max-w-2xl">
            <CardHeader>
                <CardTitle>"Revenue and conversion"</CardTitle>
                <CardDescription>"Dollars on the left, percent on the right"</CardDescription>
            </CardHeader>
            <CardContent>
                <LineChart data=rows aria_label="Revenue and conversion rate">
                    <Grid horizontal=true />
                    <Line data_key="revenue" label="Revenue" />
                    <Line data_key="conversion" label="Conversion" stroke="var(--chart-4)" y_axis_id="right" />
                    <XAxis />
                    <YAxis format_value=|value| format!("${}", compact(value)) />
                    <YAxis y_axis_id="right" orientation=AxisSide::Right format_value=|value| format!("{value:.1}%") />
                    <ChartTooltip />
                </LineChart>
            </CardContent>
        </Card>
    }
}
// </two_scales>

// <provisional>
fn provisional() -> impl IntoView {
    let rows = Row::daily((2026, 10, 1), &[("signups", &[328.0, 355.0, 379.0, 323.0, 301.0, 283.0, 284.0, 341.0, 359.0, 380.0, 357.0, 330.0, 291.0, 292.0, 343.0, 396.0, 383.0])]);
    view! {
        <Card class="w-full max-w-2xl">
            <CardHeader>
                <CardTitle>"Sign-ups"</CardTitle>
                <CardDescription>"The last four days are still being counted"</CardDescription>
            </CardHeader>
            <CardContent>
                <LineChart data=rows aria_label="Daily sign-ups, the last four days provisional">
                    <Grid horizontal=true />
                    <Line data_key="signups" label="Sign-ups" dash_from_index=13 />
                    <XAxis />
                    <YAxis />
                    <ChartTooltip />
                </LineChart>
            </CardContent>
        </Card>
    }
}
// </provisional>

// <markers>
fn markers() -> impl IntoView {
    let rows = Row::daily((2026, 10, 1), &[("requests", &[8385.0, 9664.0, 9978.0, 8695.0, 8573.0, 6947.0, 8152.0, 9293.0, 9523.0, 10404.0, 9978.0, 8259.0, 7794.0, 8436.0, 9481.0, 10520.0, 11083.0, 9866.0, 9151.0, 8608.0, 8106.0])]);
    let events = vec![
        ChartMarker { x: date(2026, 10, 4), label: "v2.4 deployed".to_string(), icon: "D", color: "var(--chart-1)" },
        ChartMarker { x: date(2026, 10, 11), label: "Checkout outage".to_string(), icon: "!", color: "var(--destructive)" },
        ChartMarker { x: date(2026, 10, 11), label: "Hotfix deployed".to_string(), icon: "D", color: "var(--chart-1)" },
        ChartMarker { x: date(2026, 10, 17), label: "Pricing page launched".to_string(), icon: "L", color: "var(--chart-3)" },
    ];
    view! {
        <Card class="w-full max-w-2xl">
            <CardHeader>
                <CardTitle>"Deploys and incidents"</CardTitle>
                <CardDescription>"Requests per day, with what happened"</CardDescription>
            </CardHeader>
            <CardContent>
                <LineChart data=rows aria_label="Requests per day with deploys and incidents marked">
                    <Grid horizontal=true />
                    <ChartMarkers items=events />
                    <Line data_key="requests" label="Requests" />
                    <XAxis />
                    <YAxis />
                    <ChartTooltip />
                </LineChart>
            </CardContent>
        </Card>
    }
}
// </markers>

// <forecast>
fn forecast() -> impl IntoView {
    let rows: Vec<Row> = (0..30)
        .map(|i| {
            let (day, t) = (date(2026, 10, 1) + i as f64 * DAY, i as f64);
            let middle = 4200.0 + 95.0 * t;
            let sales = middle + 380.0 * (t / 3.0).sin();
            match i {
                0..=20 => Row::at(day, &[("revenue", sales)]),
                // The band opens on the last day of real data.
                21 => Row::at(day, &[("revenue", sales), ("low", sales), ("high", sales)]),
                _ => Row::at(day, &[("forecast", middle), ("low", middle - 150.0 * (t - 21.0)), ("high", middle + 150.0 * (t - 21.0))]),
            }
        })
        .collect();
    view! {
        <Card class="w-full max-w-2xl">
            <CardHeader>
                <CardTitle>"Revenue forecast"</CardTitle>
                <CardDescription>"Three weeks of sales and eight days ahead"</CardDescription>
            </CardHeader>
            <CardContent>
                <LineChart data=rows aria_label="Revenue with an eight day forecast">
                    <Grid horizontal=true />
                    <Band lower_key="low" upper_key="high" />
                    <Line data_key="revenue" label="Revenue" />
                    <ProjectionLine data_key="forecast" from_key="revenue" />
                    <XAxis />
                    <YAxis />
                    <ChartTooltip />
                </LineChart>
            </CardContent>
        </Card>
    }
}
// </forecast>

// <select>
fn select() -> impl IntoView {
    /// Prints the selection's total in the plot's corner.
    #[component]
    fn Total() -> impl IntoView {
        let chart = use_chart();
        chart.overlay(move || {
            view! {
                <p class="absolute right-3 top-0 text-xs text-muted-foreground">
                    {move || {
                        let rows = chart.selected();
                        if rows.is_empty() {
                            "Nothing selected".to_string()
                        } else {
                            format!("{} days, {} visitors", rows.len(), format_number(rows.iter().filter_map(|row| row.get("visitors")).sum()))
                        }
                    }}
                </p>
            }
            .into_any()
        });
    }
    let rows = Row::daily((2026, 10, 1), &[("visitors", &[1405.0, 1770.0, 1770.0, 1753.0, 1442.0, 1300.0, 1371.0, 1524.0, 1690.0, 1955.0, 1712.0, 1603.0, 1414.0, 1460.0, 1598.0, 1945.0, 2027.0, 1879.0, 1664.0, 1489.0, 1508.0, 1710.0, 2046.0, 2096.0])]);
    view! {
        <Card class="w-full max-w-2xl">
            <CardHeader>
                <CardTitle>"Visitors"</CardTitle>
                <CardDescription>"Drag across the chart"</CardDescription>
            </CardHeader>
            <CardContent>
                <LineChart data=rows aria_label="Daily visitors; drag to total a range">
                    <Grid horizontal=true />
                    <SegmentBackground />
                    <SegmentLineFrom />
                    <SegmentLineTo />
                    <Line data_key="visitors" label="Visitors" />
                    <Total />
                    <XAxis />
                    <YAxis />
                    <ChartTooltip />
                </LineChart>
            </CardContent>
        </Card>
    }
}
// </select>

// <brush>
fn brush() -> impl IntoView {
    // A stored signal is Copy, so the strip and both charts can share the rows.
    let rows = Signal::stored(
        (0..365)
            .map(|i| {
                let t = i as f64;
                Row::at(date(2026, 1, 1) + t * DAY, &[("visitors", 1400.0 + 2.4 * t + 320.0 * (t / 58.0).sin() + 150.0 * (t * 0.9).sin() + 90.0 * (t * 2.3).cos())])
            })
            .collect::<Vec<Row>>(),
    );
    view! {
        <div class="flex w-full max-w-2xl flex-col gap-6">
            <Card class="w-full">
                <CardHeader>
                    <CardTitle>"A year of visitors"</CardTitle>
                    <CardDescription>"Drag the window in the strip, or its edges"</CardDescription>
                </CardHeader>
                <CardContent>
                    <ChartBrushLayout data=rows data_key="visitors">
                        <LineChart data=rows aria_label="Daily visitors over a year, with a brush">
                            <Grid horizontal=true />
                            <Line data_key="visitors" label="Visitors" animate=false />
                            <XAxis />
                            <YAxis />
                            <ChartTooltip />
                        </LineChart>
                    </ChartBrushLayout>
                </CardContent>
            </Card>
            <Card class="w-full">
                <CardHeader>
                    <CardTitle>"Zoom with the wheel"</CardTitle>
                    <CardDescription>"Hold Ctrl or Cmd and scroll; drag to pan"</CardDescription>
                </CardHeader>
                <CardContent>
                    <LineChart data=rows aria_label="Daily visitors over a year, zoomable">
                        <Grid horizontal=true />
                        <Line data_key="visitors" label="Visitors" animate=false />
                        <ChartZoom />
                        <XAxis />
                        <YAxis />
                        <ChartTooltip />
                    </LineChart>
                </CardContent>
            </Card>
        </div>
    }
}
// </brush>

// <linked>
fn linked() -> impl IntoView {
    let rows = Signal::stored(Row::daily((2026, 10, 1), &[
        ("organic", &[2433.0, 2571.0, 2752.0, 2637.0, 2321.0, 1934.0, 2109.0, 2487.0, 2720.0, 2798.0, 2578.0, 2318.0, 2149.0, 2340.0, 2560.0, 2897.0, 3095.0, 2954.0, 2482.0, 2397.0, 2410.0]),
        ("paid", &[1186.0, 1580.0, 1273.0, 1155.0, 1001.0, 1190.0, 1513.0, 1418.0, 1112.0, 920.0, 1163.0, 1338.0, 1435.0, 912.0, 813.0, 1265.0, 1449.0, 1321.0, 1075.0, 776.0, 1025.0]),
    ]));
    view! {
        <div class="grid w-full max-w-2xl gap-4 sm:grid-cols-2">
            {[("organic", "Organic", "var(--chart-1)"), ("paid", "Paid", "var(--chart-3)")]
                .into_iter()
                .map(|(key, name, color)| {
                    view! {
                        <Card class="w-full">
                            <CardHeader>
                                <CardTitle>{name}</CardTitle>
                                <CardDescription>"Visits per day"</CardDescription>
                            </CardHeader>
                            <CardContent>
                                <LineChart data=rows sync_id="channels" sync_y=true aspect_ratio="16 / 10" aria_label=format!("{name} visits per day")>
                                    <Grid horizontal=true />
                                    <Line data_key=key label=name stroke=color />
                                    <XAxis num_ticks=3 />
                                    <YAxis />
                                    <ChartTooltip />
                                </LineChart>
                            </CardContent>
                        </Card>
                    }
                })
                .collect_view()}
        </div>
    }
}
// </linked>

// <export>
fn export() -> impl IntoView {
    let rows = Row::every(date(2026, 7, 6), 7.0 * DAY, &[("users", &[5209.0, 5722.0, 5911.0, 5858.0, 5551.0, 5819.0, 6185.0, 7010.0, 6988.0, 6908.0, 6779.0, 7061.0, 7485.0, 8012.0])]);
    view! {
        <Card class="w-full max-w-2xl">
            <CardHeader>
                <CardTitle>"Weekly active users"</CardTitle>
                <CardDescription>"Save it for a report"</CardDescription>
                <CardAction>
                    <div class="flex gap-2">
                        <ChartExportButton filename="weekly-active-users" />
                        <ChartExportButton filename="weekly-active-users" format=ExportFormat::Svg label="Save chart as SVG">"SVG"</ChartExportButton>
                    </div>
                </CardAction>
            </CardHeader>
            <CardContent>
                <LineChart data=rows aria_label="Weekly active users">
                    <Grid horizontal=true />
                    <Line data_key="users" label="Active users" show_markers=true />
                    <XAxis />
                    <YAxis />
                    <ChartTooltip />
                </LineChart>
            </CardContent>
        </Card>
    }
}
// </export>

// <large>
fn large() -> impl IntoView {
    let rows: Vec<Row> = (0..30_000)
        .map(|i| {
            let t = i as f64;
            let spike = if i % 4099 == 0 { 170.0 } else { 0.0 };
            Row::at(date(2026, 10, 1) + t * 60_000.0, &[("latency", 120.0 + 38.0 * (t / 2300.0).sin() + 16.0 * (t / 97.0).sin() + 9.0 * (t / 11.0).cos() + spike)])
        })
        .collect();
    view! {
        <Card class="w-full max-w-2xl">
            <CardHeader>
                <CardTitle>"Latency"</CardTitle>
                <CardDescription>"30,000 readings, one a minute"</CardDescription>
            </CardHeader>
            <CardContent>
                <LineChart data=rows aria_label="Request latency, one reading a minute for three weeks">
                    <Grid horizontal=true />
                    <Line data_key="latency" label="Latency (ms)" stroke_width=1.5 animate=false />
                    <XAxis format_value=format_date />
                    <YAxis />
                    <ChartTooltip format_value=|value| format!("{value:.0} ms") />
                </LineChart>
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
                <LineChart data=rows status=status loading_label="Loading visitors" aria_label="Daily visitors">
                    <Grid horizontal=true />
                    <Line data_key="visitors" label="Visitors" />
                    <XAxis />
                    <YAxis />
                    <ChartTooltip />
                </LineChart>
            </CardContent>
        </Card>
    }
}
// </loading>

// <animation>
fn animation() -> impl IntoView {
    let (replay, scale) = (RwSignal::new(0), RwSignal::new(1.0));
    let rows = Signal::derive(move || {
        (0..21).map(|i| Row::at(date(2026, 10, 1) + i as f64 * DAY, &[("orders", scale.get() * (240.0 + 60.0 * (i as f64 / 2.5).sin() + 4.0 * i as f64))])).collect::<Vec<Row>>()
    });
    view! {
        <Card class="w-full max-w-2xl">
            <CardHeader>
                <CardTitle>"Orders"</CardTitle>
                <CardDescription>"A slower entrance, and new data without one"</CardDescription>
                <CardAction>
                    <div class="flex gap-2">
                        <Button variant=Variant::Outline size=Size::Sm on:click=move |_| replay.update(|n| *n += 1)>"Replay"</Button>
                        <Button variant=Variant::Outline size=Size::Sm on:click=move |_| scale.update(|n| *n = if *n > 1.0 { 1.0 } else { 2.6 })>"New data"</Button>
                    </div>
                </CardAction>
            </CardHeader>
            <CardContent>
                <LineChart data=rows animation_duration=2200.0 reveal_signature=Signal::derive(move || replay.get().to_string()) aria_label="Orders per day">
                    <Grid horizontal=true />
                    <Line data_key="orders" label="Orders" />
                    <XAxis />
                    <YAxis />
                    <ChartTooltip />
                </LineChart>
            </CardContent>
        </Card>
    }
}
// </animation>
