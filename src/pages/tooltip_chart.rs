use crate::site::Doc;
use crate::ui::candlestick_chart::{Candlestick, CandlestickChart};
use crate::ui::card::{Card, CardContent, CardDescription, CardHeader, CardTitle};
use crate::ui::charts::{AxisSide, DAY, DotVariant, Grid, Row, TooltipRow, XAxis, YAxis, date, format_number};
use crate::ui::line_chart::{Line, LineChart};
use crate::ui::tooltip_chart::{ChartCrosshair, ChartTooltip, TooltipDetail, TooltipHeader};
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "tooltip-chart",
    group: "Chart Kit",
    title: "Tooltip",
    icon: crate::icons::MOUSE_POINTER_2,
    summary: "The hover every cartesian chart shares: a crosshair, a dot per series, a date pill and a panel. Change its rows, replace the panel, pin it, sync it across charts, or add a price crosshair.",
    intro: "`ChartTooltip` is the one hover layer of the line, area, bar, scatter, candlestick and composed charts. Add it as the last child and it follows the pointer and the arrow keys: a crosshair on the hovered row, a dot on each series, the row's name in a pill on the x axis, and a panel with a row per series. Everything on this page is a prop of it, apart from `ChartCrosshair`, a second layer that reads a value off the y axis the way a price chart does.",
    file: "src/ui/tooltip_chart.rs",
    source: include_str!("../ui/tooltip_chart.rs"),
    depends: &[],
    extra_files: &[
        ("src/ui/charts.rs", include_str!("../ui/charts.rs")),
        ("src/ui/line_chart.rs", include_str!("../ui/line_chart.rs")),
        ("src/ui/candlestick_chart.rs", include_str!("../ui/candlestick_chart.rs")),
        ("src/ui/chart_frame.rs", include_str!("../ui/chart_frame.rs")),
        ("src/ui/chart_plot.rs", include_str!("../ui/chart_plot.rs")),
        ("src/ui/class.rs", include_str!("../ui/class.rs")),
    ],
    crates: &["cargo add leptos --features csr", crate::site::CHART_WEB],
    usage: "use crate::ui::charts::{ChartTooltip, Grid, Row, XAxis, YAxis};
use crate::ui::line_chart::{Line, LineChart};

let rows = Row::daily((2026, 10, 1), &[(\"users\", &[1320.0, 1410.0, 1385.0, 1502.0])]);

view! {
    <LineChart data=rows aria_label=\"Users per day\">
        <Grid horizontal=true />
        <Line data_key=\"users\" label=\"Users\" />
        <XAxis />
        <YAxis />
        // Last, so it is drawn over the marks.
        <ChartTooltip />
    </LineChart>
}",
    a11y: "The chart is announced as an image named by `aria_label`; add `aria_description` for the takeaway, since a screen reader can't see the shape of the data. It takes focus, and the arrow keys walk the rows with the tooltip following. With reduced motion the entrance is skipped and scales jump to their new range. The tooltip follows the keyboard as well as the pointer, so nothing in it is hover-only.",
    keys: &[("Tab", "Moves focus to the chart."), ("ArrowRight", "Moves to the next row. ArrowDown does the same."), ("ArrowLeft", "Moves to the previous row. ArrowUp does the same."), ("Home", "Jumps to the first row in view."), ("End", "Jumps to the last row in view."), ("Escape", "Clears the hovered row and any selection.")],
    demos: &[
        ("crosshair", "Crosshair and dots", "The parts switch off one by one: `show_crosshair`, `show_dots` and `show_date_pill`. `dot_variant` set to Ring outlines the dots instead of filling them, `dot_size` is their radius, `indicator_dasharray` dashes the line and `indicator_color` paints it. With `indicator_to_point` the line stops at the highest dot rather than running to the top of the plot. On a bar chart the crosshair is a band behind the hovered bars."),
        ("rows", "Custom rows", "By default the panel lists one row per series, with its color, its label and its value; `format_value` prints the values. To add a row that isn't a series, a total or a ratio, pass `rows`: a callback from the hovered row to the lines to show. Give a line a transparent color to leave out its dot."),
        ("panel", "Your own panel", "`content` replaces everything inside the panel: it gets the hovered row and its index and returns a view. `TooltipHeader` and `TooltipDetail` are the default panel's two pieces, so your own keeps the kit's spacing; `TooltipContent` is the whole default panel from a title and rows. The box, its position and the crosshair stay the kit's, and `class` restyles the box."),
        ("pinned", "Pinned tooltips", "With `pinnable`, a click on the chart pins the panel to the hovered row: it stays there while the pointer moves on, so the reader can compare it with a legend or copy a number. The next click, inside or outside the chart, lets it go."),
        ("synced", "Synced tooltips", "Charts that share a `sync_id` share one hovered row: point at a day in one and each shows its own tooltip for that day. It is a prop of the chart, not of the tooltip, and works across chart types as long as the rows line up."),
        ("price", "Price crosshair", "`ChartCrosshair` draws a line across the plot at the pointer's height and prints the value there on the y axis, between the ticks. `side` picks the axis it prints on, `prefix`, `suffix` and `format_value` shape the number, and `vertical` adds a line down the plot that isn't tied to a row. With `snap_key` the line sits on the hovered row's value of that series instead of under the pointer."),
        ("animation", "Animation", "The panel glides from one row to the next instead of jumping; `animation_duration` is how long that takes, 100 ms by default. Set it to 0 for a panel that jumps, or raise it for a calmer one on a chart with few rows. Readers who ask for reduced motion always get the jump."),
    ],
    demo_source: include_str!("tooltip_chart.rs"),
    render,
    api: &[
        (
            "ChartTooltip",
            &[
                ("show_date_pill", "bool", "true", "The hovered row's name in a pill on the x axis."),
                ("show_crosshair", "bool", "true", "The line, or on a bar chart the band, at the hovered row."),
                ("show_dots", "bool", "true", "A dot on each series at the hovered row."),
                ("show_label", "bool", "true", "Shows the title inside the panel."),
                ("format_label", "Option<Callback<Row, String>>", "None", "Formats the panel title without changing the axis pill."),
                ("panel_indicator", "TooltipIndicator", "Dot", "Draws a dot, line, dashed line, or no swatch."),
                ("row_icon", "Option<Callback<TooltipRow, AnyView>>", "None", "Replaces the swatch with an icon for each displayed row."),
                ("default_index", "Option<usize>", "None", "Shows this row until the reader navigates to another row."),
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
            "ChartCrosshair",
            &[
                ("horizontal", "bool", "true", "The line across the plot, at the pointer's height."),
                ("vertical", "bool", "false", "A line down the plot at the pointer."),
                ("snap_key", "&'static str", "\"\"", "A series' key: the line sits on the hovered row's value of it."),
                ("y_axis_id", "&'static str", "\"left\"", "The scale the value is read off."),
                ("side", "AxisSide", "Right", "The side of the plot the value is printed on."),
                ("show_value_label", "bool", "true", "The value in a pill on the axis."),
                ("format_value", "Option<fn(f64) -> String>", "None", "Prints the value."),
                ("prefix", "&'static str", "\"\"", "Text before the value, such as a currency sign."),
                ("suffix", "&'static str", "\"\"", "Text after the value, such as a unit."),
                ("stroke", "&'static str", "var(--muted-foreground)", "The lines' color."),
                ("stroke_dasharray", "&'static str", "\"3 3\"", "The lines' dash pattern."),
            ],
        ),
        (
            "TooltipContent",
            &[
                ("title", "String", "required", "The panel's first line."),
                ("rows", "Vec<TooltipRow>", "required", "A line each: a color, a label and a value."),
            ],
        ),
        (
            "TooltipHeader",
            &[
                ("children", "Children", "required", "The panel's first line."),
            ],
        ),
        (
            "TooltipDetail",
            &[
                ("label", "String", "required", "The name on the left."),
                ("value", "String", "required", "The value on the right."),
                ("color", "String", "\"\"", "A dot in this color before the name; left out, no dot."),
            ],
        ),
        (
            "TooltipRow",
            &[
                ("color", "String", "required", "The dot's color; `transparent` for none."),
                ("label", "String", "required", "The name on the left."),
                ("value", "String", "required", "The value on the right, already printed."),
            ],
        ),
    ],
};

demos!(hero, crosshair, rows, panel, pinned, synced, price, animation);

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
    let rows = Row::daily((2026, 10, 1), &[
        ("users", &[1470.0, 1547.0, 1703.0, 1588.0, 1542.0, 1335.0, 1225.0, 1409.0, 1618.0, 1705.0, 1752.0, 1821.0, 1653.0, 1500.0, 1441.0, 1430.0, 1599.0, 1804.0, 1863.0, 1914.0, 1640.0]),
        ("pageviews", &[3753.0, 4133.0, 4386.0, 4161.0, 3891.0, 3821.0, 3612.0, 3908.0, 4230.0, 4577.0, 4801.0, 4576.0, 4433.0, 3870.0, 3570.0, 3821.0, 4619.0, 4865.0, 4823.0, 4823.0, 4428.0]),
    ]);
    view! {
        <Card class="w-full max-w-2xl">
            <CardHeader>
                <CardTitle>"Tooltip"</CardTitle>
                <CardDescription>"Hover the chart, or focus it and use the arrow keys"</CardDescription>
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

// <crosshair>
fn crosshair() -> impl IntoView {
    let rows = Row::daily((2026, 10, 1), &[
        ("users", &[1470.0, 1547.0, 1703.0, 1588.0, 1542.0, 1335.0, 1225.0, 1409.0, 1618.0, 1705.0, 1752.0, 1821.0, 1653.0, 1500.0, 1441.0, 1430.0, 1599.0, 1804.0, 1863.0, 1914.0, 1640.0]),
        ("pageviews", &[3753.0, 4133.0, 4386.0, 4161.0, 3891.0, 3821.0, 3612.0, 3908.0, 4230.0, 4577.0, 4801.0, 4576.0, 4433.0, 3870.0, 3570.0, 3821.0, 4619.0, 4865.0, 4823.0, 4823.0, 4428.0]),
    ]);
    view! {
        <Card class="w-full max-w-2xl">
            <CardHeader>
                <CardTitle>"Users and pageviews"</CardTitle>
                <CardDescription>"Ring dots on a dashed line that stops at the top dot"</CardDescription>
            </CardHeader>
            <CardContent>
                <LineChart data=rows aria_label="Users and pageviews in October 2026">
                    <Grid horizontal=true />
                    <Line data_key="users" label="Users" />
                    <Line data_key="pageviews" label="Pageviews" stroke="var(--chart-3)" />
                    <XAxis />
                    <YAxis />
                    <ChartTooltip dot_variant=DotVariant::Ring dot_size=5.0 indicator_dasharray="4 4" indicator_to_point=true show_date_pill=false />
                </LineChart>
            </CardContent>
        </Card>
    }
}
// </crosshair>

// <rows>
fn rows() -> impl IntoView {
    let rows = Row::daily((2026, 10, 1), &[
        ("users", &[1470.0, 1547.0, 1703.0, 1588.0, 1542.0, 1335.0, 1225.0, 1409.0, 1618.0, 1705.0, 1752.0, 1821.0, 1653.0, 1500.0, 1441.0, 1430.0, 1599.0, 1804.0, 1863.0, 1914.0, 1640.0]),
        ("pageviews", &[3753.0, 4133.0, 4386.0, 4161.0, 3891.0, 3821.0, 3612.0, 3908.0, 4230.0, 4577.0, 4801.0, 4576.0, 4433.0, 3870.0, 3570.0, 3821.0, 4619.0, 4865.0, 4823.0, 4823.0, 4428.0]),
    ]);
    let lines = Callback::new(|row: Row| {
        let (users, views) = (row.get("users").unwrap_or(0.0), row.get("pageviews").unwrap_or(0.0));
        vec![
            TooltipRow { color: "var(--chart-1)".to_string(), label: "Users".to_string(), value: format_number(users) },
            TooltipRow { color: "var(--chart-3)".to_string(), label: "Pageviews".to_string(), value: format_number(views) },
            TooltipRow { color: "transparent".to_string(), label: "Views per user".to_string(), value: format!("{:.1}", views / users.max(1.0)) },
        ]
    });
    view! {
        <Card class="w-full max-w-2xl">
            <CardHeader>
                <CardTitle>"Users and pageviews"</CardTitle>
                <CardDescription>"With a ratio worked out per day"</CardDescription>
            </CardHeader>
            <CardContent>
                <LineChart data=rows aria_label="Users and pageviews in October 2026">
                    <Grid horizontal=true />
                    <Line data_key="users" label="Users" />
                    <Line data_key="pageviews" label="Pageviews" stroke="var(--chart-3)" />
                    <XAxis />
                    <YAxis />
                    <ChartTooltip rows=lines />
                </LineChart>
            </CardContent>
        </Card>
    }
}
// </rows>

// <panel>
fn panel() -> impl IntoView {
    let rows = Row::daily((2026, 10, 1), &[
        ("users", &[1470.0, 1547.0, 1703.0, 1588.0, 1542.0, 1335.0, 1225.0, 1409.0, 1618.0, 1705.0, 1752.0, 1821.0, 1653.0, 1500.0, 1441.0, 1430.0, 1599.0, 1804.0, 1863.0, 1914.0, 1640.0]),
        ("pageviews", &[3753.0, 4133.0, 4386.0, 4161.0, 3891.0, 3821.0, 3612.0, 3908.0, 4230.0, 4577.0, 4801.0, 4576.0, 4433.0, 3870.0, 3570.0, 3821.0, 4619.0, 4865.0, 4823.0, 4823.0, 4428.0]),
    ]);
    let panel = Callback::new(|(row, index): (Row, usize)| {
        let users = row.get("users").unwrap_or(0.0);
        view! {
            <TooltipHeader>{format!("Day {}: {}", index + 1, row.name())}</TooltipHeader>
            <TooltipDetail label="Users" value=format_number(users) color="var(--chart-1)" />
            <TooltipDetail label="Goal" value="1,500" />
            <p class="mt-1.5 border-t border-border pt-1.5 text-muted-foreground">{if users >= 1500.0 { "Goal met" } else { "Below goal" }}</p>
        }
        .into_any()
    });
    view! {
        <Card class="w-full max-w-2xl">
            <CardHeader>
                <CardTitle>"Users against a goal"</CardTitle>
                <CardDescription>"A panel that says whether the day met its goal"</CardDescription>
            </CardHeader>
            <CardContent>
                <LineChart data=rows aria_label="Users and pageviews in October 2026">
                    <Grid horizontal=true />
                    <Line data_key="users" label="Users" />
                    <Line data_key="pageviews" label="Pageviews" stroke="var(--chart-3)" />
                    <XAxis />
                    <YAxis />
                    <ChartTooltip content=panel class="min-w-44" />
                </LineChart>
            </CardContent>
        </Card>
    }
}
// </panel>

// <pinned>
fn pinned() -> impl IntoView {
    let rows = Row::daily((2026, 10, 1), &[
        ("users", &[1470.0, 1547.0, 1703.0, 1588.0, 1542.0, 1335.0, 1225.0, 1409.0, 1618.0, 1705.0, 1752.0, 1821.0, 1653.0, 1500.0, 1441.0, 1430.0, 1599.0, 1804.0, 1863.0, 1914.0, 1640.0]),
        ("pageviews", &[3753.0, 4133.0, 4386.0, 4161.0, 3891.0, 3821.0, 3612.0, 3908.0, 4230.0, 4577.0, 4801.0, 4576.0, 4433.0, 3870.0, 3570.0, 3821.0, 4619.0, 4865.0, 4823.0, 4823.0, 4428.0]),
    ]);
    view! {
        <Card class="w-full max-w-2xl">
            <CardHeader>
                <CardTitle>"Users and pageviews"</CardTitle>
                <CardDescription>"Click a day to pin it, click again to release"</CardDescription>
            </CardHeader>
            <CardContent>
                <LineChart data=rows aria_label="Users and pageviews in October 2026">
                    <Grid horizontal=true />
                    <Line data_key="users" label="Users" />
                    <Line data_key="pageviews" label="Pageviews" stroke="var(--chart-3)" />
                    <XAxis />
                    <YAxis />
                    <ChartTooltip pinnable=true />
                </LineChart>
            </CardContent>
        </Card>
    }
}
// </pinned>

// <synced>
fn synced() -> impl IntoView {
    let rows = Signal::stored(Row::daily((2026, 10, 1), &[
        ("users", &[1470.0, 1547.0, 1703.0, 1588.0, 1542.0, 1335.0, 1225.0, 1409.0, 1618.0, 1705.0, 1752.0, 1821.0, 1653.0, 1500.0, 1441.0, 1430.0, 1599.0, 1804.0, 1863.0, 1914.0, 1640.0]),
        ("pageviews", &[3753.0, 4133.0, 4386.0, 4161.0, 3891.0, 3821.0, 3612.0, 3908.0, 4230.0, 4577.0, 4801.0, 4576.0, 4433.0, 3870.0, 3570.0, 3821.0, 4619.0, 4865.0, 4823.0, 4823.0, 4428.0]),
    ]));
    view! {
        <div class="grid w-full max-w-3xl gap-6 sm:grid-cols-2">
            <div class="grid gap-2">
                <p class="text-xs text-muted-foreground">"Users"</p>
                <LineChart data=rows sync_id="tooltip-page" aspect_ratio="16 / 10" aria_label="Users per day">
                    <Grid horizontal=true />
                    <Line data_key="users" label="Users" stroke="var(--chart-1)" />
                    <XAxis num_ticks=3 />
                    <YAxis />
                    <ChartTooltip />
                </LineChart>
            </div>
            <div class="grid gap-2">
                <p class="text-xs text-muted-foreground">"Pageviews"</p>
                <LineChart data=rows sync_id="tooltip-page" aspect_ratio="16 / 10" aria_label="Pageviews per day">
                    <Grid horizontal=true />
                    <Line data_key="pageviews" label="Pageviews" stroke="var(--chart-3)" />
                    <XAxis num_ticks=3 />
                    <YAxis />
                    <ChartTooltip />
                </LineChart>
            </div>
        </div>
    }
}
// </synced>

// <price>
fn price() -> impl IntoView {
    // candles(n) is this page's sample data: n days of open, high, low, close and volume.
    let rows = candles(44);
    view! {
        <Card class="w-full max-w-2xl">
            <CardHeader>
                <CardTitle>"Daily price"</CardTitle>
                <CardDescription>"The price under the pointer, on the axis"</CardDescription>
            </CardHeader>
            <CardContent>
                <CandlestickChart data=rows aria_label="Daily price with a price crosshair">
                    <Grid horizontal=true />
                    <Candlestick />
                    <XAxis />
                    <YAxis orientation=AxisSide::Right width=54.0 format_value=|value| format!("${value:.0}") />
                    <ChartCrosshair prefix="$" format_value=|value| format!("{value:.2}") />
                    <ChartTooltip format_value=|value| format!("${value:.2}") />
                </CandlestickChart>
            </CardContent>
        </Card>
    }
}
// </price>

// <animation>
fn animation() -> impl IntoView {
    let rows = Signal::stored(Row::daily((2026, 10, 1), &[
        ("users", &[1470.0, 1547.0, 1703.0, 1588.0, 1542.0, 1335.0, 1225.0, 1409.0, 1618.0, 1705.0, 1752.0, 1821.0, 1653.0, 1500.0, 1441.0, 1430.0, 1599.0, 1804.0, 1863.0, 1914.0, 1640.0]),
        ("pageviews", &[3753.0, 4133.0, 4386.0, 4161.0, 3891.0, 3821.0, 3612.0, 3908.0, 4230.0, 4577.0, 4801.0, 4576.0, 4433.0, 3870.0, 3570.0, 3821.0, 4619.0, 4865.0, 4823.0, 4823.0, 4428.0]),
    ]));
    view! {
        <div class="grid w-full max-w-3xl gap-6 sm:grid-cols-2">
            <div class="grid gap-2">
                <p class="text-xs text-muted-foreground">"No glide: animation_duration=0.0"</p>
                <LineChart data=rows aspect_ratio="16 / 10" aria_label="Users per day">
                    <Grid horizontal=true />
                    <Line data_key="users" label="Users" stroke="var(--chart-1)" />
                    <XAxis num_ticks=3 />
                    <YAxis />
                    <ChartTooltip animation_duration=0.0 />
                </LineChart>
            </div>
            <div class="grid gap-2">
                <p class="text-xs text-muted-foreground">"A slow glide: animation_duration=320.0"</p>
                <LineChart data=rows aspect_ratio="16 / 10" aria_label="Users per day">
                    <Grid horizontal=true />
                    <Line data_key="users" label="Users" stroke="var(--chart-1)" />
                    <XAxis num_ticks=3 />
                    <YAxis />
                    <ChartTooltip animation_duration=320.0 />
                </LineChart>
            </div>
        </div>
    }
}
// </animation>
