use crate::site::Doc;
use crate::ui::bar_chart::{Bar, BarChart, BarColumnTrack, BarDepthBack, BarDepthFront, BarDepthProvider, BarPulse, BarSquares, BarXAxis, BarYAxis, ValueLabelPosition};
use crate::ui::button::{Button, Size, Variant};
use crate::ui::card::{Card, CardAction, CardContent, CardDescription, CardHeader, CardTitle};
use crate::ui::charts::{ChartTooltip, Grid, Orientation, Row, Status};
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "bar-chart",
    group: "Cartesian",
    title: "Bar Chart",
    icon: crate::icons::CHART_COLUMN,
    summary: "Compare categories side by side, grouped or stacked, upright or horizontal. Values can sit in the bars, and the hovered row dims the rest.",
    intro: "A bar chart compares amounts across categories. `BarChart` gives every row a slot, and each `Bar` inside it is one series: several sit side by side in a slot, or stack when the chart is `stacked`. `BarXAxis` and `BarYAxis` are the kit's axes under bar names: on a horizontal chart the y axis prints the categories and the x axis the values.",
    file: "src/ui/bar_chart.rs",
    source: include_str!("../ui/bar_chart.rs"),
    depends: &[],
    extra_files: &[
        ("src/ui/charts.rs", include_str!("../ui/charts.rs")),
        ("src/ui/chart_frame.rs", include_str!("../ui/chart_frame.rs")),
        ("src/ui/chart_plot.rs", include_str!("../ui/chart_plot.rs")),
        ("src/ui/class.rs", include_str!("../ui/class.rs")),
    ],
    crates: &["cargo add leptos --features csr", crate::site::CHART_WEB],
    usage: "use crate::ui::bar_chart::{Bar, BarChart, BarXAxis, BarYAxis};
use crate::ui::charts::{ChartTooltip, Grid, Row};

// A category row is a name and a number per series.
let rows = Row::categories(&[\"Jan\", \"Feb\", \"Mar\", \"Apr\"], &[
    (\"desktop\", &[310.0, 365.0, 290.0, 410.0]),
    (\"mobile\", &[190.0, 240.0, 215.0, 260.0]),
]);

view! {
    <BarChart data=rows aria_label=\"Orders by month\">
        <Grid horizontal=true />
        <Bar data_key=\"desktop\" label=\"Desktop\" />
        <Bar data_key=\"mobile\" label=\"Mobile\" fill=\"var(--chart-3)\" />
        <BarXAxis />
        <BarYAxis />
        <ChartTooltip />
    </BarChart>
}",
    a11y: "The chart is announced as an image named by `aria_label`; add `aria_description` for the takeaway, since a screen reader can't see the shape of the data. It takes focus, and the arrow keys walk the rows with the tooltip following. With reduced motion the entrance is skipped and scales jump to their new range.",
    keys: &[("Tab", "Moves focus to the chart."), ("ArrowRight", "Moves to the next row. ArrowDown does the same."), ("ArrowLeft", "Moves to the previous row. ArrowUp does the same."), ("Home", "Jumps to the first row in view."), ("End", "Jumps to the last row in view."), ("Escape", "Clears the hovered row and any selection.")],
    demos: &[
        ("grouped", "Grouped and stacked", "Every `Bar` is a series, and the series sit side by side in each category, `bar_gap` pixels apart (4). Add `stacked` to the chart to stack them instead, and `stack_gap` for a gap between the segments."),
        ("horizontal", "Horizontal bars", "Set `orientation` to Horizontal and the categories move to the y axis. `BarYAxis` prints their names; give it the `width` long names need."),
        ("values", "Values in the bars", "`show_value` writes each value in its bar. A label that doesn't fit is left out, and the check runs again on resize, so a narrow chart shows fewer. `value_label_formatter` prints them and `value_label_position` places them: Inside at the bar's end, Center, or Outside past it."),
        ("negative", "Negative values", "Negative values grow down from zero with no extra props. Pass `highlight_row_values=vec![0.0]` to the `Grid` to draw the baseline heavier than the other rows."),
        ("squares", "Squares", "`BarSquares` draws each bar as a column of rounded squares, and `gradient` fades them from the baseline up. `BarColumnTrack`, written first, fills the rest of each column with a faint track."),
        ("depth", "3D bars", "Wrap a `Bar` in `BarDepthProvider` with `BarDepthBack` before it and `BarDepthFront` after it for a side face, a top face and a glass front. `BarPulse` marks one row, such as the current month."),
        ("linked", "Linked charts", "Bar charts take `sync_id` like line charts: two charts with the same id highlight the same category together. One `active_index` signal given to several charts does the same and lets you set the focus from outside."),
        ("loading", "Loading state", "Pass `status` as `Status::Loading` and the bars become pulsing placeholders: eight of them when there are no rows yet. Switch to Ready and the data appears on the same chart. When there is nothing to pass at all, render `BarChartLoading` in its place."),
    ],
    demo_source: include_str!("bar_chart.rs"),
    render,
    api: &[
        (
            "BarChart",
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
                ("sync_id", "&'static str", "\"\"", "Charts with the same id share one hovered row."),
                ("sync_y", "bool", "false", "With `sync_id`, puts the charts on one y scale."),
                ("active_index", "Option<RwSignal<Option<usize>>>", "None", "The hovered row, to read or to set from outside."),
                ("on_active_index_change", "Option<Callback<Option<usize>>>", "None", "Runs when the hovered row changes."),
                ("aria_label", "String", "\"Chart\"", "The chart's name for screen readers."),
                ("aria_description", "String", "\"\"", "The takeaway, for screen readers."),
                ("orientation", "Orientation", "Vertical", "Horizontal puts the rows on the y axis."),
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
            "Bar",
            &[
                ("data_key", "&'static str", "required", "The key it reads from each row."),
                ("label", "String", "\"\"", "The series' name in the tooltip."),
                ("fill", "String", "var(--chart-1)", "The bars' color."),
                ("row_fill", "Option<Callback<Row, String>>", "None", "Overrides the fill for each row."),
                ("highlighted_index", "Option<usize>", "None", "Keeps a dashed outline on this row."),
                ("radius", "f64", "4.0", "The corners' radius."),
                ("y_axis_id", "&'static str", "\"left\"", "The scale it is measured on."),
                ("faded_opacity", "f64", "0.3", "The other bars' opacity while one row is hovered."),
                ("show_value", "bool", "false", "Writes each value on its bar. Values that don't fit are left out."),
                ("value_label_formatter", "Option<fn(f64) -> String>", "None", "Prints a value label."),
                ("value_label", "Option<Callback<Row, String>>", "None", "Reads label text from the whole row."),
                ("show_category_label", "bool", "false", "Places the category name at the start of each horizontal bar."),
                ("value_label_position", "ValueLabelPosition", "Inside", "Inside at the bar's end, Center, or Outside past it."),
                ("value_label_color", "String", "var(--background)", "The color of labels inside a bar."),
                ("animate", "bool", "true", "Whether the bars grow from the baseline on entry."),
            ],
        ),
        (
            "BarSquares",
            &[
                ("data_key", "&'static str", "required", "The key it reads from each row."),
                ("label", "String", "\"\"", "The series' name in the tooltip."),
                ("fill", "String", "var(--chart-1)", "The squares' color."),
                ("square_gap", "f64", "2.0", "Pixels between two squares."),
                ("gradient", "bool", "false", "Fades the squares from the baseline to the top of each column."),
                ("y_axis_id", "&'static str", "\"left\"", "The scale it is measured on."),
                ("faded_opacity", "f64", "0.3", "The other columns' opacity while one row is hovered."),
            ],
        ),
        (
            "BarColumnTrack",
            &[
                ("fill", "String", "var(--muted-foreground)", "The track's color."),
                ("fill_opacity", "f64", "0.1", "The track's opacity."),
                ("radius", "f64", "4.0", "The corners' radius."),
            ],
        ),
        (
            "BarDepthProvider",
            &[
                ("depth", "f64", "8.0", "How far the bars reach back, in pixels."),
                ("children", "Children", "required", "`BarDepthBack`, the bars, `BarDepthFront`."),
            ],
        ),
        (
            "BarPulse",
            &[
                ("index", "usize", "required", "The row to mark."),
                ("stroke", "String", "var(--foreground)", "The outline's color."),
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
        (
            "BarChartLoading",
            &[
                ("label", "String", "\"\"", "A short line of text over the skeleton."),
                ("aspect_ratio", "&'static str", "\"2 / 1\"", "The skeleton's shape."),
                ("class", "String", "\"\"", "Extra classes for the container."),
            ],
        ),
    ],
};

demos!(hero, grouped, horizontal, values, negative, squares, depth, linked, loading);

// <hero>
fn hero() -> impl IntoView {
    let rows = Row::categories(&["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug"], &[
        ("desktop", &[327.0, 431.0, 370.0, 255.0, 235.0, 361.0, 439.0, 398.0]),
        ("mobile", &[168.0, 259.0, 222.0, 136.0, 251.0, 320.0, 262.0, 189.0]),
    ]);
    view! {
        <Card class="w-full max-w-2xl">
            <CardHeader>
                <CardTitle>"Bar Chart"</CardTitle>
                <CardDescription>"Desktop and mobile orders by month"</CardDescription>
            </CardHeader>
            <CardContent>
                <BarChart data=rows aria_label="Desktop and mobile orders by month">
                    <Grid horizontal=true />
                    <Bar data_key="desktop" label="Desktop" />
                    <Bar data_key="mobile" label="Mobile" fill="var(--chart-3)" />
                    <BarXAxis />
                    <BarYAxis />
                    <ChartTooltip />
                </BarChart>
            </CardContent>
        </Card>
    }
}
// </hero>

// <grouped>
fn grouped() -> impl IntoView {
    let rows = Signal::stored(Row::categories(&["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug"], &[
        ("desktop", &[327.0, 431.0, 370.0, 255.0, 235.0, 361.0, 439.0, 398.0]),
        ("mobile", &[168.0, 259.0, 222.0, 136.0, 251.0, 320.0, 262.0, 189.0]),
    ]));
    view! {
        <div class="grid w-full max-w-3xl gap-4 sm:grid-cols-2">
            {[(false, "Grouped"), (true, "Stacked")]
                .into_iter()
                .map(|(stacked, name)| {
                    view! {
                        <div class="rounded-xl border border-border p-4">
                            <p class="mb-3 text-sm font-medium">{name}</p>
                            <BarChart data=rows stacked=stacked stack_gap=2.0 aspect_ratio="4 / 3" aria_label=format!("{name} orders by month")>
                                <Grid horizontal=true />
                                <Bar data_key="desktop" label="Desktop" />
                                <Bar data_key="mobile" label="Mobile" fill="var(--chart-3)" />
                                <BarXAxis />
                                <ChartTooltip />
                            </BarChart>
                        </div>
                    }
                })
                .collect_view()}
        </div>
    }
}
// </grouped>

// <horizontal>
fn horizontal() -> impl IntoView {
    let rows = Row::categories(&["/pricing", "/docs/install", "/blog/launch", "/changelog", "/docs/theming", "/careers"], &[("views", &[18400.0, 14200.0, 11800.0, 7600.0, 6900.0, 3100.0])]);
    view! {
        <Card class="w-full max-w-2xl">
            <CardHeader>
                <CardTitle>"Top pages"</CardTitle>
                <CardDescription>"Views this week"</CardDescription>
            </CardHeader>
            <CardContent>
                <BarChart data=rows orientation=Orientation::Horizontal aspect_ratio="16 / 10" aria_label="Page views this week by page">
                    <Grid vertical=true />
                    <Bar data_key="views" label="Views" />
                    <BarXAxis />
                    <BarYAxis width=108.0 />
                    <ChartTooltip />
                </BarChart>
            </CardContent>
        </Card>
    }
}
// </horizontal>

// <values>
fn values() -> impl IntoView {
    let rows = Row::categories(&["Q1", "Q2", "Q3", "Q4"], &[("last", &[412.0, 468.0, 455.0, 530.0]), ("this", &[498.0, 541.0, 577.0, 640.0])]);
    view! {
        <Card class="w-full max-w-2xl">
            <CardHeader>
                <CardTitle>"Revenue by quarter"</CardTitle>
                <CardDescription>"In thousands of dollars"</CardDescription>
            </CardHeader>
            <CardContent>
                <BarChart data=rows aria_label="Revenue by quarter for two years">
                    <Grid horizontal=true />
                    <Bar data_key="last" label="2025" fill="var(--chart-2)" show_value=true value_label_formatter=|value| format!("{value:.0}k") />
                    <Bar data_key="this" label="2026" fill="var(--chart-4)" show_value=true value_label_position=ValueLabelPosition::Outside value_label_formatter=|value| format!("{value:.0}k") />
                    <BarXAxis />
                    <ChartTooltip />
                </BarChart>
            </CardContent>
        </Card>
    }
}
// </values>

// <negative>
fn negative() -> impl IntoView {
    let rows = Row::categories(&["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug"], &[("net", &[42.0, 65.0, -18.0, 23.0, -37.0, -9.0, 51.0, 74.0])]);
    view! {
        <Card class="w-full max-w-2xl">
            <CardHeader>
                <CardTitle>"Net new customers"</CardTitle>
                <CardDescription>"Sign-ups minus cancellations"</CardDescription>
            </CardHeader>
            <CardContent>
                <BarChart data=rows aria_label="Net new customers by month">
                    <Grid horizontal=true highlight_row_values=vec![0.0] />
                    <Bar data_key="net" label="Net new" />
                    <BarXAxis />
                    <BarYAxis />
                    <ChartTooltip />
                </BarChart>
            </CardContent>
        </Card>
    }
}
// </negative>

// <squares>
fn squares() -> impl IntoView {
    let rows = Row::categories(&["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"], &[("commits", &[34.0, 48.0, 41.0, 56.0, 38.0, 12.0, 7.0])]);
    view! {
        <Card class="w-full max-w-2xl">
            <CardHeader>
                <CardTitle>"Commits"</CardTitle>
                <CardDescription>"By weekday"</CardDescription>
            </CardHeader>
            <CardContent>
                <BarChart data=rows aria_label="Commits by weekday">
                    <BarColumnTrack />
                    <BarSquares data_key="commits" label="Commits" gradient=true />
                    <BarXAxis />
                    <ChartTooltip />
                </BarChart>
            </CardContent>
        </Card>
    }
}
// </squares>

// <depth>
fn depth() -> impl IntoView {
    let rows = Row::categories(&["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug"], &[("shipments", &[509.0, 626.0, 611.0, 549.0, 498.0, 601.0, 738.0, 743.0])]);
    view! {
        <Card class="w-full max-w-2xl">
            <CardHeader>
                <CardTitle>"Shipments"</CardTitle>
                <CardDescription>"This month marked"</CardDescription>
            </CardHeader>
            <CardContent>
                <BarChart data=rows aria_label="Shipments by month, with August marked">
                    <Grid horizontal=true />
                    <BarDepthProvider depth=9.0>
                        <BarDepthBack />
                        <Bar data_key="shipments" label="Shipments" radius=0.0 />
                        <BarDepthFront />
                    </BarDepthProvider>
                    <BarPulse index=7 />
                    <BarXAxis />
                    <ChartTooltip />
                </BarChart>
            </CardContent>
        </Card>
    }
}
// </depth>

// <linked>
fn linked() -> impl IntoView {
    let rows = Signal::stored(Row::categories(&["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug"], &[
        ("orders", &[858.0, 1036.0, 988.0, 848.0, 742.0, 924.0, 1111.0, 1090.0]),
        ("returns", &[69.0, 74.0, 70.0, 54.0, 61.0, 86.0, 70.0, 54.0]),
    ]));
    view! {
        <div class="grid w-full max-w-3xl gap-4 sm:grid-cols-2">
            {[("orders", "Orders", "var(--chart-1)"), ("returns", "Returns", "var(--chart-4)")]
                .into_iter()
                .map(|(key, name, color)| {
                    view! {
                        <div class="rounded-xl border border-border p-4">
                            <p class="mb-3 text-sm font-medium">{name}</p>
                            <BarChart data=rows sync_id="orders-and-returns" aspect_ratio="4 / 3" aria_label=format!("{name} by month")>
                                <Grid horizontal=true />
                                <Bar data_key=key label=name fill=color />
                                <BarXAxis />
                                <ChartTooltip />
                            </BarChart>
                        </div>
                    }
                })
                .collect_view()}
        </div>
    }
}
// </linked>

// <loading>
fn loading() -> impl IntoView {
    let status = RwSignal::new(Status::Loading);
    let rows = Row::categories(&["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug"], &[
        ("desktop", &[327.0, 431.0, 370.0, 255.0, 235.0, 361.0, 439.0, 398.0]),
        ("mobile", &[168.0, 259.0, 222.0, 136.0, 251.0, 320.0, 262.0, 189.0]),
    ]);
    view! {
        <Card class="w-full max-w-2xl">
            <CardHeader>
                <CardTitle>"Orders"</CardTitle>
                <CardDescription>"Toggle the status"</CardDescription>
                <CardAction>
                    <Button variant=Variant::Outline size=Size::Sm on:click=move |_| status.update(|now| *now = if *now == Status::Loading { Status::Ready } else { Status::Loading })>
                        {move || if status.get() == Status::Loading { "Show data" } else { "Show loading" }}
                    </Button>
                </CardAction>
            </CardHeader>
            <CardContent>
                <BarChart data=rows status=status loading_label="Loading" aria_label="Orders by month">
                    <Grid horizontal=true />
                    <Bar data_key="desktop" label="Desktop" />
                    <BarXAxis />
                    <BarYAxis />
                    <ChartTooltip />
                </BarChart>
            </CardContent>
        </Card>
    }
}
// </loading>
