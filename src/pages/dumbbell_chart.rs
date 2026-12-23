use crate::site::Doc;
use crate::ui::bar_chart::{BarXAxis, BarYAxis};
use crate::ui::button::{Button, Size, Variant};
use crate::ui::card::{Card, CardAction, CardContent, CardDescription, CardHeader, CardTitle};
use crate::ui::chart_frame::{ChartLegend, ChartLegendHoverProvider};
use crate::ui::charts::{ChartTooltip, Grid, Orientation, Row, Status};
use crate::ui::dumbbell_chart::{Dumbbell, DumbbellChart};
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "dumbbell-chart",
    group: "Comparison",
    title: "Dumbbell Chart",
    icon: crate::icons::CHART_COLUMN,
    summary: "Two values per category and the gap between them: before and after, budget against actual, two surveys. The value axis spans the values instead of starting at zero, so small gaps stay visible.",
    intro: "A dumbbell chart shows a pair of values per category as two dots joined by a bar, so the eye reads the gap. `DumbbellChart` is the kit's plot, lying on its side with the categories down the left unless you set `orientation`; `Dumbbell` reads each row's two values through `from` and `to` and draws both dots, the bar between them and the labels.",
    file: "src/ui/dumbbell_chart.rs",
    source: include_str!("../ui/dumbbell_chart.rs"),
    depends: &[],
    extra_files: &[
        ("src/ui/charts.rs", include_str!("../ui/charts.rs")),
        ("src/ui/chart_frame.rs", include_str!("../ui/chart_frame.rs")),
        ("src/ui/bar_chart.rs", include_str!("../ui/bar_chart.rs")),
        ("src/ui/chart_plot.rs", include_str!("../ui/chart_plot.rs")),
        ("src/ui/class.rs", include_str!("../ui/class.rs")),
    ],
    crates: &["cargo add leptos --features csr", crate::site::CHART_WEB],
    usage: "use crate::ui::bar_chart::{BarXAxis, BarYAxis};
use crate::ui::charts::{ChartTooltip, Grid, Row};
use crate::ui::dumbbell_chart::{Dumbbell, DumbbellChart};

let rows = Row::categories(&[\"North America\", \"Europe\"], &[(\"before\", &[62.0, 58.0]), (\"after\", &[71.0, 66.0])]);

view! {
    <DumbbellChart data=rows aria_label=\"Satisfaction before and after the redesign\">
        <Grid vertical=true />
        <Dumbbell from=\"before\" from_label=\"Before\" to=\"after\" to_label=\"After\" />
        <BarXAxis />
        <BarYAxis width=112.0 />
        <ChartTooltip />
    </DumbbellChart>
}",
    a11y: "The chart is announced as an image named by `aria_label`; add `aria_description` for the takeaway, since a screen reader can't see the shape of the data. It takes focus, and the arrow keys walk the rows with the tooltip following. With reduced motion the entrance is skipped and scales jump to their new range.",
    keys: &[("Tab", "Moves focus to the chart."), ("ArrowRight", "Moves to the next row. ArrowDown does the same."), ("ArrowLeft", "Moves to the previous row. ArrowUp does the same."), ("Home", "Jumps to the first row in view."), ("End", "Jumps to the last row in view."), ("Escape", "Clears the hovered row and any selection.")],
    demos: &[
        ("legend", "Legend and labels", "Wrap the chart and a `ChartLegend` in `ChartLegendHoverProvider` and they share one hovered index. The legend's first row stands for the `from` value and its second for the `to` value, and hovering a row dims the other value's dots and labels. `show_values` labels both ends, each on its outer side so it never sits on the bar, and `show_change` adds the change as a percentage."),
        ("upright", "Upright dumbbells", "With `orientation` set to Vertical the dumbbells stand up and the categories move to the bottom."),
        ("loading", "Loading state", "Pass `status` as `Status::Loading` while the rows are on their way: the marks step aside for the grid's shimmer and `loading_label`, and the chart ignores the pointer. Switch to Ready and the data appears on the same chart."),
    ],
    demo_source: include_str!("dumbbell_chart.rs"),
    render,
    api: &[
        (
            "DumbbellChart",
            &[
                ("data", "Signal<Vec<Row>>", "required", "The rows, one per category."),
                ("orientation", "Orientation", "Horizontal", "Vertical stands the dumbbells up."),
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
            "Dumbbell",
            &[
                ("from", "&'static str", "required", "The key of the first value."),
                ("to", "&'static str", "required", "The key of the second value."),
                ("from_label", "String", "\"From\"", "The first value's name in the tooltip."),
                ("to_label", "String", "\"To\"", "The second value's name in the tooltip."),
                ("from_color", "String", "var(--muted-foreground)", "The first dot's color."),
                ("to_color", "String", "var(--chart-1)", "The second dot's color."),
                ("bar_color", "String", "var(--border)", "The color of the bar between the dots."),
                ("bar_size", "f64", "4.0", "The bar's thickness."),
                ("radius", "f64", "6.0", "The dots' radius."),
                ("show_values", "bool", "false", "Labels both ends, each on its outer side."),
                ("show_change", "bool", "false", "Writes the change, as a percentage, after the `to` label."),
                ("format_value", "Option<fn(f64) -> String>", "None", "Prints a value label."),
                ("faded_opacity", "f64", "0.3", "The other rows' opacity while one is hovered."),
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
    ],
};

demos!(hero, legend, upright, loading);

// <hero>
fn hero() -> impl IntoView {
    let rows = Row::categories(&["North America", "Europe", "Asia Pacific", "Latin America", "Middle East"], &[
        ("before", &[62.0, 58.0, 44.0, 39.0, 31.0]),
        ("after", &[71.0, 66.0, 61.0, 42.0, 47.0]),
    ]);
    view! {
        <Card class="w-full max-w-2xl">
            <CardHeader>
                <CardTitle>"Dumbbell Chart"</CardTitle>
                <CardDescription>"Satisfaction before and after the redesign"</CardDescription>
            </CardHeader>
            <CardContent>
                <DumbbellChart data=rows aria_label="Satisfaction by region before and after the redesign">
                    <Grid vertical=true />
                    <Dumbbell from="before" from_label="Before" to="after" to_label="After" />
                    <BarXAxis />
                    <BarYAxis width=112.0 />
                    <ChartTooltip />
                </DumbbellChart>
            </CardContent>
        </Card>
    }
}
// </hero>

// <legend>
fn legend() -> impl IntoView {
    let rows = Row::categories(&["North America", "Europe", "Asia Pacific", "Latin America", "Middle East"], &[
        ("before", &[62.0, 58.0, 44.0, 39.0, 31.0]),
        ("after", &[71.0, 66.0, 61.0, 42.0, 47.0]),
    ]);
    view! {
        <Card class="w-full max-w-2xl">
            <CardHeader>
                <CardTitle>"Satisfaction"</CardTitle>
                <CardDescription>"Hover a legend row"</CardDescription>
            </CardHeader>
            <CardContent>
                <ChartLegendHoverProvider>
                    <DumbbellChart data=rows aria_label="Satisfaction by region before and after the redesign">
                        <Grid vertical=true />
                        <Dumbbell from="before" from_label="Before" to="after" to_label="After" show_values=true show_change=true />
                        <BarYAxis width=112.0 />
                        <ChartTooltip />
                    </DumbbellChart>
                    <ChartLegend class="mt-3" items=vec![("Before".to_string(), "var(--muted-foreground)".to_string()), ("After".to_string(), "var(--chart-1)".to_string())] />
                </ChartLegendHoverProvider>
            </CardContent>
        </Card>
    }
}
// </legend>

// <upright>
fn upright() -> impl IntoView {
    let rows = Row::categories(&["Design", "Web", "Mobile", "Data", "Infra", "Support"], &[
        ("budget", &[180.0, 320.0, 260.0, 210.0, 400.0, 150.0]),
        ("actual", &[164.0, 356.0, 248.0, 262.0, 371.0, 158.0]),
    ]);
    view! {
        <Card class="w-full max-w-2xl">
            <CardHeader>
                <CardTitle>"Budget and actual"</CardTitle>
                <CardDescription>"By team, in $k"</CardDescription>
            </CardHeader>
            <CardContent>
                <DumbbellChart data=rows orientation=Orientation::Vertical aria_label="Budget and actual spend by team">
                    <Grid horizontal=true />
                    <Dumbbell from="budget" from_label="Budget" to="actual" to_label="Actual" to_color="var(--chart-4)" />
                    <BarXAxis />
                    <BarYAxis />
                    <ChartTooltip />
                </DumbbellChart>
            </CardContent>
        </Card>
    }
}
// </upright>

// <loading>
fn loading() -> impl IntoView {
    let status = RwSignal::new(Status::Loading);
    let rows = Row::categories(&["North America", "Europe", "Asia Pacific", "Latin America", "Middle East"], &[
        ("before", &[62.0, 58.0, 44.0, 39.0, 31.0]),
        ("after", &[71.0, 66.0, 61.0, 42.0, 47.0]),
    ]);
    view! {
        <Card class="w-full max-w-2xl">
            <CardHeader>
                <CardTitle>"Satisfaction"</CardTitle>
                <CardDescription>"Toggle the status"</CardDescription>
                <CardAction>
                    <Button variant=Variant::Outline size=Size::Sm on:click=move |_| status.update(|now| *now = if *now == Status::Loading { Status::Ready } else { Status::Loading })>
                        {move || if status.get() == Status::Loading { "Show data" } else { "Show loading" }}
                    </Button>
                </CardAction>
            </CardHeader>
            <CardContent>
                <DumbbellChart data=rows status=status loading_label="Loading" aria_label="Satisfaction by region">
                    <Grid vertical=true />
                    <Dumbbell from="before" from_label="Before" to="after" to_label="After" />
                    <BarXAxis />
                    <BarYAxis width=112.0 />
                    <ChartTooltip />
                </DumbbellChart>
            </CardContent>
        </Card>
    }
}
// </loading>
