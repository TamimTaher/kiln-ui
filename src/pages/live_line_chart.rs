use crate::site::Doc;
use crate::ui::button::{Button, Size, Variant};
use crate::ui::card::{Card, CardAction, CardContent, CardDescription, CardHeader, CardTitle};
use crate::ui::chart_layers::{Background, ReferenceArea};
use crate::ui::charts::{AxisSide, ChartTooltip, Grid, Margin, Status};
use crate::ui::live_line_chart::{LiveLine, LiveLineChart, LiveXAxis, LiveYAxis, Momentum, MomentumColors, detect_momentum, now_seconds};
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "live-line-chart",
    group: "Cartesian",
    title: "Live Line Chart",
    icon: crate::icons::CHART_COLUMN,
    summary: "For values that arrive while you watch, such as prices, latency or viewers. The plot scrolls with the clock and the line eases to each new value at its right edge.",
    intro: "A live line chart is a window onto a stream. Keep the samples in a signal as `(time, value)` pairs, with the time in Unix seconds, and append each one as it arrives; `LiveLineChart` owns the clock and scrolls the last `window` seconds past, and `LiveLine` draws the series with a dot and a badge on the newest value. The kit's `Grid`, `ChartTooltip`, `ReferenceArea` and `Background` work inside it as they do in any chart.",
    file: "src/ui/live_line_chart.rs",
    source: include_str!("../ui/live_line_chart.rs"),
    depends: &[],
    extra_files: &[
        ("src/ui/charts.rs", include_str!("../ui/charts.rs")),
        ("src/ui/chart_layers.rs", include_str!("../ui/chart_layers.rs")),
        ("src/ui/chart_frame.rs", include_str!("../ui/chart_frame.rs")),
        ("src/ui/chart_plot.rs", include_str!("../ui/chart_plot.rs")),
        ("src/ui/class.rs", include_str!("../ui/class.rs")),
    ],
    crates: &["cargo add leptos --features csr", crate::site::CHART_WEB],
    usage: "use crate::ui::charts::{ChartTooltip, Grid};
use crate::ui::live_line_chart::{now_seconds, LiveLine, LiveLineChart, LiveXAxis, LiveYAxis};

// Samples are (Unix seconds, value). Append each one as it arrives.
let points = RwSignal::new(Vec::<(f64, f64)>::new());
let on_sample = move |value: f64| points.update(|all| all.push((now_seconds(), value)));

view! {
    <LiveLineChart data=points aria_label=\"Latency, live\">
        <Grid horizontal=true />
        <LiveLine label=\"Latency\" />
        <ChartTooltip show_date_pill=false />
        <LiveXAxis />
        <LiveYAxis />
    </LiveLineChart>
}",
    a11y: "The chart is announced as an image named by `aria_label`; a screen reader can't follow a moving line, so put the current value in text nearby too. It takes focus, and the arrow keys walk the samples in view with the tooltip following. With reduced motion the plot steps once a second instead of gliding, the dot jumps to each new value, and the ripple is still.",
    keys: &[("Tab", "Moves focus to the chart."), ("ArrowRight", "Moves to the next row. ArrowDown does the same."), ("ArrowLeft", "Moves to the previous row. ArrowUp does the same."), ("Home", "Jumps to the first row in view."), ("End", "Jumps to the last row in view."), ("Escape", "Clears the hovered row and any selection.")],
    demos: &[
        ("window", "Window and pause", "`window` is how many seconds stay in view, 30 unless you say otherwise, and `now_offset_units` leaves that many ticks of room between the live dot and the right edge. Set `paused` to freeze the plot while someone reads a value off it. Keep appending samples in the meantime: the line shows them as soon as it resumes."),
        ("momentum", "Momentum colors", "Pass `momentum_colors` to the `LiveLine` and the line, the fill, the dot and the badge take the color of the current trend. `detect_momentum` is public if you want the same reading elsewhere, such as a word in the header."),
        ("tight", "Tight range and right axis", "By default the y range is padded so small moves look small. `exaggerate` fits it tightly to the data in view, which suits a metric that hovers in a narrow band. `LiveYAxis` with `orientation` set to Right moves the labels to the right, next to the badge."),
        ("bands", "Target bands", "`ReferenceArea` with `y1` and `y2` shades a target range that stays put while the line scrolls past it. `show_markers` adds a small triangle on each edge, and `pattern` swaps the flat shade for a hatch."),
        ("backgrounds", "Backgrounds", "`Background` behind the line instead of a `Grid` gives the plot a texture that fades toward its edges. Its default `pattern` is a dot grid."),
        ("loading", "Loading state", "Pass `status` as `Status::Loading` until the first samples are in: the line is a pulsing skeleton and the badge is hidden. When there is no signal to pass at all, render `LiveLineChartLoading` in the chart's place."),
    ],
    demo_source: include_str!("live_line_chart.rs"),
    render,
    api: &[
        (
            "LiveLineChart",
            &[
                ("data", "Signal<Vec<(f64, f64)>>", "required", "The samples, oldest first: a time in Unix seconds and a value."),
                ("data_key", "&'static str", "\"value\"", "The key `LiveLine` reads."),
                ("window", "f64", "30.0", "How many seconds stay in view."),
                ("now_offset_units", "f64", "1.0", "Ticks of room between the live dot and the right edge."),
                ("exaggerate", "bool", "false", "Fits the y range tightly to the data in view, so small moves look large."),
                ("paused", "Signal<bool>", "false", "Freezes the plot. Samples appended meanwhile show when it resumes."),
                ("status", "Signal<Status>", "Ready", "`Status::Loading` draws a skeleton."),
                ("loading_label", "String", "\"\"", "A line of text over the skeleton."),
                ("margin", "Option<Margin>", "12, 56, 30, 46", "Room around the plot: top, right, bottom, left."),
                ("style", "String", "\"height:240px\"", "Inline style for the container. Give the chart a height here, or with a class."),
                ("class", "String", "\"\"", "Extra classes for the container."),
                ("aria_label", "String", "\"Live chart\"", "The chart's name for screen readers."),
                ("aria_description", "String", "\"\"", "The takeaway, for screen readers."),
                ("children", "Children", "required", "The line, the axes and anything else the kit draws in a plot."),
            ],
        ),
        (
            "LiveLine",
            &[
                ("data_key", "&'static str", "\"value\"", "The key it reads."),
                ("label", "String", "\"\"", "The series' name in the tooltip."),
                ("stroke", "&'static str", "var(--chart-1)", "The line's, the dot's and the badge's color."),
                ("stroke_width", "f64", "2.0", "The line's width."),
                ("fill", "bool", "true", "A soft fill under the line."),
                ("pulse", "bool", "true", "A ripple around the live dot."),
                ("dot_size", "f64", "4.0", "The live dot's radius."),
                ("badge", "bool", "true", "The newest value in a badge beside the dot."),
                ("format_value", "Option<fn(f64) -> String>", "None", "Prints the badge's value."),
                ("momentum_colors", "Option<MomentumColors>", "None", "A color each for `up`, `down` and `flat`, taken by the current trend."),
                ("lerp_speed", "f64", "0.12", "How fast the dot eases to a new value: the share of the gap it closes each frame."),
            ],
        ),
        (
            "LiveXAxis",
            &[
                ("num_ticks", "usize", "5", "About how many times to print."),
                ("format_time", "Option<fn(f64) -> String>", "None", "Prints a time, given in milliseconds."),
            ],
        ),
        (
            "LiveYAxis",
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
            "Background",
            &[
                ("pattern", "PatternPreset", "Dots", "The texture: Dots, Grid, Diagonal and the rest."),
                ("color", "String", "var(--muted-foreground)", "The marks' color."),
                ("opacity", "f64", "0.35", "The texture's opacity."),
                ("size", "f64", "14.0", "The size of one tile, in pixels."),
                ("fade", "bool", "true", "Fades the texture out toward the left and right edges."),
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
            "LiveLineChartLoading",
            &[
                ("label", "String", "\"\"", "A short line of text over the skeleton."),
                ("class", "String", "\"\"", "Extra classes for the container."),
            ],
        ),
    ],
};

demos!(hero, window, momentum, tight, bands, backgrounds, loading);

/// The page's sample feed: a value that wanders around `base`, with forty
/// seconds of history and a new sample every second.
fn feed(base: f64, swing: f64) -> RwSignal<Vec<(f64, f64)>> {
    let value = move |time: f64| base + swing * ((time / 7.0).sin() + 0.5 * (time / 2.3).sin() + 0.25 * (time * 1.7).cos());
    let now = now_seconds().floor();
    let points = RwSignal::new((0..40).rev().map(|ago| (now - ago as f64, value(now - ago as f64))).collect::<Vec<_>>());
    let handle = set_interval_with_handle(
        move || {
            let time = now_seconds();
            points.try_update(|all| {
                all.push((time, value(time)));
                // Keep ten minutes at most.
                if all.len() > 600 {
                    all.remove(0);
                }
            });
        },
        std::time::Duration::from_secs(1),
    )
    .ok();
    on_cleanup(move || {
        if let Some(handle) = handle {
            handle.clear();
        }
    });
    points
}

// <hero>
fn hero() -> impl IntoView {
    // feed(base, swing) is this page's sample data: a signal that gets a new (time, value) every second.
    let points = feed(142.0, 6.0);
    view! {
        <Card class="w-full max-w-2xl">
            <CardHeader>
                <CardTitle>"Live Line Chart"</CardTitle>
                <CardDescription>"Latency in milliseconds, right now"</CardDescription>
            </CardHeader>
            <CardContent>
                <LiveLineChart data=points aria_label="Request latency, live">
                    <Grid horizontal=true />
                    <LiveLine label="Latency" />
                    <ChartTooltip show_date_pill=false />
                    <LiveXAxis />
                    <LiveYAxis />
                </LiveLineChart>
            </CardContent>
        </Card>
    }
}
// </hero>

// <window>
fn window() -> impl IntoView {
    // feed(base, swing) is this page's sample data: a signal that gets a new (time, value) every second.
    let points = feed(1840.0, 120.0);
    let paused = RwSignal::new(false);
    view! {
        <Card class="w-full max-w-2xl">
            <CardHeader>
                <CardTitle>"Viewers"</CardTitle>
                <CardDescription>"A twenty-second window"</CardDescription>
                <CardAction>
                    <Button variant=Variant::Outline size=Size::Sm on:click=move |_| paused.update(|paused| *paused = !*paused)>
                        {move || if paused.get() { "Resume" } else { "Pause" }}
                    </Button>
                </CardAction>
            </CardHeader>
            <CardContent>
                <LiveLineChart data=points window=20.0 now_offset_units=1.5 paused=paused aria_label="Viewers, live, over twenty seconds">
                    <Grid horizontal=true />
                    <LiveLine label="Viewers" />
                    <ChartTooltip show_date_pill=false />
                    <LiveXAxis />
                    <LiveYAxis />
                </LiveLineChart>
            </CardContent>
        </Card>
    }
}
// </window>

// <momentum>
fn momentum() -> impl IntoView {
    // feed(base, swing) is this page's sample data: a signal that gets a new (time, value) every second.
    let points = feed(96.4, 0.9);
    view! {
        <Card class="w-full max-w-2xl">
            <CardHeader>
                <CardTitle>"ACME"</CardTitle>
                <CardDescription>"Last price"</CardDescription>
                <CardAction>
                    <span class="text-sm text-muted-foreground">
                        {move || match detect_momentum(&points.get().iter().map(|point| point.1).collect::<Vec<f64>>()) {
                            Momentum::Up => "Rising",
                            Momentum::Down => "Falling",
                            Momentum::Flat => "Steady",
                        }}
                    </span>
                </CardAction>
            </CardHeader>
            <CardContent>
                <LiveLineChart data=points exaggerate=true aria_label="ACME price, live, colored by its trend">
                    <Grid horizontal=true />
                    <LiveLine label="Price" momentum_colors={MomentumColors { up: "oklch(0.72 0.19 150)", down: "oklch(0.64 0.21 25)", flat: "var(--muted-foreground)" }} format_value=|value| format!("${value:.2}") />
                    <ChartTooltip show_date_pill=false />
                    <LiveXAxis />
                    <LiveYAxis />
                </LiveLineChart>
            </CardContent>
        </Card>
    }
}
// </momentum>

// <tight>
fn tight() -> impl IntoView {
    // feed(base, swing) is this page's sample data: a signal that gets a new (time, value) every second.
    let points = feed(42.0, 1.4);
    view! {
        <Card class="w-full max-w-2xl">
            <CardHeader>
                <CardTitle>"CPU"</CardTitle>
                <CardDescription>"Percent of one core"</CardDescription>
            </CardHeader>
            <CardContent>
                <LiveLineChart data=points exaggerate=true margin=Margin::new(12.0, 96.0, 30.0, 12.0) aria_label="CPU use, live, on a tight scale">
                    <Grid horizontal=true />
                    <LiveLine label="CPU" format_value=|value| format!("{value:.1}%") />
                    <ChartTooltip show_date_pill=false />
                    <LiveXAxis />
                    <LiveYAxis orientation=AxisSide::Right format_value=|value| format!("{value:.0}%") />
                </LiveLineChart>
            </CardContent>
        </Card>
    }
}
// </tight>

// <bands>
fn bands() -> impl IntoView {
    // feed(base, swing) is this page's sample data: a signal that gets a new (time, value) every second.
    let points = feed(142.0, 6.0);
    view! {
        <Card class="w-full max-w-2xl">
            <CardHeader>
                <CardTitle>"Latency"</CardTitle>
                <CardDescription>"The target range stays put"</CardDescription>
            </CardHeader>
            <CardContent>
                <LiveLineChart data=points aria_label="Request latency, live, against its target range">
                    <Grid horizontal=true />
                    <ReferenceArea y1=139.0 y2=145.0 show_markers=true pattern=true />
                    <LiveLine label="Latency" />
                    <ChartTooltip show_date_pill=false />
                    <LiveXAxis />
                    <LiveYAxis />
                </LiveLineChart>
            </CardContent>
        </Card>
    }
}
// </bands>

// <backgrounds>
fn backgrounds() -> impl IntoView {
    // feed(base, swing) is this page's sample data: a signal that gets a new (time, value) every second.
    let points = feed(880.0, 70.0);
    view! {
        <Card class="w-full max-w-2xl">
            <CardHeader>
                <CardTitle>"Throughput"</CardTitle>
                <CardDescription>"Requests a second"</CardDescription>
            </CardHeader>
            <CardContent>
                <LiveLineChart data=points aria_label="Requests a second, live">
                    <Background />
                    <LiveLine label="Requests" stroke="var(--chart-3)" />
                    <ChartTooltip show_date_pill=false />
                    <LiveXAxis />
                    <LiveYAxis />
                </LiveLineChart>
            </CardContent>
        </Card>
    }
}
// </backgrounds>

// <loading>
fn loading() -> impl IntoView {
    // feed(base, swing) is this page's sample data: a signal that gets a new (time, value) every second.
    let points = feed(142.0, 6.0);
    let status = RwSignal::new(Status::Loading);
    view! {
        <Card class="w-full max-w-2xl">
            <CardHeader>
                <CardTitle>"Latency"</CardTitle>
                <CardDescription>"Toggle the status"</CardDescription>
                <CardAction>
                    <Button variant=Variant::Outline size=Size::Sm on:click=move |_| status.update(|now| *now = if *now == Status::Loading { Status::Ready } else { Status::Loading })>
                        {move || if status.get() == Status::Loading { "Show data" } else { "Show loading" }}
                    </Button>
                </CardAction>
            </CardHeader>
            <CardContent>
                <LiveLineChart data=points status=status loading_label="Connecting" aria_label="Request latency, live">
                    <Grid horizontal=true />
                    <LiveLine label="Latency" />
                    <LiveXAxis />
                    <LiveYAxis />
                </LiveLineChart>
            </CardContent>
        </Card>
    }
}
// </loading>
