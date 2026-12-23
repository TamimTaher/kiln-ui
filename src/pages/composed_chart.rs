use crate::site::Doc;
use crate::ui::area_chart::Area;
use crate::ui::candlestick_chart::Candlestick;
use crate::ui::card::{Card, CardContent, CardDescription, CardHeader, CardTitle};
use crate::ui::chart_layers::{Band, TrendLine};
use crate::ui::charts::{ChartTooltip, DAY, Grid, Row, XAxis, YAxis, YDomain, compact, date};
use crate::ui::composed_chart::{ComposedChart, ProfitLossLine, SeriesBar};
use crate::ui::line_chart::Line;
use crate::ui::scatter_chart::Scatter;
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "composed-chart",
    group: "Cartesian",
    title: "Composed Chart",
    icon: crate::icons::CHART_COLUMN,
    summary: "Bars, lines, areas, dots and candles on one date axis, such as units next to revenue. Any series can take its own y scale, with or without an axis.",
    intro: "A composed chart mixes kinds of series on one plot. `ComposedChart` holds the rows and gives each a slot for its bars; `SeriesBar` is the bar chart's `Bar` under its composed name, and `Line`, `Area`, `Scatter` and `Candlestick` come from their own charts. Every series reads its own key from the same rows and draws in the order written: an area first, then the bars, then the line on top.",
    file: "src/ui/composed_chart.rs",
    source: include_str!("../ui/composed_chart.rs"),
    depends: &[],
    extra_files: &[
        ("src/ui/charts.rs", include_str!("../ui/charts.rs")),
        ("src/ui/chart_layers.rs", include_str!("../ui/chart_layers.rs")),
        ("src/ui/line_chart.rs", include_str!("../ui/line_chart.rs")),
        ("src/ui/area_chart.rs", include_str!("../ui/area_chart.rs")),
        ("src/ui/bar_chart.rs", include_str!("../ui/bar_chart.rs")),
        ("src/ui/scatter_chart.rs", include_str!("../ui/scatter_chart.rs")),
        ("src/ui/candlestick_chart.rs", include_str!("../ui/candlestick_chart.rs")),
        ("src/ui/chart_frame.rs", include_str!("../ui/chart_frame.rs")),
        ("src/ui/chart_plot.rs", include_str!("../ui/chart_plot.rs")),
        ("src/ui/class.rs", include_str!("../ui/class.rs")),
    ],
    crates: &["cargo add leptos --features csr", crate::site::CHART_WEB],
    usage: "use crate::ui::area_chart::Area;
use crate::ui::charts::{ChartTooltip, Grid, Row, XAxis, YAxis};
use crate::ui::composed_chart::{ComposedChart, SeriesBar};
use crate::ui::line_chart::Line;

let rows = Row::daily((2026, 10, 1), &[
    (\"units\", &[420.0, 465.0, 398.0, 512.0]),
    (\"revenue\", &[31000.0, 33400.0, 29800.0, 36900.0]),
]);

view! {
    <ComposedChart data=rows aria_label=\"Units and revenue\">
        <Grid horizontal=true />
        <SeriesBar data_key=\"units\" label=\"Units\" fill=\"var(--chart-3)\" />
        // Revenue isn't on the units' range, so it gets a scale of its own.
        <Line data_key=\"revenue\" label=\"Revenue\" y_axis_id=\"revenue\" />
        <XAxis />
        <YAxis />
        <ChartTooltip />
    </ComposedChart>
}",
    a11y: "The chart is announced as an image named by `aria_label`; add `aria_description` for the takeaway, since a screen reader can't see the shape of the data. It takes focus, and the arrow keys walk the rows with the tooltip following. With reduced motion the entrance is skipped and scales jump to their new range.",
    keys: &[("Tab", "Moves focus to the chart."), ("ArrowRight", "Moves to the next row. ArrowDown does the same."), ("ArrowLeft", "Moves to the previous row. ArrowUp does the same."), ("Home", "Jumps to the first row in view."), ("End", "Jumps to the last row in view."), ("Escape", "Clears the hovered row and any selection.")],
    demos: &[
        ("bars", "Grouped and stacked bars", "Two or more `SeriesBar`s sit side by side in each slot, `bar_gap` pixels apart. Add `stacked` to the chart to stack them in the order written, and `stack_gap` for a gap between segments. `max_bar_size` caps the width so a short date range doesn't produce slabs."),
        ("scales", "Separate scales", "Every series takes a `y_axis_id`. An id with no matching `YAxis` is a hidden scale, which is how unit bars and a revenue line share the plot without a second row of labels. `y_domains` sets each scale's range: `YDomain::Fixed(min, max)`, or `YDomain::From` with a function that changes the automatic one. Here the bars' scale is stretched to three times its range, which keeps them in the bottom third."),
        ("price", "Price and volume", "A `Candlestick` inside a composed chart draws on the scale its `y_axis_id` names, and that scale fits the wicks instead of starting at zero. Put the volume bars on another, hidden scale underneath; `width_ratio` sets how much of each slot a candle takes."),
        ("trends", "Ranges and trends", "`Band` shades the range between two fields of each row, such as a forecast's low and high; write it before the `Line` so the line stays on top. `TrendLine` fits a least-squares line to a series. Its dashes, or `fade_edges`, set it apart from the data."),
        ("points", "Points under a line", "`Scatter` draws one dot per row. Faint dots under a bold rolling average show both the daily noise and the trend through it."),
        ("profit", "Profit and loss", "`ProfitLossLine` changes color where it crosses zero: `--chart-positive` above and `--chart-negative` below, or your own `positive_color` and `negative_color`."),
    ],
    demo_source: include_str!("composed_chart.rs"),
    render,
    api: &[
        (
            "ComposedChart",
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
                ("stacked", "bool", "false", "Stacks the bars of a row instead of grouping them."),
                ("stack_gap", "f64", "0.0", "Pixels between the segments of a stack."),
                ("bar_gap", "f64", "4.0", "Pixels between the bars of a group."),
                ("bar_width", "Option<f64>", "None", "A fixed bar thickness, in pixels."),
                ("max_bar_size", "Option<f64>", "None", "The most a bar may grow to."),
                ("class", "String", "\"\"", "Extra classes for the container: size and spacing."),
                ("style", "String", "\"\"", "Inline style for the container. A height replaces the aspect ratio."),
                ("children", "Children", "required", "The marks, axes and tooltip, drawn in the order written."),
            ],
        ),
        (
            "SeriesBar",
            &[
                ("data_key", "&'static str", "required", "The key it reads from each row."),
                ("label", "String", "\"\"", "The series' name in the tooltip."),
                ("fill", "String", "var(--chart-1)", "The bars' color."),
                ("radius", "f64", "4.0", "The corners' radius."),
                ("y_axis_id", "&'static str", "\"left\"", "The scale it is measured on."),
                ("faded_opacity", "f64", "0.3", "The other bars' opacity while one row is hovered."),
                ("animate", "bool", "true", "Whether the bars grow from the baseline on entry."),
            ],
        ),
        (
            "ProfitLossLine",
            &[
                ("data_key", "&'static str", "required", "The key it reads from each row."),
                ("label", "String", "\"\"", "The series' name in the tooltip."),
                ("positive_color", "String", "var(--chart-positive)", "The line's color above zero."),
                ("negative_color", "String", "var(--chart-negative, var(--destructive))", "The line's color below zero."),
                ("stroke_width", "f64", "2.0", "The line's width."),
                ("curve", "Curve", "Monotone", "How the line runs between rows."),
                ("y_axis_id", "&'static str", "\"left\"", "The scale it is measured on."),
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
                ("fade_edges", "bool", "false", "Fades both ends of the line out toward the plot's edges."),
                ("glow", "bool", "false", "A soft halo in the line's color."),
                ("animate", "bool", "true", "Whether the line draws in from the left on entry."),
                ("from_zero", "bool", "true", "Whether the scale has to reach zero."),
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
            "TrendLine",
            &[
                ("data_key", "&'static str", "required", "The series the line is fitted to."),
                ("stroke", "String", "var(--muted-foreground)", "The line's color."),
                ("stroke_width", "f64", "1.5", "The line's width."),
                ("stroke_dasharray", "&'static str", "\"6 4\"", "The dash pattern."),
                ("fade_edges", "bool", "false", "Fades both ends out toward the plot's edges."),
                ("y_axis_id", "&'static str", "\"left\"", "The scale it is measured on."),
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
    ],
};

demos!(hero, bars, scales, price, trends, points, profit);

// <hero>
fn hero() -> impl IntoView {
    let rows = Row::daily((2026, 10, 1), &[
        ("run_rate", &[354.0, 397.0, 425.0, 416.0, 420.0, 395.0, 370.0, 393.0, 412.0, 432.0, 475.0, 493.0, 509.0, 493.0, 474.0, 451.0]),
        ("units", &[429.0, 528.0, 499.0, 426.0, 354.0, 342.0, 464.0, 587.0, 611.0, 517.0, 443.0, 423.0, 527.0, 649.0, 598.0, 578.0]),
        ("revenue", &[32441.0, 34834.0, 38018.0, 34522.0, 29901.0, 28049.0, 30925.0, 36513.0, 40039.0, 43978.0, 38788.0, 34985.0, 31571.0, 33472.0, 40949.0, 45038.0]),
    ]);
    view! {
        <Card class="w-full max-w-2xl">
            <CardHeader>
                <CardTitle>"Composed Chart"</CardTitle>
                <CardDescription>"Units sold, the run rate and revenue"</CardDescription>
            </CardHeader>
            <CardContent>
                <ComposedChart data=rows aria_label="Units sold, the run rate and revenue per day">
                    <Grid horizontal=true />
                    <Area data_key="run_rate" label="Run rate" fill="var(--chart-4)" fill_opacity=0.25 />
                    <SeriesBar data_key="units" label="Units" fill="var(--chart-3)" />
                    <Line data_key="revenue" label="Revenue" y_axis_id="revenue" />
                    <XAxis />
                    <YAxis />
                    <ChartTooltip />
                </ComposedChart>
            </CardContent>
        </Card>
    }
}
// </hero>

// <bars>
fn bars() -> impl IntoView {
    let (web, app): (&[f64], &[f64]) = (&[319.0, 372.0, 358.0, 276.0, 293.0, 374.0, 414.0, 378.0, 309.0, 287.0, 393.0, 426.0], &[224.0, 278.0, 235.0, 168.0, 247.0, 286.0, 272.0, 208.0, 289.0, 330.0, 323.0, 277.0]);
    let rows: Vec<Row> = Row::daily((2026, 10, 1), &[("web", web), ("app", app)]).into_iter().map(|row| {
        let total = row.get("web").unwrap_or(0.0) + row.get("app").unwrap_or(0.0);
        row.with("total", total)
    }).collect();
    view! {
        <Card class="w-full max-w-2xl">
            <CardHeader>
                <CardTitle>"Orders by channel"</CardTitle>
                <CardDescription>"Stacked bars under the total's line"</CardDescription>
            </CardHeader>
            <CardContent>
                <ComposedChart data=rows stacked=true stack_gap=2.0 max_bar_size=28.0 aria_label="Orders by channel, stacked, with the total">
                    <Grid horizontal=true />
                    <SeriesBar data_key="web" label="Web" fill="var(--chart-2)" />
                    <SeriesBar data_key="app" label="App" fill="var(--chart-4)" />
                    <Line data_key="total" label="Total" stroke="var(--foreground)" stroke_width=1.5 />
                    <XAxis />
                    <YAxis />
                    <ChartTooltip />
                </ComposedChart>
            </CardContent>
        </Card>
    }
}
// </bars>

// <scales>
fn scales() -> impl IntoView {
    let rows = Row::daily((2026, 10, 1), &[
        ("run_rate", &[354.0, 397.0, 425.0, 416.0, 420.0, 395.0, 370.0, 393.0, 412.0, 432.0, 475.0, 493.0, 509.0, 493.0, 474.0, 451.0]),
        ("units", &[429.0, 528.0, 499.0, 426.0, 354.0, 342.0, 464.0, 587.0, 611.0, 517.0, 443.0, 423.0, 527.0, 649.0, 598.0, 578.0]),
        ("revenue", &[32441.0, 34834.0, 38018.0, 34522.0, 29901.0, 28049.0, 30925.0, 36513.0, 40039.0, 43978.0, 38788.0, 34985.0, 31571.0, 33472.0, 40949.0, 45038.0]),
    ]);
    view! {
        <Card class="w-full max-w-2xl">
            <CardHeader>
                <CardTitle>"Units and revenue"</CardTitle>
                <CardDescription>"Bars in the bottom third, the line above"</CardDescription>
            </CardHeader>
            <CardContent>
                <ComposedChart data=rows y_domains=vec![("left", YDomain::From(|(_, max)| (0.0, max * 3.0)))] aria_label="Units in the bottom third and revenue above">
                    <Grid horizontal=true />
                    <SeriesBar data_key="units" label="Units" fill="var(--chart-3)" />
                    <Line data_key="revenue" label="Revenue" y_axis_id="revenue" from_zero=false />
                    <XAxis />
                    <ChartTooltip />
                </ComposedChart>
            </CardContent>
        </Card>
    }
}
// </scales>

// <price>
fn price() -> impl IntoView {
    let mut price = 96.0;
    let rows: Vec<Row> = (0..36)
        .map(|i| {
            let t = i as f64;
            let open = price;
            let close = open + 1.3 * (t / 4.0).sin() + 0.9 * (t * 1.7).cos() + 0.1;
            price = close;
            Row::at(date(2026, 9, 1) + t * DAY, &[("open", open), ("high", open.max(close) + 0.8), ("low", open.min(close) - 0.7), ("close", close), ("volume", 1.1e6 + 6.0e5 * (t / 2.6).sin().abs())])
        })
        .collect();
    view! {
        <Card class="w-full max-w-2xl">
            <CardHeader>
                <CardTitle>"Price and volume"</CardTitle>
                <CardDescription>"Two scales, one axis"</CardDescription>
            </CardHeader>
            <CardContent>
                <ComposedChart data=rows y_domains=vec![("volume", YDomain::From(|(_, max)| (0.0, max * 3.5)))] aria_label="Daily price over volume">
                    <Grid horizontal=true />
                    <SeriesBar data_key="volume" label="Volume" fill="var(--muted-foreground)" y_axis_id="volume" radius=1.0 faded_opacity=0.6 />
                    <Candlestick width_ratio=0.6 />
                    <XAxis />
                    <YAxis />
                    <ChartTooltip />
                </ComposedChart>
            </CardContent>
        </Card>
    }
}
// </price>

// <trends>
fn trends() -> impl IntoView {
    let rows: Vec<Row> = (0..20)
        .map(|i| {
            let t = i as f64;
            let middle = 41000.0 + 900.0 * t;
            Row::at(date(2026, 6, 1) + t * 7.0 * DAY, &[("revenue", middle + 3200.0 * (t / 2.2).sin() + 1400.0 * (t * 1.9).cos()), ("low", middle - 5200.0), ("high", middle + 5200.0)])
        })
        .collect();
    view! {
        <Card class="w-full max-w-2xl">
            <CardHeader>
                <CardTitle>"Weekly revenue"</CardTitle>
                <CardDescription>"The expected range, and the trend"</CardDescription>
            </CardHeader>
            <CardContent>
                <ComposedChart data=rows aria_label="Weekly revenue inside its expected range, with a trend line">
                    <Grid horizontal=true />
                    <Band lower_key="low" upper_key="high" fill="var(--chart-2)" />
                    <Line data_key="revenue" label="Revenue" from_zero=false />
                    <TrendLine data_key="revenue" fade_edges=true />
                    <XAxis />
                    <YAxis />
                    <ChartTooltip />
                </ComposedChart>
            </CardContent>
        </Card>
    }
}
// </trends>

// <points>
fn points() -> impl IntoView {
    let daily: Vec<f64> = (0..45).map(|i| { let t = i as f64; 210.0 + 2.2 * t + 46.0 * (t * 2.1).sin() + 30.0 * (t * 0.83).cos() }).collect();
    let rows: Vec<Row> = daily
        .iter()
        .enumerate()
        .map(|(i, value)| {
            let week = &daily[i.saturating_sub(6)..=i];
            Row::at(date(2026, 9, 1) + i as f64 * DAY, &[("signups", *value), ("average", week.iter().sum::<f64>() / week.len() as f64)])
        })
        .collect();
    view! {
        <Card class="w-full max-w-2xl">
            <CardHeader>
                <CardTitle>"Daily sign-ups"</CardTitle>
                <CardDescription>"Each day, and the seven-day average"</CardDescription>
            </CardHeader>
            <CardContent>
                <ComposedChart data=rows aria_label="Daily sign-ups with their seven-day average">
                    <Grid horizontal=true />
                    <Scatter data_key="signups" label="Sign-ups" fill="var(--muted-foreground)" radius=3.0 fade_on_hover=false />
                    <Line data_key="average" label="7-day average" stroke_width=2.5 from_zero=false />
                    <XAxis />
                    <YAxis />
                    <ChartTooltip />
                </ComposedChart>
            </CardContent>
        </Card>
    }
}
// </points>

// <profit>
fn profit() -> impl IntoView {
    let rows = Row::categories(
        &["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"],
        &[("result", &[-18000.0, -12500.0, -4200.0, 3800.0, 9600.0, 6100.0, -2400.0, -7900.0, 1200.0, 11400.0, 17800.0, 14300.0])],
    );
    view! {
        <Card class="w-full max-w-2xl">
            <CardHeader>
                <CardTitle>"Monthly result"</CardTitle>
                <CardDescription>"Above and below break-even"</CardDescription>
            </CardHeader>
            <CardContent>
                <ComposedChart data=rows aria_label="Monthly profit or loss">
                    <Grid horizontal=true highlight_row_values=vec![0.0] />
                    <ProfitLossLine data_key="result" label="Result" />
                    <XAxis />
                    <YAxis format_value=|value| format!("${}", compact(value)) />
                    <ChartTooltip />
                </ComposedChart>
            </CardContent>
        </Card>
    }
}
// </profit>
