use crate::site::Doc;
use crate::ui::beeswarm_chart::{Beeswarm, BeeswarmChart, BeeswarmTooltip, BeeswarmXAxis, BeeswarmYAxis};
use crate::ui::button::{Button, Size, Variant};
use crate::ui::card::{Card, CardAction, CardContent, CardDescription, CardHeader, CardTitle};
use crate::ui::charts::{Grid, Orientation, Row, Status};
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "beeswarm-chart",
    group: "Distribution",
    title: "Beeswarm Chart",
    icon: crate::icons::CHART_COLUMN,
    summary: "Every observation as its own dot, packed so none overlap, which keeps clusters and gaps visible. Use it for samples of up to a few hundred.",
    intro: "A beeswarm shows a distribution without summarizing it: each row is a dot at its value, nudged sideways until it touches no other. Give each row a category as its name and each category gets its own swarm; leave the names empty for one swarm. By default the values run along the bottom with a row per category.",
    file: "src/ui/beeswarm_chart.rs",
    source: include_str!("../ui/beeswarm_chart.rs"),
    depends: &[],
    extra_files: &[
        ("src/ui/charts.rs", include_str!("../ui/charts.rs")),
        ("src/ui/chart_frame.rs", include_str!("../ui/chart_frame.rs")),
        ("src/ui/chart_plot.rs", include_str!("../ui/chart_plot.rs")),
        ("src/ui/class.rs", include_str!("../ui/class.rs")),
    ],
    crates: &["cargo add leptos --features csr", crate::site::CHART_WEB],
    usage: "use crate::ui::beeswarm_chart::{Beeswarm, BeeswarmChart, BeeswarmTooltip, BeeswarmXAxis, BeeswarmYAxis};
use crate::ui::charts::{Grid, Row};

let rows = vec![
    Row::named(\"Web\", &[(\"minutes\", 11.0)]),
    Row::named(\"Web\", &[(\"minutes\", 14.5)]),
    Row::named(\"Data\", &[(\"minutes\", 26.0)]),
];

view! {
    <BeeswarmChart data=rows aria_label=\"Deploy time by team\">
        <Grid vertical=true />
        <Beeswarm data_key=\"minutes\" label=\"Deploy\" />
        <BeeswarmXAxis />
        <BeeswarmYAxis />
        <BeeswarmTooltip />
    </BeeswarmChart>
}",
    a11y: "The chart is announced as an image named by `aria_label`; add `aria_description` for the takeaway, since a screen reader can't see the shape of the data. Colors alone never carry the meaning: every value is also printed, in a label, a legend or the tooltip. With reduced motion the entrance is skipped.",
    keys: &[],
    demos: &[
        ("two", "One swarm, two series", "Leave the rows' names empty and every row goes into one swarm across the plot. Add a `Beeswarm` for each column you want to compare, and the series pack together, each in its own color. That makes a shift between two samples easy to see without summarizing either of them."),
        ("vertical", "Vertical swarms", "The default layout runs values along the bottom with a row per category. `orientation` set to Vertical stands each swarm up as a column instead. A swarm wider than its band is squeezed back into it, so dots can end up touching: lower `radius` when that happens."),
        ("many", "How many dots", "Packing checks each dot against the ones already placed near it, so the work grows with how crowded the swarm is. A few hundred dots is comfortable, as with these 300. For thousands, a histogram or a violin plot shows the same distribution for far less."),
        ("loading", "Loading state", "Pass `status` as `Status::Loading` while the observations are on their way and the chart pulses a skeleton in their place. Switch to Ready and the marks appear in the same box."),
    ],
    demo_source: include_str!("beeswarm_chart.rs"),
    render,
    api: &[
        (
            "BeeswarmChart",
            &[
                ("data", "Signal<Vec<Row>>", "required", "The raw observations, one row each. A row's name is its category."),
                ("orientation", "Option<Orientation>", "None", "Horizontal lists the categories down the side, Vertical along the bottom. Left out, the chart's kind decides."),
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
            "Beeswarm",
            &[
                ("data_key", "&'static str", "required", "The key it reads from each row."),
                ("label", "String", "\"\"", "The series' name in the tooltip."),
                ("fill", "Option<String>", "the next theme color", "The dots' color."),
                ("radius", "f64", "4.0", "The dots' radius."),
                ("faded_opacity", "f64", "0.35", "The other dots' opacity while one is hovered."),
            ],
        ),
        (
            "BeeswarmXAxis, BeeswarmYAxis, BeeswarmTooltip",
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

demos!(hero, two, vertical, many, loading);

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
    let rows: Vec<Row> = [("Web", 21, 12.0, 3.0), ("Mobile", 22, 19.0, 4.5), ("Data", 23, 27.0, 6.0), ("Infra", 24, 9.0, 2.0)]
        .into_iter()
        .flat_map(|(team, seed, middle, spread)| bell(seed, 48, middle, spread).into_iter().map(move |minutes| Row::named(team, &[("minutes", minutes.max(1.0))])))
        .collect();
    view! {
        <Card class="w-full max-w-2xl">
            <CardHeader>
                <CardTitle>"Beeswarm Chart"</CardTitle>
                <CardDescription>"Deploy time by team, in minutes"</CardDescription>
            </CardHeader>
            <CardContent>
                <BeeswarmChart data=rows aria_label="Deploy time of each deploy, by team">
                    <Grid vertical=true />
                    <Beeswarm data_key="minutes" label="Deploy" />
                    <BeeswarmXAxis />
                    <BeeswarmYAxis width=48.0 />
                    <BeeswarmTooltip />
                </BeeswarmChart>
            </CardContent>
        </Card>
    }
}
// </hero>

// <two>
fn two() -> impl IntoView {
    // bell(seed, count, middle, spread) is this page's sample data: bell-shaped values, the same every time.
    let rows: Vec<Row> = bell(31, 70, 24.0, 5.0).into_iter().zip(bell(32, 70, 15.0, 3.5)).map(|(before, after)| Row::named("", &[("before", before), ("after", after)])).collect();
    view! {
        <Card class="w-full max-w-2xl">
            <CardHeader>
                <CardTitle>"Before and after"</CardTitle>
                <CardDescription>"Two samples in one swarm"</CardDescription>
            </CardHeader>
            <CardContent>
                <BeeswarmChart data=rows aspect_ratio="5 / 2" aria_label="Deploy times before and after the pipeline change, in one swarm">
                    <Grid vertical=true />
                    <Beeswarm data_key="before" label="Before" fill="var(--chart-3)" />
                    <Beeswarm data_key="after" label="After" fill="var(--chart-1)" />
                    <BeeswarmXAxis label="Minutes" />
                    <BeeswarmTooltip />
                </BeeswarmChart>
            </CardContent>
        </Card>
    }
}
// </two>

// <vertical>
fn vertical() -> impl IntoView {
    // bell(seed, count, middle, spread) is this page's sample data: bell-shaped values, the same every time.
    let rows: Vec<Row> = [("Web", 21, 12.0, 3.0), ("Mobile", 22, 19.0, 4.5), ("Data", 23, 27.0, 6.0), ("Infra", 24, 9.0, 2.0)]
        .into_iter()
        .flat_map(|(team, seed, middle, spread)| bell(seed, 48, middle, spread).into_iter().map(move |minutes| Row::named(team, &[("minutes", minutes.max(1.0))])))
        .collect();
    view! {
        <Card class="w-full max-w-2xl">
            <CardHeader>
                <CardTitle>"Deploy time"</CardTitle>
                <CardDescription>"A column per team"</CardDescription>
            </CardHeader>
            <CardContent>
                <BeeswarmChart data=rows orientation=Orientation::Vertical aria_label="Deploy time by team, as vertical swarms">
                    <Grid horizontal=true />
                    <Beeswarm data_key="minutes" label="Deploy" radius=3.0 />
                    <BeeswarmXAxis />
                    <BeeswarmYAxis />
                    <BeeswarmTooltip />
                </BeeswarmChart>
            </CardContent>
        </Card>
    }
}
// </vertical>

// <many>
fn many() -> impl IntoView {
    // bell(seed, count, middle, spread) is this page's sample data: bell-shaped values, the same every time.
    let rows: Vec<Row> = bell(33, 300, 18.0, 6.0).into_iter().map(|minutes| Row::named("", &[("minutes", minutes.max(1.0))])).collect();
    view! {
        <Card class="w-full max-w-2xl">
            <CardHeader>
                <CardTitle>"300 deploys"</CardTitle>
                <CardDescription>"About as many as a swarm should hold"</CardDescription>
            </CardHeader>
            <CardContent>
                <BeeswarmChart data=rows aspect_ratio="5 / 2" aria_label="Deploy time of 300 deploys in one swarm">
                    <Beeswarm data_key="minutes" label="Deploy" radius=2.5 />
                    <BeeswarmXAxis label="Minutes" />
                    <BeeswarmTooltip />
                </BeeswarmChart>
            </CardContent>
        </Card>
    }
}
// </many>

// <loading>
fn loading() -> impl IntoView {
    let status = RwSignal::new(Status::Loading);
    // bell(seed, count, middle, spread) is this page's sample data: bell-shaped values, the same every time.
    let rows: Vec<Row> = [("Web", 21, 12.0, 3.0), ("Mobile", 22, 19.0, 4.5), ("Data", 23, 27.0, 6.0), ("Infra", 24, 9.0, 2.0)]
        .into_iter()
        .flat_map(|(team, seed, middle, spread)| bell(seed, 48, middle, spread).into_iter().map(move |minutes| Row::named(team, &[("minutes", minutes.max(1.0))])))
        .collect();
    view! {
        <Card class="w-full max-w-2xl">
            <CardHeader>
                <CardTitle>"Deploy time"</CardTitle>
                <CardDescription>"Toggle the status"</CardDescription>
                <CardAction>
                    <Button variant=Variant::Outline size=Size::Sm on:click=move |_| status.update(|now| *now = if *now == Status::Loading { Status::Ready } else { Status::Loading })>
                        {move || if status.get() == Status::Loading { "Show data" } else { "Show loading" }}
                    </Button>
                </CardAction>
            </CardHeader>
            <CardContent>
                <BeeswarmChart data=rows status=status loading_label="Loading" aria_label="Deploy time by team">
                    <Grid vertical=true />
                    <Beeswarm data_key="minutes" label="Deploy" />
                    <BeeswarmXAxis />
                    <BeeswarmYAxis width=48.0 />
                </BeeswarmChart>
            </CardContent>
        </Card>
    }
}
// </loading>
