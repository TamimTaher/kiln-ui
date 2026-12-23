use crate::site::Doc;
use crate::ui::button::{Button, Size, Variant};
use crate::ui::card::{Card, CardAction, CardContent, CardDescription, CardHeader, CardTitle};
use crate::ui::chart_frame::{ChartLegend, ChartLegendHoverProvider};
use crate::ui::charts::{Grid, Row, Status};
use crate::ui::histogram_chart::{Histogram, HistogramChart, HistogramTooltip, HistogramXAxis, HistogramYAxis, Thresholds};
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "histogram-chart",
    group: "Distribution",
    title: "Histogram",
    icon: crate::icons::CHART_COLUMN,
    summary: "Distributions of a single measure, such as response times or session lengths. Series share the same bins, so two of them can overlap or stack bar for bar.",
    intro: "A histogram shows how values spread: where most of them sit, how long the tail is. Pass the raw observations, one row each, and the chart counts them into bins itself, so there is nothing to aggregate first. `HistogramChart` does the binning; each `Histogram` inside it reads one numeric column, and the rest is optional.",
    file: "src/ui/histogram_chart.rs",
    source: include_str!("../ui/histogram_chart.rs"),
    depends: &[],
    extra_files: &[
        ("src/ui/charts.rs", include_str!("../ui/charts.rs")),
        ("src/ui/chart_frame.rs", include_str!("../ui/chart_frame.rs")),
        ("src/ui/chart_plot.rs", include_str!("../ui/chart_plot.rs")),
        ("src/ui/class.rs", include_str!("../ui/class.rs")),
    ],
    crates: &["cargo add leptos --features csr", crate::site::CHART_WEB],
    usage: "use crate::ui::charts::{Grid, Row};
use crate::ui::histogram_chart::{Histogram, HistogramChart, HistogramTooltip, HistogramXAxis, HistogramYAxis, Thresholds};

// One row per observation.
let rows: Vec<Row> = [412.0, 388.0, 455.0, 301.0, 497.0, 420.0].iter().map(|ms| Row::named(\"\", &[(\"ms\", *ms)])).collect();

view! {
    <HistogramChart data=rows thresholds=Thresholds::Count(12) aria_label=\"Response times\">
        <Grid horizontal=true />
        <Histogram data_key=\"ms\" label=\"Requests\" />
        <HistogramXAxis />
        <HistogramYAxis />
        <HistogramTooltip />
    </HistogramChart>
}",
    a11y: "The chart is announced as an image named by `aria_label`; add `aria_description` for the takeaway, since a screen reader can't see the shape of the data. Colors alone never carry the meaning: every value is also printed, in a label, a legend or the tooltip. With reduced motion the entrance is skipped.",
    keys: &[],
    demos: &[
        ("bins", "Choosing the bins", "Without `thresholds`, the bin count follows Sturges' rule on the number of rows. `Thresholds::Count(n)` asks for about that many bins, with edges rounded to clean values, and `Thresholds::Edges` takes the exact edges. `domain` fixes the range that gets binned, and rows outside it are left out."),
        ("overlap", "Overlapping series", "Add a second `Histogram` and both series are binned on the same edges. Each is then drawn at 55% opacity so one shows through the other; `fill_opacity` changes that. Wrap the chart in `ChartLegendHoverProvider` with a `ChartLegend`, and hovering a legend row fades the other series."),
        ("stacked", "Stacked series", "Add `stacked` to the chart and each bin's bars stack, in the order you write the series. Only the top segment keeps its rounded corners, and the y axis scales to the tallest stack."),
        ("loading", "Loading state", "Pass `status` as `Status::Loading` while the observations are on their way and the chart pulses a skeleton in their place. Switch to Ready and the marks appear in the same box."),
    ],
    demo_source: include_str!("histogram_chart.rs"),
    render,
    api: &[
        (
            "HistogramChart",
            &[
                ("data", "Signal<Vec<Row>>", "required", "The raw observations, one row each. A row's name is its category."),
                ("thresholds", "Thresholds", "Auto", "Auto follows Sturges' rule; `Count(n)` asks for about n bins on round edges; `Edges(vec)` sets them exactly."),
                ("domain", "Option<(f64, f64)>", "None", "The range that gets binned. Rows outside it are left out."),
                ("stacked", "bool", "false", "Stacks each bin's bars, in the order the series are written."),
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
            "Histogram",
            &[
                ("data_key", "&'static str", "required", "The key it reads from each row."),
                ("label", "String", "\"\"", "The series' name in the tooltip."),
                ("fill", "Option<String>", "the next theme color", "The bars' color."),
                ("fill_opacity", "Option<f64>", "1.0, or 0.55 when series overlap", "The bars' opacity."),
                ("radius", "f64", "3.0", "The top corners' radius."),
                ("faded_opacity", "f64", "0.45", "The other bins' opacity while one is hovered."),
            ],
        ),
        (
            "HistogramXAxis, HistogramYAxis, HistogramTooltip",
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
    ],
};

demos!(hero, bins, overlap, stacked, loading);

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
                <CardTitle>"Histogram"</CardTitle>
                <CardDescription>"Response times of 400 requests, in ms"</CardDescription>
            </CardHeader>
            <CardContent>
                <HistogramChart data=rows thresholds=Thresholds::Count(24) aria_label="Response times of 400 requests">
                    <Grid horizontal=true />
                    <Histogram data_key="before" label="Requests" />
                    <HistogramXAxis />
                    <HistogramYAxis />
                    <HistogramTooltip />
                </HistogramChart>
            </CardContent>
        </Card>
    }
}
// </hero>

// <bins>
fn bins() -> impl IntoView {
    // bell(seed, count, middle, spread) is this page's sample data: bell-shaped values, the same every time.
    let (before, after) = (bell(1, 400, 420.0, 90.0), bell(2, 400, 310.0, 60.0));
    let rows = Signal::stored(before.iter().zip(&after).map(|(before, after)| Row::named("", &[("before", *before), ("after", *after)])).collect::<Vec<Row>>());
    view! {
        <div class="grid w-full max-w-3xl gap-4 sm:grid-cols-2">
            <div class="rounded-xl border border-border p-4">
                <p class="mb-2 text-sm font-medium">"Sturges' rule"</p>
                <HistogramChart data=rows aspect_ratio="16 / 10" aria_label="Response times, binned by Sturges' rule">
                    <Histogram data_key="before" label="Requests" />
                    <HistogramXAxis />
                    <HistogramTooltip />
                </HistogramChart>
            </div>
            <div class="rounded-xl border border-border p-4">
                <p class="mb-2 text-sm font-medium">"Your own edges"</p>
                <HistogramChart data=rows thresholds=Thresholds::Edges(vec![200.0, 300.0, 350.0, 400.0, 450.0, 500.0, 700.0]) aspect_ratio="16 / 10" aria_label="Response times in six bands">
                    <Histogram data_key="before" label="Requests" />
                    <HistogramXAxis />
                    <HistogramTooltip />
                </HistogramChart>
            </div>
        </div>
    }
}
// </bins>

// <overlap>
fn overlap() -> impl IntoView {
    // bell(seed, count, middle, spread) is this page's sample data: bell-shaped values, the same every time.
    let (before, after) = (bell(1, 400, 420.0, 90.0), bell(2, 400, 310.0, 60.0));
    let rows: Vec<Row> = before.iter().zip(&after).map(|(before, after)| Row::named("", &[("before", *before), ("after", *after)])).collect();
    view! {
        <ChartLegendHoverProvider>
            <div class="w-full max-w-2xl rounded-xl border border-border p-5">
                <HistogramChart data=rows thresholds=Thresholds::Count(24) aria_label="Response times before and after the release">
                    <Grid horizontal=true />
                    <Histogram data_key="before" label="Before" fill="var(--chart-3)" />
                    <Histogram data_key="after" label="After" fill="var(--chart-1)" />
                    <HistogramXAxis />
                    <HistogramYAxis />
                    <HistogramTooltip />
                </HistogramChart>
                <ChartLegend class="mt-3" items=vec![("Before".to_string(), "var(--chart-3)".to_string()), ("After".to_string(), "var(--chart-1)".to_string())] />
            </div>
        </ChartLegendHoverProvider>
    }
}
// </overlap>

// <stacked>
fn stacked() -> impl IntoView {
    // bell(seed, count, middle, spread) is this page's sample data: bell-shaped values, the same every time.
    let (before, after) = (bell(1, 400, 420.0, 90.0), bell(2, 400, 310.0, 60.0));
    let rows: Vec<Row> = before.iter().zip(&after).map(|(before, after)| Row::named("", &[("before", *before), ("after", *after)])).collect();
    view! {
        <Card class="w-full max-w-2xl">
            <CardHeader>
                <CardTitle>"Both releases"</CardTitle>
                <CardDescription>"Stacked bin for bin"</CardDescription>
            </CardHeader>
            <CardContent>
                <HistogramChart data=rows thresholds=Thresholds::Count(20) stacked=true aria_label="Response times of both releases, stacked">
                    <Grid horizontal=true />
                    <Histogram data_key="before" label="Before" fill="var(--chart-3)" />
                    <Histogram data_key="after" label="After" fill="var(--chart-1)" />
                    <HistogramXAxis />
                    <HistogramYAxis />
                    <HistogramTooltip />
                </HistogramChart>
            </CardContent>
        </Card>
    }
}
// </stacked>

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
                <HistogramChart data=rows status=status loading_label="Loading" aria_label="Response times">
                    <Grid horizontal=true />
                    <Histogram data_key="before" label="Requests" />
                    <HistogramXAxis />
                    <HistogramYAxis />
                </HistogramChart>
            </CardContent>
        </Card>
    }
}
// </loading>
