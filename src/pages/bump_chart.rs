use crate::site::Doc;
use crate::ui::bar_chart::BarXAxis;
use crate::ui::bump_chart::{Bump, BumpChart, BumpYAxis, RankBy};
use crate::ui::button::{Button, Size, Variant};
use crate::ui::card::{Card, CardAction, CardContent, CardDescription, CardHeader, CardTitle};
use crate::ui::chart_frame::{ChartLegend, ChartLegendHoverProvider};
use crate::ui::charts::{ChartTooltip, Grid, Row, Status};
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "bump-chart",
    group: "Comparison",
    title: "Bump Chart",
    icon: crate::icons::CHART_COLUMN,
    summary: "Rankings over time. Pass the raw values and the chart ranks each period, largest or smallest first, then writes each series' name at the end of its line.",
    intro: "A bump chart shows who was ahead of whom, period by period, and throws the sizes away. Rows are periods, oldest first, with one number per series. `BumpChart` ranks each period's values and puts rank 1 at the top; each `Bump` is one series, a line through its ranks with a dot per period and its name at the end. A series with no value in a period sits out that period's ranking.",
    file: "src/ui/bump_chart.rs",
    source: include_str!("../ui/bump_chart.rs"),
    depends: &[],
    extra_files: &[
        ("src/ui/charts.rs", include_str!("../ui/charts.rs")),
        ("src/ui/chart_frame.rs", include_str!("../ui/chart_frame.rs")),
        ("src/ui/bar_chart.rs", include_str!("../ui/bar_chart.rs")),
        ("src/ui/chart_plot.rs", include_str!("../ui/chart_plot.rs")),
        ("src/ui/class.rs", include_str!("../ui/class.rs")),
    ],
    crates: &["cargo add leptos --features csr", crate::site::CHART_WEB],
    usage: "use crate::ui::bar_chart::BarXAxis;
use crate::ui::bump_chart::{Bump, BumpChart, BumpYAxis};
use crate::ui::charts::{ChartTooltip, Grid, Row};

let rows = Row::categories(&[\"2024\", \"2025\", \"2026\"], &[
    (\"python\", &[30.2, 33.0, 34.5]),
    (\"typescript\", &[29.0, 31.5, 36.0]),
    (\"java\", &[24.0, 22.5, 21.0]),
]);

view! {
    <BumpChart data=rows aria_label=\"Language rankings by year\">
        <Grid vertical=true />
        // Each Bump takes the next theme color unless you pass `color`.
        <Bump data_key=\"python\" label=\"Python\" />
        <Bump data_key=\"typescript\" label=\"TypeScript\" />
        <Bump data_key=\"java\" label=\"Java\" />
        <BarXAxis />
        <BumpYAxis />
        <ChartTooltip />
    </BumpChart>
}",
    a11y: "The chart is announced as an image named by `aria_label`; add `aria_description` for the takeaway, since a screen reader can't see the shape of the data. It takes focus, and the arrow keys walk the rows with the tooltip following. With reduced motion the entrance is skipped and scales jump to their new range.",
    keys: &[("Tab", "Moves focus to the chart."), ("ArrowRight", "Moves to the next row. ArrowDown does the same."), ("ArrowLeft", "Moves to the previous row. ArrowUp does the same."), ("Home", "Jumps to the first row in view."), ("End", "Jumps to the last row in view."), ("Escape", "Clears the hovered row and any selection.")],
    demos: &[
        ("rank", "Which way to rank", "By default the largest value ranks first. Set `rank_by` to Ascending when smaller is better, as with a response time or a price, or to None when your data already holds ranks. Ties keep the order you wrote the `Bump`s in."),
        ("legend", "Names or a legend", "Each line ends with its series' name in the line's color, and the right margin leaves room for it. With many series or long names, pass `show_labels=false` and put a `ChartLegend` beside the chart instead. Inside a `ChartLegendHoverProvider`, hovering a legend row dims every other series."),
        ("loading", "Loading state", "Pass `status` as `Status::Loading` while the rows are on their way: the marks step aside for the grid's shimmer and `loading_label`, and the chart ignores the pointer. Switch to Ready and the data appears on the same chart."),
    ],
    demo_source: include_str!("bump_chart.rs"),
    render,
    api: &[
        (
            "BumpChart",
            &[
                ("data", "Signal<Vec<Row>>", "required", "The rows, one per category."),
                ("rank_by", "RankBy", "Descending", "Descending ranks the largest value first, Ascending the smallest; None takes the values as ranks."),
                ("show_labels", "bool", "true", "Writes each series' name at the end of its line."),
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
            "Bump",
            &[
                ("data_key", "&'static str", "required", "The key it reads from each row."),
                ("label", "String", "\"\"", "The series' name in the tooltip."),
                ("color", "Option<String>", "the next theme color", "The line's color."),
                ("stroke_width", "f64", "3.0", "The line's width."),
            ],
        ),
        (
            "BumpYAxis",
            &[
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
            "BarXAxis",
            &[
                ("num_ticks", "Option<usize>", "None", "How many labels to print. Left out, it follows the chart's width."),
                ("labels", "Vec<String>", "[]", "Labels to print in place of the rows' own, one per row."),
                ("format_value", "Option<fn(f64) -> String>", "None", "Prints an x value: a date in milliseconds, or a value on a horizontal chart."),
                ("show_all_labels", "bool", "false", "Prints every row's label, however crowded."),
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

demos!(hero, rank, legend, loading);

// <hero>
fn hero() -> impl IntoView {
    let rows = Row::categories(&["2021", "2022", "2023", "2024", "2025", "2026"], &[
        ("python", &[28.0, 29.5, 31.0, 30.2, 33.0, 34.5]),
        ("typescript", &[18.0, 21.0, 24.5, 29.0, 31.5, 36.0]),
        ("java", &[30.0, 28.0, 26.0, 24.0, 22.5, 21.0]),
        ("go", &[9.0, 11.0, 12.5, 14.0, 17.0, 18.5]),
        ("rust", &[4.0, 6.0, 9.0, 13.0, 17.5, 22.0]),
    ]);
    view! {
        <Card class="w-full max-w-2xl">
            <CardHeader>
                <CardTitle>"Bump Chart"</CardTitle>
                <CardDescription>"Languages ranked by share of new repositories"</CardDescription>
            </CardHeader>
            <CardContent>
                <BumpChart data=rows aria_label="Languages ranked by share of new repositories, 2021 to 2026">
                    <Grid vertical=true />
                    <Bump data_key="python" label="Python" />
                    <Bump data_key="typescript" label="TypeScript" />
                    <Bump data_key="java" label="Java" />
                    <Bump data_key="go" label="Go" />
                    <Bump data_key="rust" label="Rust" />
                    <BarXAxis />
                    <BumpYAxis />
                    <ChartTooltip format_value=|value| format!("{value:.1}%") />
                </BumpChart>
            </CardContent>
        </Card>
    }
}
// </hero>

// <rank>
fn rank() -> impl IntoView {
    let rows = Row::categories(&["Jul", "Aug", "Sep", "Oct", "Nov"], &[
        ("north", &[182.0, 176.0, 168.0, 171.0, 150.0]),
        ("acme", &[164.0, 170.0, 174.0, 158.0, 161.0]),
        ("globex", &[210.0, 188.0, 162.0, 166.0, 172.0]),
        ("initech", &[195.0, 199.0, 190.0, 204.0, 187.0]),
    ]);
    view! {
        <Card class="w-full max-w-2xl">
            <CardHeader>
                <CardTitle>"Fastest API"</CardTitle>
                <CardDescription>"Median response time, lower is better"</CardDescription>
            </CardHeader>
            <CardContent>
                <BumpChart data=rows rank_by=RankBy::Ascending aria_label="Providers ranked by median response time, fastest first">
                    <Grid vertical=true />
                    <Bump data_key="north" label="Northwind" />
                    <Bump data_key="acme" label="Acme" />
                    <Bump data_key="globex" label="Globex" />
                    <Bump data_key="initech" label="Initech" />
                    <BarXAxis />
                    <BumpYAxis />
                    <ChartTooltip format_value=|value| format!("{value:.0} ms") />
                </BumpChart>
            </CardContent>
        </Card>
    }
}
// </rank>

// <legend>
fn legend() -> impl IntoView {
    let rows = Row::categories(&["2021", "2022", "2023", "2024", "2025", "2026"], &[
        ("python", &[28.0, 29.5, 31.0, 30.2, 33.0, 34.5]),
        ("typescript", &[18.0, 21.0, 24.5, 29.0, 31.5, 36.0]),
        ("java", &[30.0, 28.0, 26.0, 24.0, 22.5, 21.0]),
        ("go", &[9.0, 11.0, 12.5, 14.0, 17.0, 18.5]),
        ("rust", &[4.0, 6.0, 9.0, 13.0, 17.5, 22.0]),
    ]);
    view! {
        <ChartLegendHoverProvider>
            <div class="flex w-full max-w-2xl flex-col gap-3 rounded-xl border border-border p-4 sm:flex-row sm:items-center">
                <BumpChart data=rows show_labels=false class="min-w-0 flex-1" aria_label="Languages ranked by share of new repositories">
                    <Grid vertical=true />
            <Bump data_key="python" label="Python" />
            <Bump data_key="typescript" label="TypeScript" />
            <Bump data_key="java" label="Java" />
            <Bump data_key="go" label="Go" />
            <Bump data_key="rust" label="Rust" />
                    <BarXAxis />
                    <BumpYAxis />
                    <ChartTooltip />
                </BumpChart>
                <ChartLegend
                    vertical=true
                    items=["Python", "TypeScript", "Java", "Go", "Rust"].into_iter().enumerate().map(|(i, name)| (name.to_string(), format!("var(--chart-{})", i % 5 + 1))).collect()
                />
            </div>
        </ChartLegendHoverProvider>
    }
}
// </legend>

// <loading>
fn loading() -> impl IntoView {
    let status = RwSignal::new(Status::Loading);
    let rows = Row::categories(&["2021", "2022", "2023", "2024", "2025", "2026"], &[
        ("python", &[28.0, 29.5, 31.0, 30.2, 33.0, 34.5]),
        ("typescript", &[18.0, 21.0, 24.5, 29.0, 31.5, 36.0]),
        ("java", &[30.0, 28.0, 26.0, 24.0, 22.5, 21.0]),
        ("go", &[9.0, 11.0, 12.5, 14.0, 17.0, 18.5]),
        ("rust", &[4.0, 6.0, 9.0, 13.0, 17.5, 22.0]),
    ]);
    view! {
        <Card class="w-full max-w-2xl">
            <CardHeader>
                <CardTitle>"Language rankings"</CardTitle>
                <CardDescription>"Toggle the status"</CardDescription>
                <CardAction>
                    <Button variant=Variant::Outline size=Size::Sm on:click=move |_| status.update(|now| *now = if *now == Status::Loading { Status::Ready } else { Status::Loading })>
                        {move || if status.get() == Status::Loading { "Show data" } else { "Show loading" }}
                    </Button>
                </CardAction>
            </CardHeader>
            <CardContent>
                <BumpChart data=rows status=status loading_label="Loading" aria_label="Language rankings by year">
                    <Grid vertical=true />
                    <Bump data_key="python" label="Python" />
                    <Bump data_key="typescript" label="TypeScript" />
                    <Bump data_key="java" label="Java" />
                    <Bump data_key="go" label="Go" />
                    <Bump data_key="rust" label="Rust" />
                    <BarXAxis />
                    <BumpYAxis />
                </BumpChart>
            </CardContent>
        </Card>
    }
}
// </loading>
