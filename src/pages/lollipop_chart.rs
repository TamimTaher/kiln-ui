use crate::site::Doc;
use crate::ui::bar_chart::{BarXAxis, BarYAxis};
use crate::ui::button::{Button, Size, Variant};
use crate::ui::card::{Card, CardAction, CardContent, CardDescription, CardHeader, CardTitle};
use crate::ui::charts::{ChartTooltip, Grid, Orientation, Row, Status};
use crate::ui::lollipop_chart::{Lollipop, LollipopChart};
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "lollipop-chart",
    group: "Comparison",
    title: "Lollipop Chart",
    icon: crate::icons::CHART_COLUMN,
    summary: "Lighter than bars when you have many categories or values close together. Stems run from zero, upright or across, and negative values point the other way.",
    intro: "A lollipop chart is a bar chart with most of the ink taken out: a thin stem from zero and a dot at the value. `LollipopChart` is the kit's plot with a slot per row, in the order you pass them, and `Lollipop` draws the stems, the heads and their labels. Sort the rows yourself when rank matters.",
    file: "src/ui/lollipop_chart.rs",
    source: include_str!("../ui/lollipop_chart.rs"),
    depends: &[],
    extra_files: &[
        ("src/ui/charts.rs", include_str!("../ui/charts.rs")),
        ("src/ui/bar_chart.rs", include_str!("../ui/bar_chart.rs")),
        ("src/ui/chart_frame.rs", include_str!("../ui/chart_frame.rs")),
        ("src/ui/chart_plot.rs", include_str!("../ui/chart_plot.rs")),
        ("src/ui/class.rs", include_str!("../ui/class.rs")),
    ],
    crates: &["cargo add leptos --features csr", crate::site::CHART_WEB],
    usage: "use crate::ui::bar_chart::{BarXAxis, BarYAxis};
use crate::ui::charts::{ChartTooltip, Grid, Row};
use crate::ui::lollipop_chart::{Lollipop, LollipopChart};

let rows = Row::categories(&[\"Mon\", \"Tue\", \"Wed\"], &[(\"users\", &[4820.0, 5140.0, 5390.0])]);

view! {
    <LollipopChart data=rows aria_label=\"Active users by weekday\">
        <Grid horizontal=true />
        <Lollipop data_key=\"users\" label=\"Active users\" />
        <BarXAxis />
        <BarYAxis />
        <ChartTooltip />
    </LollipopChart>
}",
    a11y: "The chart is announced as an image named by `aria_label`; add `aria_description` for the takeaway, since a screen reader can't see the shape of the data. It takes focus, and the arrow keys walk the rows with the tooltip following. With reduced motion the entrance is skipped and scales jump to their new range.",
    keys: &[("Tab", "Moves focus to the chart."), ("ArrowRight", "Moves to the next row. ArrowDown does the same."), ("ArrowLeft", "Moves to the previous row. ArrowUp does the same."), ("Home", "Jumps to the first row in view."), ("End", "Jumps to the last row in view."), ("Escape", "Clears the hovered row and any selection.")],
    demos: &[
        ("horizontal", "Horizontal, with labels", "Set `orientation` to Horizontal and the stems run from the left, with the categories down the side; give `BarYAxis` the `width` long names need. `show_values` writes each value beside its head."),
        ("negative", "Values below zero", "The value axis always includes zero, so a negative value grows down from it, or left on a horizontal chart. There is nothing to configure."),
        ("loading", "Loading state", "Pass `status` as `Status::Loading` while the rows are on their way: the marks step aside for the grid's shimmer and `loading_label`, and the chart ignores the pointer. Switch to Ready and the data appears on the same chart."),
    ],
    demo_source: include_str!("lollipop_chart.rs"),
    render,
    api: &[
        (
            "LollipopChart",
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
                ("active_index", "Option<RwSignal<Option<usize>>>", "None", "The hovered row, to read or to set from outside."),
                ("on_active_index_change", "Option<Callback<Option<usize>>>", "None", "Runs when the hovered row changes."),
                ("aria_label", "String", "\"Chart\"", "The chart's name for screen readers."),
                ("aria_description", "String", "\"\"", "The takeaway, for screen readers."),
                ("orientation", "Orientation", "Vertical", "Horizontal runs the stems from the left."),
                ("class", "String", "\"\"", "Extra classes for the container: size and spacing."),
                ("style", "String", "\"\"", "Inline style for the container. A height replaces the aspect ratio."),
                ("children", "Children", "required", "The marks, axes and tooltip, drawn in the order written."),
            ],
        ),
        (
            "Lollipop",
            &[
                ("data_key", "&'static str", "required", "The key it reads from each row."),
                ("label", "String", "\"\"", "The series' name in the tooltip."),
                ("color", "String", "var(--chart-1)", "The stems' and the heads' color."),
                ("radius", "f64", "5.0", "The head's radius."),
                ("stroke_width", "f64", "2.0", "The stem's width."),
                ("stem_opacity", "f64", "0.5", "The stem's opacity."),
                ("show_values", "bool", "false", "Writes each value beside its head."),
                ("format_value", "Option<fn(f64) -> String>", "None", "Prints a value label."),
                ("faded_opacity", "f64", "0.3", "The other lollipops' opacity while one is hovered."),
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

demos!(hero, horizontal, negative, loading);

// <hero>
fn hero() -> impl IntoView {
    let rows = Row::categories(&["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"], &[("users", &[4820.0, 5140.0, 5390.0, 5210.0, 4760.0, 3180.0, 2940.0])]);
    view! {
        <Card class="w-full max-w-2xl">
            <CardHeader>
                <CardTitle>"Lollipop Chart"</CardTitle>
                <CardDescription>"Active users by weekday"</CardDescription>
            </CardHeader>
            <CardContent>
                <LollipopChart data=rows aria_label="Active users by weekday">
                    <Grid horizontal=true />
                    <Lollipop data_key="users" label="Active users" />
                    <BarXAxis />
                    <BarYAxis />
                    <ChartTooltip />
                </LollipopChart>
            </CardContent>
        </Card>
    }
}
// </hero>

// <horizontal>
fn horizontal() -> impl IntoView {
    let rows = Row::categories(&["Billing", "Login and SSO", "Integrations", "Exports", "Mobile app", "Permissions", "Other"], &[("tickets", &[412.0, 356.0, 298.0, 187.0, 164.0, 121.0, 73.0])]);
    view! {
        <Card class="w-full max-w-2xl">
            <CardHeader>
                <CardTitle>"Support tickets"</CardTitle>
                <CardDescription>"By topic, this month"</CardDescription>
            </CardHeader>
            <CardContent>
                <LollipopChart data=rows orientation=Orientation::Horizontal aspect_ratio="16 / 10" aria_label="Support tickets by topic this month">
                    <Grid vertical=true />
                    <Lollipop data_key="tickets" label="Tickets" show_values=true />
                    <BarXAxis />
                    <BarYAxis width=112.0 />
                    <ChartTooltip />
                </LollipopChart>
            </CardContent>
        </Card>
    }
}
// </horizontal>

// <negative>
fn negative() -> impl IntoView {
    let rows = Row::categories(&["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug"], &[("change", &[12.0, 18.0, -6.0, 4.0, -14.0, -9.0, 7.0, 21.0])]);
    view! {
        <Card class="w-full max-w-2xl">
            <CardHeader>
                <CardTitle>"Change in sign-ups"</CardTitle>
                <CardDescription>"Against the same month last year, in percent"</CardDescription>
            </CardHeader>
            <CardContent>
                <LollipopChart data=rows aria_label="Change in sign-ups by month against last year">
                    <Grid horizontal=true highlight_row_values=vec![0.0] />
                    <Lollipop data_key="change" label="Change" show_values=true format_value=|value| format!("{value:+.0}%") />
                    <BarXAxis />
                    <ChartTooltip />
                </LollipopChart>
            </CardContent>
        </Card>
    }
}
// </negative>

// <loading>
fn loading() -> impl IntoView {
    let status = RwSignal::new(Status::Loading);
    let rows = Row::categories(&["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"], &[("users", &[4820.0, 5140.0, 5390.0, 5210.0, 4760.0, 3180.0, 2940.0])]);
    view! {
        <Card class="w-full max-w-2xl">
            <CardHeader>
                <CardTitle>"Active users"</CardTitle>
                <CardDescription>"Toggle the status"</CardDescription>
                <CardAction>
                    <Button variant=Variant::Outline size=Size::Sm on:click=move |_| status.update(|now| *now = if *now == Status::Loading { Status::Ready } else { Status::Loading })>
                        {move || if status.get() == Status::Loading { "Show data" } else { "Show loading" }}
                    </Button>
                </CardAction>
            </CardHeader>
            <CardContent>
                <LollipopChart data=rows status=status loading_label="Loading" aria_label="Active users by weekday">
                    <Grid horizontal=true />
                    <Lollipop data_key="users" label="Active users" />
                    <BarXAxis />
                    <BarYAxis />
                    <ChartTooltip />
                </LollipopChart>
            </CardContent>
        </Card>
    }
}
// </loading>
