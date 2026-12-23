use crate::site::Doc;
use crate::ui::button::{Button, Size, Variant};
use crate::ui::candlestick_chart::{Candlestick, CandlestickChart};
use crate::ui::card::{Card, CardAction, CardContent, CardDescription, CardHeader, CardTitle};
use crate::ui::chart_layers::PatternLines;
use crate::ui::charts::{ChartTooltip, DAY, Grid, Row, XAxis, YAxis, YDomain, date};
use crate::ui::composed_chart::{ComposedChart, SeriesBar};
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "candlestick-chart",
    group: "Cartesian",
    title: "Candlestick Chart",
    icon: crate::icons::CHART_COLUMN,
    summary: "Price action per period, with the open, high, low and close in one candle. Up and down colors are props, and an x range zooms to a window of the series.",
    intro: "A candlestick chart shows four prices per period: the body runs from the open to the close, and the wick from the low to the high. A candle that closed at or above its open is up. `CandlestickChart` spaces the candles and fits the price axis to the wicks rather than to zero; one `Candlestick` inside it draws every row.",
    file: "src/ui/candlestick_chart.rs",
    source: include_str!("../ui/candlestick_chart.rs"),
    depends: &[],
    extra_files: &[
        ("src/ui/charts.rs", include_str!("../ui/charts.rs")),
        ("src/ui/chart_layers.rs", include_str!("../ui/chart_layers.rs")),
        ("src/ui/composed_chart.rs", include_str!("../ui/composed_chart.rs")),
        ("src/ui/bar_chart.rs", include_str!("../ui/bar_chart.rs")),
        ("src/ui/chart_frame.rs", include_str!("../ui/chart_frame.rs")),
        ("src/ui/chart_plot.rs", include_str!("../ui/chart_plot.rs")),
        ("src/ui/class.rs", include_str!("../ui/class.rs")),
    ],
    crates: &["cargo add leptos --features csr", crate::site::CHART_WEB],
    usage: "use crate::ui::candlestick_chart::{Candlestick, CandlestickChart};
use crate::ui::charts::{ChartTooltip, Grid, Row, XAxis, YAxis};

// Each row is one period: its open, high, low and close.
let rows = vec![
    Row::day(2026, 10, 1, &[(\"open\", 182.0), (\"high\", 186.4), (\"low\", 180.9), (\"close\", 185.2)]),
    Row::day(2026, 10, 2, &[(\"open\", 185.2), (\"high\", 187.0), (\"low\", 182.6), (\"close\", 183.1)]),
    Row::day(2026, 10, 3, &[(\"open\", 183.1), (\"high\", 188.3), (\"low\", 182.8), (\"close\", 187.6)]),
];

view! {
    <CandlestickChart data=rows aria_label=\"Daily price\">
        <Grid horizontal=true />
        <Candlestick />
        <XAxis />
        <YAxis />
        <ChartTooltip />
    </CandlestickChart>
}",
    a11y: "The chart is announced as an image named by `aria_label`; add `aria_description` for the takeaway, since a screen reader can't see the shape of the data. It takes focus, and the arrow keys walk the rows with the tooltip following. With reduced motion the entrance is skipped and scales jump to their new range.",
    keys: &[("Tab", "Moves focus to the chart."), ("ArrowRight", "Moves to the next row. ArrowDown does the same."), ("ArrowLeft", "Moves to the previous row. ArrowUp does the same."), ("Home", "Jumps to the first row in view."), ("End", "Jumps to the last row in view."), ("Escape", "Clears the hovered row and any selection.")],
    demos: &[
        ("colors", "Up and down colors", "Rising candles use `--chart-positive` and falling ones `--chart-negative`. Pass `positive_fill` and `negative_fill` for your own: a token, or `url(#id)` for a gradient defined inside the chart. Candles size themselves to the spacing, leaving the chart's `candle_gap`, 20% of each slot, free; `candle_width=14.0` fixes them at 14 px instead."),
        ("zoom", "Zooming to a range", "Pass `x_domain` as a start and an end and the chart plots only the candles inside it, with the price axis refitted to them. Buttons or a select that set it make a range picker."),
        ("hover", "Hover", "While a candle is hovered the others fade to `faded_opacity`, 0.3. Set `show_hover_fade` to false to keep them at full strength. `show_dots=false` on the tooltip drops the dot on the close, leaving the crosshair and the date pill."),
        ("patterns", "Patterned bodies", "`body_pattern_positive` and `body_pattern_negative` lay a pattern over the bodies. Define one inside the chart with `PatternLines` and an id, and pass `url(#id)`. `inside_stroke_width` frames each body in its own color so the stripes keep an edge."),
        ("only", "Candles only", "Leave out the `Grid` and the `YAxis` for a chart that is only candles and dates. A height in `style` replaces the 2:1 aspect ratio when the chart sits in a fixed slot."),
        ("volume", "With volume", "For volume under the price, put a `Candlestick` in a `ComposedChart`. Give it its own `y_axis_id`: that scale fits the wicks, while the volume bars sit on another scale that `y_domains` stretches so they stay in the bottom third."),
    ],
    demo_source: include_str!("candlestick_chart.rs"),
    render,
    api: &[
        (
            "CandlestickChart",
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
                ("candle_gap", "f64", "0.2", "The share of a slot left free between candles."),
                ("candle_width", "Option<f64>", "None", "A fixed candle width, in pixels."),
                ("class", "String", "\"\"", "Extra classes for the container: size and spacing."),
                ("style", "String", "\"\"", "Inline style for the container. A height replaces the aspect ratio."),
                ("children", "Children", "required", "The marks, axes and tooltip, drawn in the order written."),
            ],
        ),
        (
            "Candlestick",
            &[
                ("open_key", "&'static str", "\"open\"", "The key of each row's open."),
                ("high_key", "&'static str", "\"high\"", "The key of each row's high."),
                ("low_key", "&'static str", "\"low\"", "The key of each row's low."),
                ("close_key", "&'static str", "\"close\"", "The key of each row's close."),
                ("positive_fill", "String", "var(--chart-positive)", "The color of a rising candle, or `url(#id)` for a gradient in the chart."),
                ("negative_fill", "String", "var(--chart-negative, var(--destructive))", "The color of a falling candle."),
                ("body_pattern_positive", "Option<String>", "None", "A pattern laid over rising bodies: `url(#id)`."),
                ("body_pattern_negative", "Option<String>", "None", "A pattern laid over falling bodies."),
                ("inside_stroke_width", "f64", "0.0", "Frames each body in its own color."),
                ("faded_opacity", "f64", "0.3", "The other candles' opacity while one is hovered."),
                ("show_hover_fade", "bool", "true", "Whether the other candles fade on hover."),
                ("y_axis_id", "&'static str", "\"left\"", "The scale the prices are on."),
                ("width_ratio", "Option<f64>", "None", "The share of its slot a candle takes. Left out, the chart's `candle_gap` decides."),
                ("animate", "bool", "true", "Whether the candles are wiped in from the left on entry."),
            ],
        ),
        (
            "ChartPattern",
            &[
                ("id", "String", "required", "The id a `fill` points at with `url(#id)`."),
                ("preset", "PatternPreset", "Diagonal", "Diagonal, Dots, Grid, Horizontal, Vertical or Cross."),
                ("color", "String", "var(--muted-foreground)", "The marks' color."),
                ("size", "f64", "6.0", "The size of one tile, in pixels."),
                ("stroke_width", "f64", "1.5", "The marks' width."),
                ("background", "Option<String>", "None", "A color under the pattern."),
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

demos!(hero, colors, zoom, hover, patterns, only, volume);

/// The page's sample data: a row per day with its open, high, low and close, and a volume.
fn candles(days: usize) -> Vec<Row> {
    let mut price = 182.0;
    (0..days)
        .map(|i| {
            let t = i as f64;
            let open = price;
            let close = open + 2.4 * (t / 5.0).sin() + 1.6 * (t * 1.3).cos() + 0.25;
            let high = open.max(close) + 1.1 + (t * 0.7).sin().abs() * 1.8;
            let low = open.min(close) - 0.9 - (t * 1.1).cos().abs() * 1.6;
            price = close;
            Row::at(date(2026, 7, 1) + t * DAY, &[("open", open), ("high", high), ("low", low), ("close", close), ("volume", 3.2e6 + 1.4e6 * (t / 3.0).sin().abs() + (close - open).abs() * 4.0e5)])
        })
        .collect()
}

// <hero>
fn hero() -> impl IntoView {
    // candles(n) is this page's sample data: n days of open, high, low, close and volume.
    let rows = candles(44);
    view! {
        <Card class="w-full max-w-2xl">
            <CardHeader>
                <CardTitle>"Candlestick Chart"</CardTitle>
                <CardDescription>"Daily price, July to August 2026"</CardDescription>
            </CardHeader>
            <CardContent>
                <CandlestickChart data=rows aria_label="Daily price from July to August 2026">
                    <Grid horizontal=true />
                    <Candlestick />
                    <XAxis />
                    <YAxis />
                    <ChartTooltip format_value=|value| format!("${value:.2}") />
                </CandlestickChart>
            </CardContent>
        </Card>
    }
}
// </hero>

// <colors>
fn colors() -> impl IntoView {
    // candles(n) is this page's sample data: n days of open, high, low, close and volume.
    let rows = candles(30);
    view! {
        <Card class="w-full max-w-2xl">
            <CardHeader>
                <CardTitle>"Daily price"</CardTitle>
                <CardDescription>"The theme's blues, at a fixed width"</CardDescription>
            </CardHeader>
            <CardContent>
                <CandlestickChart data=rows candle_width=14.0 aria_label="Daily price in the theme's colors">
                    <Grid horizontal=true />
                    <Candlestick positive_fill="var(--chart-2)" negative_fill="var(--chart-5)" />
                    <XAxis />
                    <YAxis />
                    <ChartTooltip format_value=|value| format!("${value:.2}") />
                </CandlestickChart>
            </CardContent>
        </Card>
    }
}
// </colors>

// <zoom>
fn zoom() -> impl IntoView {
    // candles(n) is this page's sample data: n days of open, high, low, close and volume.
    let rows = candles(90);
    let span = RwSignal::new(30.0);
    let last = date(2026, 7, 1) + 89.0 * DAY;
    let range = Signal::derive(move || Some((last - (span.get() - 1.0) * DAY, last)));
    view! {
        <Card class="w-full max-w-2xl">
            <CardHeader>
                <CardTitle>"Daily price"</CardTitle>
                <CardDescription>"Pick a range"</CardDescription>
                <CardAction>
                    <div class="flex gap-1">
                        {[("2W", 14.0), ("1M", 30.0), ("3M", 90.0)]
                            .into_iter()
                            .map(|(name, days)| {
                                view! {
                                    <Button variant=Variant::Outline size=Size::Sm attr:aria-pressed=move || (span.get() == days).to_string() on:click=move |_| span.set(days)>
                                        {name}
                                    </Button>
                                }
                            })
                            .collect_view()}
                    </div>
                </CardAction>
            </CardHeader>
            <CardContent>
                <CandlestickChart data=rows x_domain=range aria_label="Daily price, zoomed to the picked range">
                    <Grid horizontal=true />
                    <Candlestick animate=false />
                    <XAxis />
                    <YAxis />
                    <ChartTooltip format_value=|value| format!("${value:.2}") />
                </CandlestickChart>
            </CardContent>
        </Card>
    }
}
// </zoom>

// <hover>
fn hover() -> impl IntoView {
    // candles(n) is this page's sample data: n days of open, high, low, close and volume.
    let rows = candles(36);
    view! {
        <Card class="w-full max-w-2xl">
            <CardHeader>
                <CardTitle>"Daily price"</CardTitle>
                <CardDescription>"A deeper fade, and no dot"</CardDescription>
            </CardHeader>
            <CardContent>
                <CandlestickChart data=rows aria_label="Daily price">
                    <Grid horizontal=true />
                    <Candlestick faded_opacity=0.15 />
                    <XAxis />
                    <YAxis />
                    <ChartTooltip show_dots=false format_value=|value| format!("${value:.2}") />
                </CandlestickChart>
            </CardContent>
        </Card>
    }
}
// </hover>

// <patterns>
fn patterns() -> impl IntoView {
    // candles(n) is this page's sample data: n days of open, high, low, close and volume.
    let rows = candles(26);
    view! {
        <Card class="w-full max-w-2xl">
            <CardHeader>
                <CardTitle>"Daily price"</CardTitle>
                <CardDescription>"Hatched falling candles"</CardDescription>
            </CardHeader>
            <CardContent>
                <CandlestickChart data=rows candle_gap=0.3 aria_label="Daily price with hatched falling candles">
                    <Grid horizontal=true />
                    <PatternLines id="candle-hatch".to_string() color="var(--background)" size=5.0 />
                    <Candlestick body_pattern_negative="url(#candle-hatch)" inside_stroke_width=1.5 />
                    <XAxis />
                    <YAxis />
                    <ChartTooltip format_value=|value| format!("${value:.2}") />
                </CandlestickChart>
            </CardContent>
        </Card>
    }
}
// </patterns>

// <only>
fn only() -> impl IntoView {
    // candles(n) is this page's sample data: n days of open, high, low, close and volume.
    let rows = candles(32);
    view! {
        <div class="w-full max-w-md rounded-xl border border-border p-4">
            <div class="mb-2 flex items-baseline justify-between">
                <p class="text-sm font-medium">"ACME"</p>
                <p class="text-sm tabular-nums text-muted-foreground">"$196.40"</p>
            </div>
            <CandlestickChart data=rows style="height:180px" aria_label="ACME daily price">
                <Candlestick />
                <XAxis num_ticks=3 />
                <ChartTooltip format_value=|value| format!("${value:.2}") />
            </CandlestickChart>
        </div>
    }
}
// </only>

// <volume>
fn volume() -> impl IntoView {
    // candles(n) is this page's sample data: n days of open, high, low, close and volume.
    let rows = candles(40);
    view! {
        <Card class="w-full max-w-2xl">
            <CardHeader>
                <CardTitle>"Price and volume"</CardTitle>
                <CardDescription>"Candles over volume bars"</CardDescription>
            </CardHeader>
            <CardContent>
                <ComposedChart data=rows y_domains=vec![("volume", YDomain::From(|(_, max)| (0.0, max * 3.0)))] aria_label="Daily price over volume">
                    <Grid horizontal=true />
                    <SeriesBar data_key="volume" label="Volume" fill="var(--muted-foreground)" y_axis_id="volume" radius=1.0 faded_opacity=0.6 />
                    <Candlestick y_axis_id="left" width_ratio=0.6 />
                    <XAxis />
                    <YAxis />
                    <ChartTooltip />
                </ComposedChart>
            </CardContent>
        </Card>
    }
}
// </volume>
