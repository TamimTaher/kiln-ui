use crate::site::Doc;
use crate::ui::card::{Card, CardContent, CardDescription, CardHeader, CardTitle};
use crate::ui::charts::{ChartTooltip, DAY, Grid, Jitter, Row, XAxis, YAxis, date};
use crate::ui::scatter_chart::{InactiveMode, Scatter, ScatterChart};
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "scatter-chart",
    group: "Cartesian",
    title: "Scatter Chart",
    icon: crate::icons::CHART_COLUMN,
    summary: "Individual readings over time, one dot each, so spread and outliers stay visible. Jitter spreads dots that share a date into a strip plot.",
    intro: "A scatter chart keeps every reading as its own dot, where a line would join them and an average would hide them. `ScatterChart` is the kit's plot on a date axis; each `Scatter` inside it is one series of dots, over the same grid, axes and tooltip the line chart uses.",
    file: "src/ui/scatter_chart.rs",
    source: include_str!("../ui/scatter_chart.rs"),
    depends: &[],
    extra_files: &[
        ("src/ui/charts.rs", include_str!("../ui/charts.rs")),
        ("src/ui/chart_frame.rs", include_str!("../ui/chart_frame.rs")),
        ("src/ui/chart_plot.rs", include_str!("../ui/chart_plot.rs")),
        ("src/ui/class.rs", include_str!("../ui/class.rs")),
    ],
    crates: &["cargo add leptos --features csr", crate::site::CHART_WEB],
    usage: "use crate::ui::charts::{ChartTooltip, Grid, Row, XAxis, YAxis};
use crate::ui::scatter_chart::{Scatter, ScatterChart};

let rows = Row::daily((2026, 10, 1), &[
    (\"organic\", &[420.0, 465.0, 398.0, 512.0, 447.0]),
    (\"referral\", &[260.0, 231.0, 288.0, 274.0, 305.0]),
]);

view! {
    <ScatterChart data=rows aria_label=\"Organic and referral visits per day\">
        <Grid horizontal=true />
        <Scatter data_key=\"organic\" label=\"Organic\" />
        <Scatter data_key=\"referral\" label=\"Referral\" fill=\"var(--chart-3)\" />
        <XAxis />
        <YAxis />
        <ChartTooltip />
    </ScatterChart>
}",
    a11y: "The chart is announced as an image named by `aria_label`; add `aria_description` for the takeaway, since a screen reader can't see the shape of the data. It takes focus, and the arrow keys walk the rows with the tooltip following. With reduced motion the entrance is skipped and scales jump to their new range.",
    keys: &[("Tab", "Moves focus to the chart."), ("ArrowRight", "Moves to the next row. ArrowDown does the same."), ("ArrowLeft", "Moves to the previous row. ArrowUp does the same."), ("Home", "Jumps to the first row in view."), ("End", "Jumps to the last row in view."), ("Escape", "Clears the hovered row and any selection.")],
    demos: &[
        ("hover", "Hover", "While a date is hovered its dots grow and every other dot drops to `inactive_opacity`, 0.3. `inactive_mode` set to Blur also blurs them, by `inactive_blur` pixels. Set `fade_on_hover` to false to leave them alone."),
        ("rings", "Rings and outlines", "Rings are off by default. `stroke_width` draws one around each dot, `ring_gap` pixels out, and `radius` sets the dot itself. `outline_width` adds a thin outline outside the ring, in `outline_color`."),
        ("strip", "Strip plots", "When many rows share a date their dots pile into one. `jitter` on the chart spreads them sideways by seeded offsets, so they land in the same place on every render. `Jitter::default()` spreads them over 35% of the gap between dates; `x` sets that share, `y` adds a vertical spread in pixels and `seed` changes the pattern."),
        ("dense", "Dense data", "Leave the rings off and drop `radius` to 3 or 4, and two months of daily readings read as one cloud with its outliers clear of it."),
        ("thousands", "Thousands of dots", "Each dot is an SVG element, and a few thousand of them still draw at once. Turn `fade_on_hover` and `animate` off at that size, so a hover doesn't restyle the whole cloud."),
    ],
    demo_source: include_str!("scatter_chart.rs"),
    render,
    api: &[
        (
            "ScatterChart",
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
                ("jitter", "Option<Jitter>", "None", "Spreads dots that share a date: `x` is the share of the gap between dates, `y` a vertical spread in pixels, `seed` the pattern."),
                ("class", "String", "\"\"", "Extra classes for the container: size and spacing."),
                ("style", "String", "\"\"", "Inline style for the container. A height replaces the aspect ratio."),
                ("children", "Children", "required", "The marks, axes and tooltip, drawn in the order written."),
            ],
        ),
        (
            "Scatter",
            &[
                ("data_key", "&'static str", "required", "The key it reads from each row."),
                ("label", "String", "\"\"", "The series' name in the tooltip."),
                ("fill", "String", "var(--chart-1)", "The dots' color."),
                ("stroke", "Option<String>", "the fill", "The ring's color."),
                ("stroke_width", "f64", "0.0", "The ring's width; 0 draws none."),
                ("ring_gap", "f64", "2.0", "Pixels between a dot and its ring."),
                ("radius", "f64", "5.0", "The dot's radius."),
                ("outline_width", "f64", "0.0", "A thin outline outside the ring."),
                ("outline_color", "String", "var(--background)", "The outline's color."),
                ("y_axis_id", "&'static str", "\"left\"", "The scale it is measured on."),
                ("fade_on_hover", "bool", "true", "Whether the dots away from the hovered date step back."),
                ("inactive_opacity", "f64", "0.3", "Their opacity while a date is hovered."),
                ("inactive_mode", "InactiveMode", "Fade", "Fade, or Blur to blur them too."),
                ("inactive_blur", "f64", "2.0", "The blur in pixels, with `InactiveMode::Blur`."),
                ("animate", "bool", "true", "Whether the dots are wiped in from the left on entry."),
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

demos!(hero, hover, rings, strip, dense, thousands);

// <hero>
fn hero() -> impl IntoView {
    let rows = Row::daily((2026, 10, 1), &[
        ("organic", &[447.0, 426.0, 445.0, 502.0, 491.0, 472.0, 372.0, 365.0, 397.0, 463.0, 481.0, 508.0, 540.0, 406.0, 488.0, 409.0, 388.0, 470.0, 518.0, 516.0, 532.0, 539.0, 536.0, 404.0, 477.0, 470.0, 382.0, 505.0, 575.0, 569.0]),
        ("referral", &[313.0, 327.0, 309.0, 278.0, 237.0, 195.0, 292.0, 308.0, 351.0, 301.0, 264.0, 220.0, 261.0, 302.0, 326.0, 233.0, 233.0, 252.0, 274.0, 259.0, 289.0, 242.0, 294.0, 297.0, 256.0, 347.0, 324.0, 302.0, 267.0, 210.0]),
    ]);
    view! {
        <Card class="w-full max-w-2xl">
            <CardHeader>
                <CardTitle>"Scatter Chart"</CardTitle>
                <CardDescription>"Organic and referral visits per day"</CardDescription>
            </CardHeader>
            <CardContent>
                <ScatterChart data=rows aria_label="Organic and referral visits per day in October 2026">
                    <Grid horizontal=true />
                    <Scatter data_key="organic" label="Organic" />
                    <Scatter data_key="referral" label="Referral" fill="var(--chart-3)" />
                    <XAxis />
                    <YAxis />
                    <ChartTooltip />
                </ScatterChart>
            </CardContent>
        </Card>
    }
}
// </hero>

// <hover>
fn hover() -> impl IntoView {
    let rows = Row::daily((2026, 10, 1), &[
        ("organic", &[447.0, 426.0, 445.0, 502.0, 491.0, 472.0, 372.0, 365.0, 397.0, 463.0, 481.0, 508.0, 540.0, 406.0, 488.0, 409.0, 388.0, 470.0, 518.0, 516.0, 532.0, 539.0, 536.0, 404.0, 477.0, 470.0, 382.0, 505.0, 575.0, 569.0]),
        ("referral", &[313.0, 327.0, 309.0, 278.0, 237.0, 195.0, 292.0, 308.0, 351.0, 301.0, 264.0, 220.0, 261.0, 302.0, 326.0, 233.0, 233.0, 252.0, 274.0, 259.0, 289.0, 242.0, 294.0, 297.0, 256.0, 347.0, 324.0, 302.0, 267.0, 210.0]),
    ]);
    view! {
        <Card class="w-full max-w-2xl">
            <CardHeader>
                <CardTitle>"Visits per day"</CardTitle>
                <CardDescription>"The other days blur while one is hovered"</CardDescription>
            </CardHeader>
            <CardContent>
                <ScatterChart data=rows aria_label="Organic and referral visits per day">
                    <Grid horizontal=true />
                    <Scatter data_key="organic" label="Organic" inactive_mode=InactiveMode::Blur inactive_opacity=0.25 />
                    <Scatter data_key="referral" label="Referral" fill="var(--chart-3)" inactive_mode=InactiveMode::Blur inactive_opacity=0.25 />
                    <XAxis />
                    <YAxis />
                    <ChartTooltip />
                </ScatterChart>
            </CardContent>
        </Card>
    }
}
// </hover>

// <rings>
fn rings() -> impl IntoView {
    let rows = Row::daily((2026, 10, 1), &[
        ("organic", &[447.0, 426.0, 445.0, 502.0, 491.0, 472.0, 372.0, 365.0, 397.0, 463.0, 481.0, 508.0, 540.0, 406.0, 488.0, 409.0, 388.0, 470.0, 518.0, 516.0, 532.0, 539.0, 536.0, 404.0, 477.0, 470.0, 382.0, 505.0, 575.0, 569.0]),
        ("referral", &[313.0, 327.0, 309.0, 278.0, 237.0, 195.0, 292.0, 308.0, 351.0, 301.0, 264.0, 220.0, 261.0, 302.0, 326.0, 233.0, 233.0, 252.0, 274.0, 259.0, 289.0, 242.0, 294.0, 297.0, 256.0, 347.0, 324.0, 302.0, 267.0, 210.0]),
    ]);
    view! {
        <Card class="w-full max-w-2xl">
            <CardHeader>
                <CardTitle>"Visits per day"</CardTitle>
                <CardDescription>"A ring on one series, a ring and an outline on the other"</CardDescription>
            </CardHeader>
            <CardContent>
                <ScatterChart data=rows aria_label="Organic and referral visits per day">
                    <Grid horizontal=true />
                    <Scatter data_key="organic" label="Organic" radius=4.0 stroke_width=1.5 ring_gap=2.5 />
                    <Scatter data_key="referral" label="Referral" fill="var(--chart-4)" radius=3.5 stroke_width=1.5 outline_width=1.5 outline_color="var(--muted-foreground)" />
                    <XAxis />
                    <YAxis />
                    <ChartTooltip />
                </ScatterChart>
            </CardContent>
        </Card>
    }
}
// </rings>

// <strip>
fn strip() -> impl IntoView {
    // Seven days, thirty rows on each: the rows of a day share its date.
    let rows: Vec<Row> = (0..210)
        .map(|i| {
            let (day, n) = ((i / 30) as f64, (i % 30) as f64);
            let slow = if i % 37 == 0 { 260.0 } else { 0.0 };
            Row::at(date(2026, 10, 5) + day * DAY, &[("ms", 180.0 + 14.0 * day + 60.0 * (n * 2.4 + day).sin().abs() + 25.0 * (n * 0.9).cos() + slow)])
        })
        .collect();
    view! {
        <Card class="w-full max-w-2xl">
            <CardHeader>
                <CardTitle>"Response times"</CardTitle>
                <CardDescription>"Thirty requests sampled each day"</CardDescription>
            </CardHeader>
            <CardContent>
                <ScatterChart data=rows jitter={Jitter { x: 0.6, ..Jitter::default() }} aria_label="Response times of thirty sampled requests a day">
                    <Grid horizontal=true />
                    <Scatter data_key="ms" label="Response (ms)" radius=3.0 fade_on_hover=false />
                    <XAxis num_ticks=7 />
                    <YAxis />
                </ScatterChart>
            </CardContent>
        </Card>
    }
}
// </strip>

// <dense>
fn dense() -> impl IntoView {
    let rows = Row::daily((2026, 9, 1), &[
        ("linux", &[290.0, 306.0, 381.0, 344.0, 314.0, 310.0, 264.0, 315.0, 281.0, 334.0, 256.0, 283.0, 373.0, 368.0, 326.0, 348.0, 312.0, 291.0, 347.0, 284.0, 340.0, 317.0, 365.0, 348.0, 345.0, 347.0, 378.0, 330.0, 297.0, 301.0, 252.0, 282.0, 265.0, 331.0, 366.0, 298.0, 388.0, 362.0, 364.0, 363.0, 286.0, 263.0, 328.0, 274.0, 358.0, 351.0, 374.0, 352.0, 341.0, 287.0, 347.0, 353.0, 304.0, 352.0, 295.0, 291.0, 368.0, 350.0, 388.0, 338.0]),
        ("macos", &[437.0, 495.0, 443.0, 456.0, 375.0, 423.0, 376.0, 446.0, 468.0, 384.0, 423.0, 509.0, 434.0, 366.0, 342.0, 364.0, 403.0, 510.0, 455.0, 477.0, 439.0, 347.0, 334.0, 392.0, 472.0, 429.0, 431.0, 437.0, 358.0, 445.0, 374.0, 463.0, 452.0, 384.0, 507.0, 433.0, 405.0, 411.0, 371.0, 342.0, 420.0, 491.0, 463.0, 464.0, 429.0, 428.0, 428.0, 460.0, 360.0, 433.0, 425.0, 451.0, 404.0, 396.0, 405.0, 357.0, 481.0, 455.0, 462.0, 459.0]),
    ]);
    view! {
        <Card class="w-full max-w-2xl">
            <CardHeader>
                <CardTitle>"Build times"</CardTitle>
                <CardDescription>"Two months of daily builds on two runners"</CardDescription>
            </CardHeader>
            <CardContent>
                <ScatterChart data=rows aria_label="Daily build times on two runners over two months">
                    <Grid horizontal=true />
                    <Scatter data_key="linux" label="Linux" radius=3.0 />
                    <Scatter data_key="macos" label="macOS" fill="var(--chart-4)" radius=3.0 />
                    <XAxis />
                    <YAxis />
                    <ChartTooltip />
                </ScatterChart>
            </CardContent>
        </Card>
    }
}
// </dense>

// <thousands>
fn thousands() -> impl IntoView {
    let rows: Vec<Row> = (0..4000)
        .map(|i| {
            let (day, n) = ((i / 400) as f64, i as f64);
            let tail = if i % 53 == 0 { 420.0 * (n * 0.37).sin().abs() } else { 0.0 };
            Row::at(date(2026, 10, 1) + day * DAY, &[("ms", 140.0 + 55.0 * (n * 12.9898).sin().abs() + 40.0 * (n * 78.233).cos().abs() + tail)])
        })
        .collect();
    view! {
        <Card class="w-full max-w-2xl">
            <CardHeader>
                <CardTitle>"Checkout latency"</CardTitle>
                <CardDescription>"4,000 requests over ten days"</CardDescription>
            </CardHeader>
            <CardContent>
                <ScatterChart data=rows jitter={Jitter { x: 1.0, ..Jitter::default() }} aria_label="Latency of 4,000 checkout requests over ten days">
                    <Grid horizontal=true />
                    <Scatter data_key="ms" label="Latency (ms)" radius=1.6 fade_on_hover=false animate=false />
                    <XAxis num_ticks=5 />
                    <YAxis />
                </ScatterChart>
            </CardContent>
        </Card>
    }
}
// </thousands>
