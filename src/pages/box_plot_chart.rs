use crate::site::Doc;
use crate::ui::box_plot_chart::{BoxPlot, BoxPlotChart, BoxPlotTooltip, BoxPlotXAxis, BoxPlotYAxis};
use crate::ui::button::{Button, Size, Variant};
use crate::ui::card::{Card, CardAction, CardContent, CardDescription, CardHeader, CardTitle};
use crate::ui::charts::{Grid, Orientation, Row, Status};
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "box-plot-chart",
    group: "Distribution",
    title: "Box Plot",
    icon: crate::icons::CHART_COLUMN,
    summary: "Use it to compare how values spread across categories. The chart works out each box's median, quartiles and outliers from the raw rows, and it turns sideways for long names.",
    intro: "A box plot sums a sample up in five numbers: the box covers the middle half, the line inside it is the median, and the whiskers reach the furthest observations that aren't outliers. Pass the raw observations with a category as each row's name; the chart works out the quartiles itself. Each `BoxPlot` summarizes one numeric column in every category.",
    file: "src/ui/box_plot_chart.rs",
    source: include_str!("../ui/box_plot_chart.rs"),
    depends: &[],
    extra_files: &[
        ("src/ui/charts.rs", include_str!("../ui/charts.rs")),
        ("src/ui/chart_frame.rs", include_str!("../ui/chart_frame.rs")),
        ("src/ui/chart_plot.rs", include_str!("../ui/chart_plot.rs")),
        ("src/ui/class.rs", include_str!("../ui/class.rs")),
    ],
    crates: &["cargo add leptos --features csr", crate::site::CHART_WEB],
    usage: "use crate::ui::box_plot_chart::{BoxPlot, BoxPlotChart, BoxPlotTooltip, BoxPlotXAxis, BoxPlotYAxis};
use crate::ui::charts::{Grid, Row};

// One row per observation: its category is the row's name.
let rows = vec![
    Row::named(\"Virginia\", &[(\"ms\", 172.0)]),
    Row::named(\"Virginia\", &[(\"ms\", 201.0)]),
    Row::named(\"Sydney\", &[(\"ms\", 388.0)]),
    Row::named(\"Sydney\", &[(\"ms\", 412.0)]),
];

view! {
    <BoxPlotChart data=rows aria_label=\"Page load time by region\">
        <Grid horizontal=true />
        <BoxPlot data_key=\"ms\" label=\"Page load\" />
        <BoxPlotXAxis />
        <BoxPlotYAxis />
        <BoxPlotTooltip />
    </BoxPlotChart>
}",
    a11y: "The chart is announced as an image named by `aria_label`; add `aria_description` for the takeaway, since a screen reader can't see the shape of the data. Colors alone never carry the meaning: every value is also printed, in a label, a legend or the tooltip. With reduced motion the entrance is skipped.",
    keys: &[],
    demos: &[
        ("whiskers", "Whiskers and outliers", "Quartiles are interpolated linearly. Each whisker reaches the furthest observation within 1.5 interquartile ranges of the box, and anything beyond that is an outlier, drawn as a dot. `show_outliers=false` hides the dots. The value axis still makes room for them, so pass `domain` to the chart if you want it tighter."),
        ("horizontal", "Horizontal boxes", "Set `orientation` to Horizontal to list the categories down the side; give `BoxPlotYAxis` the `width` long names need. The guides follow the value axis, so use `Grid` with `vertical` here."),
        ("two", "Two series per category", "Add a second `BoxPlot` and each category's band splits between the series, in the order you write them. `box_width` sets each box's share of its slot, 0.62, up to 88 px wide."),
        ("loading", "Loading state", "Pass `status` as `Status::Loading` while the observations are on their way and the chart pulses a skeleton in their place. Switch to Ready and the marks appear in the same box."),
    ],
    demo_source: include_str!("box_plot_chart.rs"),
    render,
    api: &[
        (
            "BoxPlotChart",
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
            "BoxPlot",
            &[
                ("data_key", "&'static str", "required", "The key it reads from each row."),
                ("label", "String", "\"\"", "The series' name in the tooltip."),
                ("fill", "Option<String>", "the next theme color", "The box's color."),
                ("radius", "f64", "3.0", "The box's corner radius."),
                ("box_width", "f64", "0.62", "Each box's share of its slot, up to 88 px."),
                ("show_outliers", "bool", "true", "A dot for each observation beyond the whiskers."),
                ("faded_opacity", "f64", "0.35", "The other categories' opacity while one is hovered."),
            ],
        ),
        (
            "BoxPlotXAxis, BoxPlotYAxis, BoxPlotTooltip",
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

demos!(hero, whiskers, horizontal, two, loading);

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
    let rows: Vec<Row> = [("Virginia", 11, 180.0, 40.0), ("Oregon", 12, 210.0, 55.0), ("Frankfurt", 13, 260.0, 45.0), ("Singapore", 14, 340.0, 80.0), ("Sydney", 15, 390.0, 70.0)]
        .into_iter()
        .flat_map(|(region, seed, middle, spread)| {
            // A few slow requests in every region, far out in the tail.
            let slow = bell(seed + 40, 3, middle + spread * 4.0, spread * 0.4);
            bell(seed, 80, middle, spread).into_iter().chain(slow).zip(bell(seed + 20, 83, middle * 1.35, spread * 1.2)).map(move |(desktop, mobile)| Row::named(region, &[("desktop", desktop), ("mobile", mobile)]))
        })
        .collect();
    view! {
        <Card class="w-full max-w-2xl">
            <CardHeader>
                <CardTitle>"Box Plot"</CardTitle>
                <CardDescription>"Page load time by region, in ms"</CardDescription>
            </CardHeader>
            <CardContent>
                <BoxPlotChart data=rows aria_label="Page load time by region">
                    <Grid horizontal=true />
                    <BoxPlot data_key="desktop" label="Page load" />
                    <BoxPlotXAxis />
                    <BoxPlotYAxis />
                    <BoxPlotTooltip />
                </BoxPlotChart>
            </CardContent>
        </Card>
    }
}
// </hero>

// <whiskers>
fn whiskers() -> impl IntoView {
    // bell(seed, count, middle, spread) is this page's sample data: bell-shaped values, the same every time.
    let rows: Vec<Row> = [("Virginia", 11, 180.0, 40.0), ("Oregon", 12, 210.0, 55.0), ("Frankfurt", 13, 260.0, 45.0), ("Singapore", 14, 340.0, 80.0), ("Sydney", 15, 390.0, 70.0)]
        .into_iter()
        .flat_map(|(region, seed, middle, spread)| {
            // A few slow requests in every region, far out in the tail.
            let slow = bell(seed + 40, 3, middle + spread * 4.0, spread * 0.4);
            bell(seed, 80, middle, spread).into_iter().chain(slow).zip(bell(seed + 20, 83, middle * 1.35, spread * 1.2)).map(move |(desktop, mobile)| Row::named(region, &[("desktop", desktop), ("mobile", mobile)]))
        })
        .collect();
    view! {
        <Card class="w-full max-w-2xl">
            <CardHeader>
                <CardTitle>"Page load time"</CardTitle>
                <CardDescription>"No outlier dots, and a tighter axis"</CardDescription>
            </CardHeader>
            <CardContent>
                <BoxPlotChart data=rows domain=(0.0, 600.0) aria_label="Page load time by region, without outliers">
                    <Grid horizontal=true />
                    <BoxPlot data_key="desktop" label="Page load" show_outliers=false />
                    <BoxPlotXAxis />
                    <BoxPlotYAxis />
                    <BoxPlotTooltip />
                </BoxPlotChart>
            </CardContent>
        </Card>
    }
}
// </whiskers>

// <horizontal>
fn horizontal() -> impl IntoView {
    // bell(seed, count, middle, spread) is this page's sample data: bell-shaped values, the same every time.
    let rows: Vec<Row> = [("Virginia", 11, 180.0, 40.0), ("Oregon", 12, 210.0, 55.0), ("Frankfurt", 13, 260.0, 45.0), ("Singapore", 14, 340.0, 80.0), ("Sydney", 15, 390.0, 70.0)]
        .into_iter()
        .flat_map(|(region, seed, middle, spread)| {
            // A few slow requests in every region, far out in the tail.
            let slow = bell(seed + 40, 3, middle + spread * 4.0, spread * 0.4);
            bell(seed, 80, middle, spread).into_iter().chain(slow).zip(bell(seed + 20, 83, middle * 1.35, spread * 1.2)).map(move |(desktop, mobile)| Row::named(region, &[("desktop", desktop), ("mobile", mobile)]))
        })
        .collect();
    view! {
        <Card class="w-full max-w-2xl">
            <CardHeader>
                <CardTitle>"Page load time"</CardTitle>
                <CardDescription>"Categories down the side"</CardDescription>
            </CardHeader>
            <CardContent>
                <BoxPlotChart data=rows orientation=Orientation::Horizontal aspect_ratio="16 / 10" aria_label="Page load time by region, as horizontal boxes">
                    <Grid vertical=true />
                    <BoxPlot data_key="desktop" label="Page load" />
                    <BoxPlotXAxis />
                    <BoxPlotYAxis width=72.0 />
                    <BoxPlotTooltip />
                </BoxPlotChart>
            </CardContent>
        </Card>
    }
}
// </horizontal>

// <two>
fn two() -> impl IntoView {
    // bell(seed, count, middle, spread) is this page's sample data: bell-shaped values, the same every time.
    let rows: Vec<Row> = [("Virginia", 11, 180.0, 40.0), ("Oregon", 12, 210.0, 55.0), ("Frankfurt", 13, 260.0, 45.0), ("Singapore", 14, 340.0, 80.0), ("Sydney", 15, 390.0, 70.0)]
        .into_iter()
        .flat_map(|(region, seed, middle, spread)| {
            // A few slow requests in every region, far out in the tail.
            let slow = bell(seed + 40, 3, middle + spread * 4.0, spread * 0.4);
            bell(seed, 80, middle, spread).into_iter().chain(slow).zip(bell(seed + 20, 83, middle * 1.35, spread * 1.2)).map(move |(desktop, mobile)| Row::named(region, &[("desktop", desktop), ("mobile", mobile)]))
        })
        .collect();
    view! {
        <Card class="w-full max-w-2xl">
            <CardHeader>
                <CardTitle>"Desktop and mobile"</CardTitle>
                <CardDescription>"Side by side in each region"</CardDescription>
            </CardHeader>
            <CardContent>
                <BoxPlotChart data=rows aria_label="Page load time by region on desktop and mobile">
                    <Grid horizontal=true />
                    <BoxPlot data_key="desktop" label="Desktop" fill="var(--chart-1)" />
                    <BoxPlot data_key="mobile" label="Mobile" fill="var(--chart-3)" />
                    <BoxPlotXAxis />
                    <BoxPlotYAxis />
                    <BoxPlotTooltip />
                </BoxPlotChart>
            </CardContent>
        </Card>
    }
}
// </two>

// <loading>
fn loading() -> impl IntoView {
    let status = RwSignal::new(Status::Loading);
    // bell(seed, count, middle, spread) is this page's sample data: bell-shaped values, the same every time.
    let rows: Vec<Row> = [("Virginia", 11, 180.0, 40.0), ("Oregon", 12, 210.0, 55.0), ("Frankfurt", 13, 260.0, 45.0), ("Singapore", 14, 340.0, 80.0), ("Sydney", 15, 390.0, 70.0)]
        .into_iter()
        .flat_map(|(region, seed, middle, spread)| {
            // A few slow requests in every region, far out in the tail.
            let slow = bell(seed + 40, 3, middle + spread * 4.0, spread * 0.4);
            bell(seed, 80, middle, spread).into_iter().chain(slow).zip(bell(seed + 20, 83, middle * 1.35, spread * 1.2)).map(move |(desktop, mobile)| Row::named(region, &[("desktop", desktop), ("mobile", mobile)]))
        })
        .collect();
    view! {
        <Card class="w-full max-w-2xl">
            <CardHeader>
                <CardTitle>"Page load time"</CardTitle>
                <CardDescription>"Toggle the status"</CardDescription>
                <CardAction>
                    <Button variant=Variant::Outline size=Size::Sm on:click=move |_| status.update(|now| *now = if *now == Status::Loading { Status::Ready } else { Status::Loading })>
                        {move || if status.get() == Status::Loading { "Show data" } else { "Show loading" }}
                    </Button>
                </CardAction>
            </CardHeader>
            <CardContent>
                <BoxPlotChart data=rows status=status loading_label="Loading" aria_label="Page load time by region">
                    <Grid horizontal=true />
                    <BoxPlot data_key="desktop" label="Page load" />
                    <BoxPlotXAxis />
                    <BoxPlotYAxis />
                </BoxPlotChart>
            </CardContent>
        </Card>
    }
}
// </loading>
