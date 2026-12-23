use crate::site::Doc;
use crate::ui::button::{Button, Size, Variant};
use crate::ui::card::{Card, CardAction, CardContent, CardDescription, CardHeader, CardTitle};
use crate::ui::charts::{Grid, Row, Status};
use crate::ui::ridgeline_chart::{Ridgeline, RidgelineChart, RidgelineTooltip, RidgelineXAxis, RidgelineYAxis};
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "ridgeline-chart",
    group: "Distribution",
    title: "Ridgeline Plot",
    icon: crate::icons::CHART_COLUMN,
    summary: "Fits many distributions into little height, one ridge per category, such as session lengths month by month. `overlap` sets how far each ridge reaches into the row above.",
    intro: "A ridgeline plot stacks a density curve per category, each overlapping the one above, so a drift over many categories reads as a slope across the ridges. Each row of data is one observation with its category as its name, and the categories run top to bottom in the order they first appear. A ridgeline has one series: the chart gives each category a row, and `Ridgeline` draws a ridge in every row from the same value column.",
    file: "src/ui/ridgeline_chart.rs",
    source: include_str!("../ui/ridgeline_chart.rs"),
    depends: &[],
    extra_files: &[
        ("src/ui/charts.rs", include_str!("../ui/charts.rs")),
        ("src/ui/chart_frame.rs", include_str!("../ui/chart_frame.rs")),
        ("src/ui/chart_plot.rs", include_str!("../ui/chart_plot.rs")),
        ("src/ui/class.rs", include_str!("../ui/class.rs")),
    ],
    crates: &["cargo add leptos --features csr", crate::site::CHART_WEB],
    usage: "use crate::ui::charts::{Grid, Row};
use crate::ui::ridgeline_chart::{Ridgeline, RidgelineChart, RidgelineTooltip, RidgelineXAxis, RidgelineYAxis};

let rows = vec![
    Row::named(\"Jan\", &[(\"minutes\", 12.0)]),
    Row::named(\"Jan\", &[(\"minutes\", 15.5)]),
    Row::named(\"Feb\", &[(\"minutes\", 17.0)]),
];

view! {
    <RidgelineChart data=rows aria_label=\"Session length by month\">
        <Grid vertical=true />
        <Ridgeline data_key=\"minutes\" label=\"Sessions\" fill=\"var(--chart-1)\" />
        <RidgelineXAxis />
        <RidgelineYAxis />
        <RidgelineTooltip />
    </RidgelineChart>
}",
    a11y: "The chart is announced as an image named by `aria_label`; add `aria_description` for the takeaway, since a screen reader can't see the shape of the data. Colors alone never carry the meaning: every value is also printed, in a label, a legend or the tooltip. With reduced motion the entrance is skipped.",
    keys: &[],
    demos: &[
        ("overlap", "Overlap and smoothing", "`overlap` is a ridge's peak height in rows. The default, 1.6, lets each ridge rise well into the row above it; bring it down toward 1 when you need to read each ridge on its own. `bins`, 32, sets how finely each profile is counted before it is smoothed."),
        ("colors", "One color or one per row", "Give the `Ridgeline` a `fill` and every ridge uses it. Leave `fill` off and each row takes the next of the theme's five chart colors, starting over after five."),
        ("loading", "Loading state", "Pass `status` as `Status::Loading` while the observations are on their way and the chart pulses a skeleton in their place. Switch to Ready and the marks appear in the same box."),
    ],
    demo_source: include_str!("ridgeline_chart.rs"),
    render,
    api: &[
        (
            "RidgelineChart",
            &[
                ("data", "Signal<Vec<Row>>", "required", "The raw observations, one row each. A row's name is its category."),
                ("domain", "Option<(f64, f64)>", "None", "The value axis's range, in place of the data's own."),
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
            "Ridgeline",
            &[
                ("data_key", "&'static str", "required", "The key it reads from each row."),
                ("label", "String", "\"\"", "The series' name in the tooltip."),
                ("fill", "Option<String>", "a theme color per row", "One color for every ridge."),
                ("overlap", "f64", "1.6", "A ridge's peak height, in rows."),
                ("bins", "usize", "32", "How many slices of the range each profile is counted in before smoothing."),
                ("stroke_width", "f64", "1.5", "The outline's width."),
                ("faded_opacity", "f64", "0.35", "The other ridges' opacity while one is hovered."),
            ],
        ),
        (
            "RidgelineXAxis, RidgelineYAxis, RidgelineTooltip",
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

demos!(hero, overlap, colors, loading);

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
    let rows: Vec<Row> = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug"]
        .into_iter()
        .enumerate()
        .flat_map(|(i, month)| bell(50 + i as u32, 120, 14.0 + 2.2 * i as f64 + 5.0 * (i as f64 * 1.3).sin(), 4.0 + 0.4 * i as f64).into_iter().map(move |minutes| Row::named(month, &[("minutes", minutes.max(0.5))])))
        .collect();
    view! {
        <Card class="w-full max-w-2xl">
            <CardHeader>
                <CardTitle>"Ridgeline Plot"</CardTitle>
                <CardDescription>"Session length by month, in minutes"</CardDescription>
            </CardHeader>
            <CardContent>
                <RidgelineChart data=rows aspect_ratio="16 / 10" aria_label="Session length by month, January to August">
                    <Grid vertical=true />
                    <Ridgeline data_key="minutes" label="Sessions" fill="var(--chart-1)" />
                    <RidgelineXAxis />
                    <RidgelineYAxis />
                    <RidgelineTooltip />
                </RidgelineChart>
            </CardContent>
        </Card>
    }
}
// </hero>

// <overlap>
fn overlap() -> impl IntoView {
    // bell(seed, count, middle, spread) is this page's sample data: bell-shaped values, the same every time.
    let rows: Vec<Row> = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug"]
        .into_iter()
        .enumerate()
        .flat_map(|(i, month)| bell(50 + i as u32, 120, 14.0 + 2.2 * i as f64 + 5.0 * (i as f64 * 1.3).sin(), 4.0 + 0.4 * i as f64).into_iter().map(move |minutes| Row::named(month, &[("minutes", minutes.max(0.5))])))
        .collect();
    view! {
        <Card class="w-full max-w-2xl">
            <CardHeader>
                <CardTitle>"Session length"</CardTitle>
                <CardDescription>"No overlap, and coarser profiles"</CardDescription>
            </CardHeader>
            <CardContent>
                <RidgelineChart data=rows aspect_ratio="16 / 10" aria_label="Session length by month, each ridge in its own row">
                    <Grid vertical=true />
                    <Ridgeline data_key="minutes" label="Sessions" fill="var(--chart-1)" overlap=0.9 bins=16 />
                    <RidgelineXAxis />
                    <RidgelineYAxis />
                    <RidgelineTooltip />
                </RidgelineChart>
            </CardContent>
        </Card>
    }
}
// </overlap>

// <colors>
fn colors() -> impl IntoView {
    // bell(seed, count, middle, spread) is this page's sample data: bell-shaped values, the same every time.
    let rows: Vec<Row> = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug"]
        .into_iter()
        .enumerate()
        .flat_map(|(i, month)| bell(50 + i as u32, 120, 14.0 + 2.2 * i as f64 + 5.0 * (i as f64 * 1.3).sin(), 4.0 + 0.4 * i as f64).into_iter().map(move |minutes| Row::named(month, &[("minutes", minutes.max(0.5))])))
        .collect();
    view! {
        <Card class="w-full max-w-2xl">
            <CardHeader>
                <CardTitle>"Session length"</CardTitle>
                <CardDescription>"A color per month"</CardDescription>
            </CardHeader>
            <CardContent>
                <RidgelineChart data=rows aspect_ratio="16 / 10" aria_label="Session length by month, a color per month">
                    <Ridgeline data_key="minutes" label="Sessions" />
                    <RidgelineXAxis label="Minutes" />
                    <RidgelineYAxis />
                    <RidgelineTooltip />
                </RidgelineChart>
            </CardContent>
        </Card>
    }
}
// </colors>

// <loading>
fn loading() -> impl IntoView {
    let status = RwSignal::new(Status::Loading);
    // bell(seed, count, middle, spread) is this page's sample data: bell-shaped values, the same every time.
    let rows: Vec<Row> = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug"]
        .into_iter()
        .enumerate()
        .flat_map(|(i, month)| bell(50 + i as u32, 120, 14.0 + 2.2 * i as f64 + 5.0 * (i as f64 * 1.3).sin(), 4.0 + 0.4 * i as f64).into_iter().map(move |minutes| Row::named(month, &[("minutes", minutes.max(0.5))])))
        .collect();
    view! {
        <Card class="w-full max-w-2xl">
            <CardHeader>
                <CardTitle>"Session length"</CardTitle>
                <CardDescription>"Toggle the status"</CardDescription>
                <CardAction>
                    <Button variant=Variant::Outline size=Size::Sm on:click=move |_| status.update(|now| *now = if *now == Status::Loading { Status::Ready } else { Status::Loading })>
                        {move || if status.get() == Status::Loading { "Show data" } else { "Show loading" }}
                    </Button>
                </CardAction>
            </CardHeader>
            <CardContent>
                <RidgelineChart data=rows status=status loading_label="Loading" aspect_ratio="16 / 10" aria_label="Session length by month">
                    <Ridgeline data_key="minutes" label="Sessions" fill="var(--chart-1)" />
                    <RidgelineXAxis />
                    <RidgelineYAxis />
                </RidgelineChart>
            </CardContent>
        </Card>
    }
}
// </loading>
