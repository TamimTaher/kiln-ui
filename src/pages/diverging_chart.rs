use crate::site::Doc;
use crate::ui::button::{Button, Size, Variant};
use crate::ui::card::{Card, CardAction, CardContent, CardDescription, CardHeader, CardTitle};
use crate::ui::chart_frame::{ChartLegend, ChartLegendHoverProvider};
use crate::ui::charts::{ChartTooltip, Grid, Row, Status, XAxis, YAxis};
use crate::ui::diverging_chart::{DivergingBarChart, DivergingLabels, DivergingSegment};
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "diverging-chart",
    group: "Comparison",
    title: "Diverging Bar Chart",
    icon: crate::icons::CHART_COLUMN,
    summary: "Survey answers on a scale, disagreement left of the center line and agreement right. The neutral answer splits across the line.",
    intro: "A diverging bar chart lines every row up on its neutral point, so the eye compares how far each bar leans rather than where it ends. `DivergingBarChart` draws one horizontal bar per row from counts it turns into shares. Each `DivergingSegment` is one answer, written in scale order from the most negative to the most positive, and `DivergingLabels` prints each segment's share inside it where there is room.",
    file: "src/ui/diverging_chart.rs",
    source: include_str!("../ui/diverging_chart.rs"),
    depends: &[],
    extra_files: &[
        ("src/ui/charts.rs", include_str!("../ui/charts.rs")),
        ("src/ui/chart_frame.rs", include_str!("../ui/chart_frame.rs")),
        ("src/ui/chart_plot.rs", include_str!("../ui/chart_plot.rs")),
        ("src/ui/class.rs", include_str!("../ui/class.rs")),
    ],
    crates: &["cargo add leptos --features csr", crate::site::CHART_WEB],
    usage: "use crate::ui::charts::{ChartTooltip, Grid, Row, XAxis, YAxis};
use crate::ui::diverging_chart::{DivergingBarChart, DivergingLabels, DivergingSegment};

// One row per bar, with a count for each answer.
let rows = Row::categories(&[\"Easy to set up\", \"Fair pricing\"], &[
    (\"disagree\", &[45.0, 107.0]),
    (\"neutral\", &[52.0, 58.0]),
    (\"agree\", &[203.0, 135.0]),
]);

view! {
    <DivergingBarChart data=rows center=\"neutral\" aria_label=\"Survey answers by statement\">
        <Grid vertical=true />
        <DivergingSegment data_key=\"disagree\" label=\"Disagree\" fill=\"oklch(0.64 0.18 28)\" />
        <DivergingSegment data_key=\"neutral\" label=\"Neutral\" fill=\"var(--muted-foreground)\" />
        <DivergingSegment data_key=\"agree\" label=\"Agree\" />
        <DivergingLabels />
        <XAxis format_value=|value| format!(\"{:.0}%\", value.abs()) />
        <YAxis width=128.0 />
        <ChartTooltip />
    </DivergingBarChart>
}",
    a11y: "The chart is announced as an image named by `aria_label`; add `aria_description` for the takeaway, since a screen reader can't see the shape of the data. It takes focus, and the arrow keys walk the rows with the tooltip following. With reduced motion the entrance is skipped and scales jump to their new range.",
    keys: &[("Tab", "Moves focus to the chart."), ("ArrowRight", "Moves to the next row. ArrowDown does the same."), ("ArrowLeft", "Moves to the previous row. ArrowUp does the same."), ("Home", "Jumps to the first row in view."), ("End", "Jumps to the last row in view."), ("Escape", "Clears the hovered row and any selection.")],
    demos: &[
        ("center", "Where the center falls", "Pass the neutral answer's key as `center` and that segment is split in half across the line. Without `center`, an odd number of segments splits the middle one, and an even number puts the line between the two halves, as here with four answers and no neutral."),
        ("counts", "Shares or counts", "By default each bar shows shares of its own row, so every bar spans 100% and the axis reads in percent. `normalize=false` plots the raw counts instead, and bar lengths then follow each row's total."),
        ("legend", "With a legend", "Inside a `ChartLegendHoverProvider`, the chart and a `ChartLegend` share one hovered index: hovering a legend row or a segment lights that answer in every row. `on_hover_change` reports the same index if you want it elsewhere."),
        ("loading", "Loading state", "Pass `status` as `Status::Loading` while the rows are on their way: the marks step aside for the grid's shimmer and `loading_label`, and the chart ignores the pointer. Switch to Ready and the data appears on the same chart."),
    ],
    demo_source: include_str!("diverging_chart.rs"),
    render,
    api: &[
        (
            "DivergingBarChart",
            &[
                ("data", "Signal<Vec<Row>>", "required", "The rows, one per category."),
                ("center", "&'static str", "\"\"", "The neutral answer's key: that segment is split in half across the line."),
                ("normalize", "bool", "true", "Shows shares of each row; false plots the raw counts."),
                ("bar_size", "Option<f64>", "None", "The bars' thickness, in pixels."),
                ("radius", "f64", "3.0", "The radius of a bar's two outer ends."),
                ("on_hover_change", "Option<Callback<Option<usize>>>", "None", "Runs with the hovered answer's index, or `None`."),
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
            "DivergingSegment",
            &[
                ("data_key", "&'static str", "required", "The key it reads from each row."),
                ("label", "String", "\"\"", "The series' name in the tooltip."),
                ("fill", "Option<String>", "the next theme color", "The segment's color."),
            ],
        ),
        (
            "DivergingLabels",
            &[
                ("min_width", "f64", "30.0", "The narrowest segment that still gets a label, in pixels."),
                ("format_value", "Option<fn(f64) -> String>", "None", "Prints a share or a count."),
            ],
        ),
        (
            "ChartLegend",
            &[
                ("items", "Vec<(String, String)>", "required", "Each row's label and color, in the chart's order."),
                ("values", "Vec<String>", "[]", "A value to print after each label."),
                ("vertical", "bool", "false", "One row per line instead of a wrapping row."),
                ("class", "String", "\"\"", "Extra classes for the list."),
            ],
        ),
        (
            "ChartLegendHoverProvider",
            &[
                ("hover", "Option<RwSignal<Option<usize>>>", "None", "The shared index, to read or set it yourself."),
                ("children", "Children", "required", "The chart and its legend."),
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

demos!(hero, center, counts, legend, loading);

// <hero>
fn hero() -> impl IntoView {
    let rows = Row::categories(&["Easy to set up", "Good documentation", "Fast enough", "Fair pricing", "Would recommend"], &[
        ("strongly_disagree", &[14.0, 22.0, 9.0, 41.0, 12.0]),
        ("disagree", &[31.0, 48.0, 27.0, 66.0, 24.0]),
        ("neutral", &[52.0, 61.0, 44.0, 58.0, 39.0]),
        ("agree", &[128.0, 104.0, 141.0, 88.0, 133.0]),
        ("strongly_agree", &[75.0, 65.0, 79.0, 47.0, 92.0]),
    ]);
    view! {
        <Card class="w-full max-w-2xl">
            <CardHeader>
                <CardTitle>"Diverging Bar Chart"</CardTitle>
                <CardDescription>"300 customers, five statements"</CardDescription>
            </CardHeader>
            <CardContent>
                <DivergingBarChart data=rows center="neutral" aria_label="Survey answers by statement, from strongly disagree to strongly agree">
                    <Grid vertical=true />
                    <DivergingSegment data_key="strongly_disagree" label="Strongly disagree" fill="oklch(0.58 0.2 25)" />
                    <DivergingSegment data_key="disagree" label="Disagree" fill="oklch(0.74 0.12 30)" />
                    <DivergingSegment data_key="neutral" label="Neutral" fill="var(--muted-foreground)" />
                    <DivergingSegment data_key="agree" label="Agree" fill="var(--chart-1)" />
                    <DivergingSegment data_key="strongly_agree" label="Strongly agree" fill="var(--chart-3)" />
                    <DivergingLabels />
                    <XAxis format_value=|value| format!("{:.0}%", value.abs()) />
                    <YAxis width=132.0 />
                    <ChartTooltip />
                </DivergingBarChart>
            </CardContent>
        </Card>
    }
}
// </hero>

// <center>
fn center() -> impl IntoView {
    let rows = Row::categories(&["Easy to set up", "Good documentation", "Fast enough", "Fair pricing", "Would recommend"], &[
        ("strongly_disagree", &[14.0, 22.0, 9.0, 41.0, 12.0]),
        ("disagree", &[31.0, 48.0, 27.0, 66.0, 24.0]),
        ("neutral", &[52.0, 61.0, 44.0, 58.0, 39.0]),
        ("agree", &[128.0, 104.0, 141.0, 88.0, 133.0]),
        ("strongly_agree", &[75.0, 65.0, 79.0, 47.0, 92.0]),
    ]);
    view! {
        <Card class="w-full max-w-2xl">
            <CardHeader>
                <CardTitle>"Forced choice"</CardTitle>
                <CardDescription>"Four answers, the line between the halves"</CardDescription>
            </CardHeader>
            <CardContent>
                <DivergingBarChart data=rows aria_label="Survey answers by statement with no neutral option">
                    <Grid vertical=true highlight_row_values=vec![0.0] />
                    <DivergingSegment data_key="strongly_disagree" label="Strongly disagree" fill="oklch(0.58 0.2 25)" />
                    <DivergingSegment data_key="disagree" label="Disagree" fill="oklch(0.74 0.12 30)" />
                    <DivergingSegment data_key="agree" label="Agree" fill="var(--chart-1)" />
                    <DivergingSegment data_key="strongly_agree" label="Strongly agree" fill="var(--chart-3)" />
                    <DivergingLabels />
                    <XAxis format_value=|value| format!("{:.0}%", value.abs()) />
                    <YAxis width=132.0 />
                    <ChartTooltip />
                </DivergingBarChart>
            </CardContent>
        </Card>
    }
}
// </center>

// <counts>
fn counts() -> impl IntoView {
    let rows = Row::categories(&["Engineering", "Design", "Sales", "Support"], &[
        ("disagree", &[18.0, 4.0, 22.0, 9.0]),
        ("neutral", &[24.0, 6.0, 15.0, 12.0]),
        ("agree", &[96.0, 21.0, 41.0, 37.0]),
    ]);
    view! {
        <Card class="w-full max-w-2xl">
            <CardHeader>
                <CardTitle>"Answers by team"</CardTitle>
                <CardDescription>"Raw counts: the teams differ in size"</CardDescription>
            </CardHeader>
            <CardContent>
                <DivergingBarChart data=rows center="neutral" normalize=false aria_label="Survey answers by team, as counts">
                    <Grid vertical=true />
                    <DivergingSegment data_key="disagree" label="Disagree" fill="oklch(0.64 0.18 28)" />
                    <DivergingSegment data_key="neutral" label="Neutral" fill="var(--muted-foreground)" />
                    <DivergingSegment data_key="agree" label="Agree" fill="var(--chart-1)" />
                    <DivergingLabels />
                    <XAxis format_value=|value| format!("{:.0}", value.abs()) />
                    <YAxis width=96.0 />
                    <ChartTooltip />
                </DivergingBarChart>
            </CardContent>
        </Card>
    }
}
// </counts>

// <legend>
fn legend() -> impl IntoView {
    let rows = Row::categories(&["Easy to set up", "Good documentation", "Fast enough", "Fair pricing", "Would recommend"], &[
        ("strongly_disagree", &[14.0, 22.0, 9.0, 41.0, 12.0]),
        ("disagree", &[31.0, 48.0, 27.0, 66.0, 24.0]),
        ("neutral", &[52.0, 61.0, 44.0, 58.0, 39.0]),
        ("agree", &[128.0, 104.0, 141.0, 88.0, 133.0]),
        ("strongly_agree", &[75.0, 65.0, 79.0, 47.0, 92.0]),
    ]);
    view! {
        <ChartLegendHoverProvider>
            <div class="w-full max-w-2xl rounded-xl border border-border p-4">
                <DivergingBarChart data=rows center="neutral" aria_label="Survey answers by statement">
                    <Grid vertical=true />
                <DivergingSegment data_key="strongly_disagree" label="Strongly disagree" fill="oklch(0.58 0.2 25)" />
                <DivergingSegment data_key="disagree" label="Disagree" fill="oklch(0.74 0.12 30)" />
                <DivergingSegment data_key="neutral" label="Neutral" fill="var(--muted-foreground)" />
                <DivergingSegment data_key="agree" label="Agree" fill="var(--chart-1)" />
                <DivergingSegment data_key="strongly_agree" label="Strongly agree" fill="var(--chart-3)" />
                    <XAxis format_value=|value| format!("{:.0}%", value.abs()) />
                    <YAxis width=132.0 />
                    <ChartTooltip />
                </DivergingBarChart>
                <ChartLegend class="mt-3" items=vec![
            ("Strongly disagree".to_string(), "oklch(0.58 0.2 25)".to_string()),
            ("Disagree".to_string(), "oklch(0.74 0.12 30)".to_string()),
            ("Neutral".to_string(), "var(--muted-foreground)".to_string()),
            ("Agree".to_string(), "var(--chart-1)".to_string()),
            ("Strongly agree".to_string(), "var(--chart-3)".to_string()),
        ] />
            </div>
        </ChartLegendHoverProvider>
    }
}
// </legend>

// <loading>
fn loading() -> impl IntoView {
    let status = RwSignal::new(Status::Loading);
    let rows = Row::categories(&["Easy to set up", "Good documentation", "Fast enough", "Fair pricing", "Would recommend"], &[
        ("strongly_disagree", &[14.0, 22.0, 9.0, 41.0, 12.0]),
        ("disagree", &[31.0, 48.0, 27.0, 66.0, 24.0]),
        ("neutral", &[52.0, 61.0, 44.0, 58.0, 39.0]),
        ("agree", &[128.0, 104.0, 141.0, 88.0, 133.0]),
        ("strongly_agree", &[75.0, 65.0, 79.0, 47.0, 92.0]),
    ]);
    view! {
        <Card class="w-full max-w-2xl">
            <CardHeader>
                <CardTitle>"Survey"</CardTitle>
                <CardDescription>"Toggle the status"</CardDescription>
                <CardAction>
                    <Button variant=Variant::Outline size=Size::Sm on:click=move |_| status.update(|now| *now = if *now == Status::Loading { Status::Ready } else { Status::Loading })>
                        {move || if status.get() == Status::Loading { "Show data" } else { "Show loading" }}
                    </Button>
                </CardAction>
            </CardHeader>
            <CardContent>
                <DivergingBarChart data=rows center="neutral" status=status loading_label="Loading" aria_label="Survey answers by statement">
                    <Grid vertical=true />
                    <DivergingSegment data_key="strongly_disagree" label="Strongly disagree" fill="oklch(0.58 0.2 25)" />
                    <DivergingSegment data_key="disagree" label="Disagree" fill="oklch(0.74 0.12 30)" />
                    <DivergingSegment data_key="neutral" label="Neutral" fill="var(--muted-foreground)" />
                    <DivergingSegment data_key="agree" label="Agree" fill="var(--chart-1)" />
                    <DivergingSegment data_key="strongly_agree" label="Strongly agree" fill="var(--chart-3)" />
                    <XAxis format_value=|value| format!("{:.0}%", value.abs()) />
                    <YAxis width=132.0 />
                </DivergingBarChart>
            </CardContent>
        </Card>
    }
}
// </loading>
