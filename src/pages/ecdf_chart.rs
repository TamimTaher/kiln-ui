use crate::site::Doc;
use crate::ui::button::{Button, Size, Variant};
use crate::ui::card::{Card, CardAction, CardContent, CardDescription, CardHeader, CardTitle};
use crate::ui::charts::{Grid, Row, Status};
use crate::ui::ecdf_chart::{Ecdf, EcdfChart, EcdfTooltip, EcdfXAxis, EcdfYAxis};
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "ecdf-chart",
    group: "Distribution",
    title: "ECDF Chart",
    icon: crate::icons::CHART_COLUMN,
    summary: "The share of values at or below any point, with no bin size to pick. Read medians and percentiles straight off the curve, and compare samples on one chart.",
    intro: "An ECDF, the empirical cumulative distribution, answers \"what share of requests finished within 300 ms?\" directly, and unlike a histogram it has no bin width to argue about. Rows are raw observations. Each `Ecdf` sorts its column and steps up at every value it finds, and the y axis always runs from 0 to 100% of a series' rows.",
    file: "src/ui/ecdf_chart.rs",
    source: include_str!("../ui/ecdf_chart.rs"),
    depends: &[],
    extra_files: &[
        ("src/ui/charts.rs", include_str!("../ui/charts.rs")),
        ("src/ui/chart_frame.rs", include_str!("../ui/chart_frame.rs")),
        ("src/ui/chart_plot.rs", include_str!("../ui/chart_plot.rs")),
        ("src/ui/class.rs", include_str!("../ui/class.rs")),
    ],
    crates: &["cargo add leptos --features csr", crate::site::CHART_WEB],
    usage: "use crate::ui::charts::{Grid, Row};
use crate::ui::ecdf_chart::{Ecdf, EcdfChart, EcdfTooltip, EcdfXAxis, EcdfYAxis};

let rows: Vec<Row> = [412.0, 388.0, 455.0, 301.0, 497.0, 420.0].iter().map(|ms| Row::named(\"\", &[(\"ms\", *ms)])).collect();

view! {
    <EcdfChart data=rows percentiles=vec![0.5, 0.9] aria_label=\"Response times, as a cumulative share\">
        <Grid horizontal=true />
        <Ecdf data_key=\"ms\" label=\"Requests\" />
        <EcdfXAxis />
        <EcdfYAxis />
        <EcdfTooltip />
    </EcdfChart>
}",
    a11y: "The chart is announced as an image named by `aria_label`; add `aria_description` for the takeaway, since a screen reader can't see the shape of the data. Colors alone never carry the meaning: every value is also printed, in a label, a legend or the tooltip. With reduced motion the entrance is skipped.",
    keys: &[],
    demos: &[
        ("percentiles", "Percentile guides", "Pass shares to `percentiles`, such as 0.5 and 0.9, for dashed guides across the plot labeled p50 and p90. Where a line crosses a guide, read down to the axis for that series' percentile."),
        ("compare", "Comparing series", "Add an `Ecdf` per series. At any share, the horizontal gap between two lines is how far apart they are at that percentile, so the faster release is the line further left. Hovering shows a crosshair with a dot where it meets each line, and the tooltip lists every series' share at that value."),
        ("loading", "Loading state", "Pass `status` as `Status::Loading` while the observations are on their way and the chart pulses a skeleton in their place. Switch to Ready and the marks appear in the same box."),
    ],
    demo_source: include_str!("ecdf_chart.rs"),
    render,
    api: &[
        (
            "EcdfChart",
            &[
                ("data", "Signal<Vec<Row>>", "required", "The raw observations, one row each. A row's name is its category."),
                ("domain", "Option<(f64, f64)>", "None", "The value axis's range, in place of the data's own."),
                ("percentiles", "Vec<f64>", "[]", "Shares to draw a dashed guide at, such as 0.5 and 0.9 for p50 and p90."),
                ("status", "Signal<Status>", "Ready", "`Status::Loading` draws a skeleton."),
                ("loading_label", "String", "\"\"", "A line of text over the loading skeleton."),
                ("animation_duration", "f64", "900.0", "How long the entrance takes, in milliseconds; 0 skips it."),
                ("aspect_ratio", "&'static str", "\"2 / 1\"", "The chart's shape, unless `style` gives it a height."),
                ("class", "String", "\"\"", "Extra classes for the container."),
                ("style", "String", "\"\"", "Inline style for the container."),
                ("aria_label", "String", "\"\"", "The chart's name for screen readers."),
                ("aria_description", "String", "\"\"", "The takeaway, for screen readers."),
                ("children", "Children", "required", "The grid, the series, the axes and the tooltip."),
            ],
        ),
        (
            "Ecdf",
            &[
                ("data_key", "&'static str", "required", "The key it reads from each row."),
                ("label", "String", "\"\"", "The series' name in the tooltip."),
                ("stroke", "Option<String>", "the next theme color", "The line's color."),
                ("stroke_width", "f64", "2.0", "The line's width."),
                ("show_area", "bool", "false", "A soft fill under the line."),
            ],
        ),
        (
            "EcdfYAxis",
            &[
                ("num_ticks", "usize", "5", "About how many labels to print."),
                ("format_value", "Option<fn(f64) -> String>", "a percentage", "Prints a share, from 0 to 1."),
            ],
        ),
        (
            "EcdfXAxis, EcdfTooltip",
            &[
                ("", "", "", "The kit's `XAxis`, `YAxis` and `ChartTooltip` under this chart's names; inside it they follow its scales. `num_ticks`, `format_value` and `label` apply."),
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
    ],
};

demos!(hero, percentiles, compare, loading);

/// The page's sample data: `count` bell-shaped values around `middle`, the same every time for one seed.
fn bell(seed: u32, count: usize, middle: f64, spread: f64) -> Vec<f64> {
    let mut state = seed.wrapping_mul(2_654_435_761).wrapping_add(1);
    (0..count)
        .map(|_| {
            let mut sum = 0.0;
            for _ in 0..4 {
                state = state.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
                sum += f64::from(state >> 8) / 16_777_216.0;
            }
            middle + spread * (sum - 2.0) * 1.7
        })
        .collect()
}

// <hero>
fn hero() -> impl IntoView {
    // bell(seed, count, middle, spread) is this page's sample data: bell-shaped values, the same every time.
    let (before, after) = (bell(1, 400, 420.0, 90.0), bell(2, 400, 310.0, 60.0));
    let rows: Vec<Row> = before.iter().zip(&after).map(|(before, after)| Row::named("", &[("before", *before), ("after", *after)])).collect();
    view! {
        <Card class="w-full max-w-2xl">
            <CardHeader>
                <CardTitle>"ECDF Chart"</CardTitle>
                <CardDescription>"The share of requests done within a time, in ms"</CardDescription>
            </CardHeader>
            <CardContent>
                <EcdfChart data=rows percentiles=vec![0.5, 0.9] aria_label="Share of requests finished within a response time">
                    <Grid horizontal=true />
                    <Ecdf data_key="before" label="Requests" show_area=true />
                    <EcdfXAxis />
                    <EcdfYAxis />
                    <EcdfTooltip />
                </EcdfChart>
            </CardContent>
        </Card>
    }
}
// </hero>

// <percentiles>
fn percentiles() -> impl IntoView {
    // bell(seed, count, middle, spread) is this page's sample data: bell-shaped values, the same every time.
    let (before, after) = (bell(1, 400, 420.0, 90.0), bell(2, 400, 310.0, 60.0));
    let rows: Vec<Row> = before.iter().zip(&after).map(|(before, after)| Row::named("", &[("before", *before), ("after", *after)])).collect();
    view! {
        <Card class="w-full max-w-2xl">
            <CardHeader>
                <CardTitle>"Response times"</CardTitle>
                <CardDescription>"p50, p90 and p99"</CardDescription>
            </CardHeader>
            <CardContent>
                <EcdfChart data=rows percentiles=vec![0.5, 0.9, 0.99] aria_label="Response times with guides at the median, the 90th and the 99th percentile">
                    <Ecdf data_key="before" label="Requests" />
                    <EcdfXAxis label="Response time (ms)" />
                    <EcdfYAxis />
                    <EcdfTooltip />
                </EcdfChart>
            </CardContent>
        </Card>
    }
}
// </percentiles>

// <compare>
fn compare() -> impl IntoView {
    // bell(seed, count, middle, spread) is this page's sample data: bell-shaped values, the same every time.
    let (before, after) = (bell(1, 400, 420.0, 90.0), bell(2, 400, 310.0, 60.0));
    let rows: Vec<Row> = before.iter().zip(&after).map(|(before, after)| Row::named("", &[("before", *before), ("after", *after)])).collect();
    view! {
        <Card class="w-full max-w-2xl">
            <CardHeader>
                <CardTitle>"Before and after"</CardTitle>
                <CardDescription>"The release moved the whole curve left"</CardDescription>
            </CardHeader>
            <CardContent>
                <EcdfChart data=rows percentiles=vec![0.5] aria_label="Response times before and after the release, as cumulative shares">
                    <Grid horizontal=true />
                    <Ecdf data_key="before" label="Before" stroke="var(--chart-3)" />
                    <Ecdf data_key="after" label="After" stroke="var(--chart-1)" />
                    <EcdfXAxis />
                    <EcdfYAxis />
                    <EcdfTooltip />
                </EcdfChart>
            </CardContent>
        </Card>
    }
}
// </compare>

// <loading>
fn loading() -> impl IntoView {
    let status = RwSignal::new(Status::Loading);
    // bell(seed, count, middle, spread) is this page's sample data: bell-shaped values, the same every time.
    let (before, after) = (bell(1, 400, 420.0, 90.0), bell(2, 400, 310.0, 60.0));
    let rows: Vec<Row> = before.iter().zip(&after).map(|(before, after)| Row::named("", &[("before", *before), ("after", *after)])).collect();
    view! {
        <Card class="w-full max-w-2xl">
            <CardHeader>
                <CardTitle>"Response times"</CardTitle>
                <CardDescription>"Toggle the status"</CardDescription>
                <CardAction>
                    <Button variant=Variant::Outline size=Size::Sm on:click=move |_| status.update(|now| *now = if *now == Status::Loading { Status::Ready } else { Status::Loading })>
                        {move || if status.get() == Status::Loading { "Show data" } else { "Show loading" }}
                    </Button>
                </CardAction>
            </CardHeader>
            <CardContent>
                <EcdfChart data=rows status=status loading_label="Loading" aria_label="Response times, as a cumulative share">
                    <Grid horizontal=true />
                    <Ecdf data_key="before" label="Requests" />
                    <EcdfXAxis />
                    <EcdfYAxis />
                </EcdfChart>
            </CardContent>
        </Card>
    }
}
// </loading>
