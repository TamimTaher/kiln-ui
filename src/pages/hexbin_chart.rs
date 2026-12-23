use crate::site::Doc;
use crate::ui::button::{Button, Size, Variant};
use crate::ui::card::{Card, CardAction, CardContent, CardDescription, CardHeader, CardTitle};
use crate::ui::charts::{Row, Status};
use crate::ui::hexbin_chart::{HexbinCells, HexbinChart, HexbinGrid, HexbinLegend, HexbinTooltip, HexbinXAxis, HexbinYAxis, Reduce};
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "hexbin-chart",
    group: "Distribution",
    title: "Hexbin Chart",
    icon: crate::icons::CHART_COLUMN,
    summary: "For x/y data too dense for a scatter plot. Hexagons are shaded by how many points they hold, or by the sum or mean of a field.",
    intro: "When a scatter plot turns into one blob, a hexbin counts the blob: the plane is cut into hexagons and each is shaded by the points that fell in it. Each row is one observation, with a number under `x_data_key` and one under `y_data_key`; rows missing either are skipped. `HexbinCells` draws the hexagons, and the grid, the axes, the tooltip and the legend are optional.",
    file: "src/ui/hexbin_chart.rs",
    source: include_str!("../ui/hexbin_chart.rs"),
    depends: &[],
    extra_files: &[
        ("src/ui/charts.rs", include_str!("../ui/charts.rs")),
        ("src/ui/chart_frame.rs", include_str!("../ui/chart_frame.rs")),
        ("src/ui/chart_plot.rs", include_str!("../ui/chart_plot.rs")),
        ("src/ui/class.rs", include_str!("../ui/class.rs")),
    ],
    crates: &["cargo add leptos --features csr", crate::site::CHART_WEB],
    usage: "use crate::ui::charts::Row;
use crate::ui::hexbin_chart::{HexbinCells, HexbinChart, HexbinGrid, HexbinLegend, HexbinTooltip, HexbinXAxis, HexbinYAxis};

// One row per observation, with a number under each of the two keys.
let rows = vec![Row::named(\"\", &[(\"minutes\", 12.0), (\"pages\", 7.0)]), Row::named(\"\", &[(\"minutes\", 14.5), (\"pages\", 9.0)])];

view! {
    <HexbinChart data=rows x_data_key=\"minutes\" y_data_key=\"pages\" aria_label=\"Session length against pages viewed\">
        <HexbinGrid horizontal=true />
        <HexbinCells />
        <HexbinXAxis />
        <HexbinYAxis />
        <HexbinTooltip value_label=\"Sessions\" />
        <HexbinLegend title=\"Sessions\" />
    </HexbinChart>
}",
    a11y: "The chart is announced as an image named by `aria_label`; add `aria_description` for the takeaway, since a screen reader can't see the shape of the data. Colors alone never carry the meaning: every value is also printed, in a label, a legend or the tooltip. With reduced motion the entrance is skipped.",
    keys: &[],
    demos: &[
        ("size", "Bin size", "`bin_width` on `HexbinCells` is the distance between neighboring hexagon centers, 22 px by default. Points are binned in pixels after the chart is sized, so a narrow chart puts more of them in each bin, which keeps the hexagons a readable size on a phone. If you need the same bins at every width, aggregate the data yourself and use a heatmap."),
        ("reduce", "Sums and averages", "By default a bin's color is its count. Point `value_data_key` at a field and each bin sums it, or averages it with `reduce` set to Mean; the tooltip then shows the value and the count. `format_value` on `HexbinTooltip` formats both the panel and the legend, so they agree."),
        ("tooltip", "Tooltip content", "The panel is titled with the bin's center, read back off the axes, and lists its value. `value_label` renames that row and `format_value` prints it. `colors` on `HexbinCells` sets the steps a bin's shade runs through, lowest first."),
        ("loading", "Loading state", "Pass `status` as `Status::Loading` while the observations are on their way and the chart pulses a skeleton in their place. Switch to Ready and the marks appear in the same box."),
    ],
    demo_source: include_str!("hexbin_chart.rs"),
    render,
    api: &[
        (
            "HexbinChart",
            &[
                ("data", "Signal<Vec<Row>>", "required", "The raw observations, one row each. A row's name is its category."),
                ("x_data_key", "&'static str", "\"x\"", "The key of each row's x value."),
                ("y_data_key", "&'static str", "\"y\"", "The key of each row's y value."),
                ("x_domain", "Option<(f64, f64)>", "None", "The x axis's range, in place of the data's own."),
                ("y_domain", "Option<(f64, f64)>", "None", "The y axis's range, in place of the data's own."),
                ("status", "Signal<Status>", "Ready", "`Status::Loading` draws a skeleton."),
                ("loading_label", "String", "\"\"", "A line of text over the loading skeleton."),
                ("animation_duration", "f64", "900.0", "How long the entrance takes, in milliseconds; 0 skips it."),
                ("aspect_ratio", "&'static str", "\"16 / 10\"", "The chart's shape, unless `style` gives it a height."),
                ("class", "String", "\"\"", "Extra classes for the container."),
                ("style", "String", "\"\"", "Inline style for the container."),
                ("aria_label", "String", "\"\"", "The chart's name for screen readers."),
                ("aria_description", "String", "\"\"", "The takeaway, for screen readers."),
                ("children", "Children", "required", "The grid, the series, the axes and the tooltip."),
            ],
        ),
        (
            "HexbinCells",
            &[
                ("bin_width", "f64", "22.0", "The distance between neighboring hexagon centers, in pixels."),
                ("value_data_key", "&'static str", "\"\"", "A field to sum or average in each bin, in place of counting points."),
                ("reduce", "Reduce", "Count", "Count, Sum or Mean."),
                ("colors", "Vec<&'static str>", "five shades of --chart-1", "The colors a bin steps through, lowest first."),
                ("gap", "f64", "1.5", "Pixels between two hexagons."),
                ("fade_on_hover", "bool", "true", "Whether the other bins step back while one is hovered."),
                ("inactive_opacity", "f64", "0.35", "Their opacity then."),
            ],
        ),
        (
            "HexbinTooltip",
            &[
                ("value_label", "&'static str", "\"Value\"", "What the panel calls the value."),
                ("format_value", "Option<fn(f64) -> String>", "None", "Prints the value, in the panel and in the legend."),
            ],
        ),
        (
            "HexbinLegend",
            &[
                ("title", "String", "\"\"", "A word before the entries."),
            ],
        ),
        (
            "HexbinGrid, HexbinXAxis, HexbinYAxis",
            &[
                ("", "", "", "The kit's `Grid`, `XAxis` and `YAxis` under this chart's names; inside it they follow its scales. `num_ticks`, `format_value` and `label` apply to the axes."),
            ],
        ),
    ],
};

demos!(hero, size, reduce, tooltip, loading);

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
    let rows: Vec<Row> = bell(61, 900, 14.0, 6.0)
        .into_iter()
        .zip(bell(62, 900, 0.0, 2.2))
        .map(|(minutes, wobble)| Row::named("", &[("minutes", minutes.max(0.5)), ("pages", (2.0 + minutes.max(0.5) * 0.45 + wobble).max(1.0)), ("spend", (minutes.max(0.5) * 1.8 + wobble * 6.0).max(0.0))]))
        .collect();
    view! {
        <Card class="w-full max-w-2xl">
            <CardHeader>
                <CardTitle>"Hexbin Chart"</CardTitle>
                <CardDescription>"900 sessions: minutes against pages viewed"</CardDescription>
            </CardHeader>
            <CardContent>
                <HexbinChart data=rows x_data_key="minutes" y_data_key="pages" aria_label="Session length against pages viewed, for 900 sessions">
                    <HexbinGrid horizontal=true />
                    <HexbinCells />
                    <HexbinXAxis label="Minutes" />
                    <HexbinYAxis label="Pages" />
                    <HexbinTooltip value_label="Sessions" />
                    <HexbinLegend title="Sessions" />
                </HexbinChart>
            </CardContent>
        </Card>
    }
}
// </hero>

// <size>
fn size() -> impl IntoView {
    // bell(seed, count, middle, spread) is this page's sample data: bell-shaped values, the same every time.
    let rows = Signal::stored(bell(61, 900, 14.0, 6.0)
        .into_iter()
        .zip(bell(62, 900, 0.0, 2.2))
        .map(|(minutes, wobble)| Row::named("", &[("minutes", minutes.max(0.5)), ("pages", (2.0 + minutes.max(0.5) * 0.45 + wobble).max(1.0)), ("spend", (minutes.max(0.5) * 1.8 + wobble * 6.0).max(0.0))]))
        .collect::<Vec<Row>>());
    view! {
        <div class="grid w-full max-w-3xl gap-4 sm:grid-cols-2">
            {[("14 px", 14.0), ("34 px", 34.0)]
                .into_iter()
                .map(|(name, size)| {
                    view! {
                        <div class="rounded-xl border border-border p-4">
                            <p class="mb-2 text-sm font-medium">{name}</p>
                            <HexbinChart data=rows x_data_key="minutes" y_data_key="pages" aria_label=format!("Sessions in {name} hexagons")>
                                <HexbinCells bin_width=size />
                                <HexbinXAxis />
                                <HexbinTooltip value_label="Sessions" />
                            </HexbinChart>
                        </div>
                    }
                })
                .collect_view()}
        </div>
    }
}
// </size>

// <reduce>
fn reduce() -> impl IntoView {
    // bell(seed, count, middle, spread) is this page's sample data: bell-shaped values, the same every time.
    let rows: Vec<Row> = bell(61, 900, 14.0, 6.0)
        .into_iter()
        .zip(bell(62, 900, 0.0, 2.2))
        .map(|(minutes, wobble)| Row::named("", &[("minutes", minutes.max(0.5)), ("pages", (2.0 + minutes.max(0.5) * 0.45 + wobble).max(1.0)), ("spend", (minutes.max(0.5) * 1.8 + wobble * 6.0).max(0.0))]))
        .collect();
    view! {
        <Card class="w-full max-w-2xl">
            <CardHeader>
                <CardTitle>"Average spend"</CardTitle>
                <CardDescription>"Dollars per session, by where the session falls"</CardDescription>
            </CardHeader>
            <CardContent>
                <HexbinChart data=rows x_data_key="minutes" y_data_key="pages" aria_label="Average spend per session by session length and pages viewed">
                    <HexbinGrid horizontal=true />
                    <HexbinCells value_data_key="spend" reduce=Reduce::Mean />
                    <HexbinXAxis label="Minutes" />
                    <HexbinYAxis label="Pages" />
                    <HexbinTooltip value_label="Average spend" format_value=|value| format!("${value:.0}") />
                    <HexbinLegend title="Average spend" />
                </HexbinChart>
            </CardContent>
        </Card>
    }
}
// </reduce>

// <tooltip>
fn tooltip() -> impl IntoView {
    // bell(seed, count, middle, spread) is this page's sample data: bell-shaped values, the same every time.
    let rows: Vec<Row> = bell(61, 900, 14.0, 6.0)
        .into_iter()
        .zip(bell(62, 900, 0.0, 2.2))
        .map(|(minutes, wobble)| Row::named("", &[("minutes", minutes.max(0.5)), ("pages", (2.0 + minutes.max(0.5) * 0.45 + wobble).max(1.0)), ("spend", (minutes.max(0.5) * 1.8 + wobble * 6.0).max(0.0))]))
        .collect();
    view! {
        <Card class="w-full max-w-2xl">
            <CardHeader>
                <CardTitle>"Sessions"</CardTitle>
                <CardDescription>"Three warm steps, and a renamed row"</CardDescription>
            </CardHeader>
            <CardContent>
                <HexbinChart data=rows x_data_key="minutes" y_data_key="pages" aria_label="Session length against pages viewed, in three steps">
                    <HexbinCells colors=vec!["oklch(0.9 0.08 85)", "oklch(0.78 0.16 60)", "oklch(0.62 0.21 30)"] gap=3.0 />
                    <HexbinXAxis />
                    <HexbinYAxis />
                    <HexbinTooltip value_label="Visits in this bin" />
                    <HexbinLegend title="Visits" />
                </HexbinChart>
            </CardContent>
        </Card>
    }
}
// </tooltip>

// <loading>
fn loading() -> impl IntoView {
    let status = RwSignal::new(Status::Loading);
    // bell(seed, count, middle, spread) is this page's sample data: bell-shaped values, the same every time.
    let rows: Vec<Row> = bell(61, 900, 14.0, 6.0)
        .into_iter()
        .zip(bell(62, 900, 0.0, 2.2))
        .map(|(minutes, wobble)| Row::named("", &[("minutes", minutes.max(0.5)), ("pages", (2.0 + minutes.max(0.5) * 0.45 + wobble).max(1.0)), ("spend", (minutes.max(0.5) * 1.8 + wobble * 6.0).max(0.0))]))
        .collect();
    view! {
        <Card class="w-full max-w-2xl">
            <CardHeader>
                <CardTitle>"Sessions"</CardTitle>
                <CardDescription>"Toggle the status"</CardDescription>
                <CardAction>
                    <Button variant=Variant::Outline size=Size::Sm on:click=move |_| status.update(|now| *now = if *now == Status::Loading { Status::Ready } else { Status::Loading })>
                        {move || if status.get() == Status::Loading { "Show data" } else { "Show loading" }}
                    </Button>
                </CardAction>
            </CardHeader>
            <CardContent>
                <HexbinChart data=rows x_data_key="minutes" y_data_key="pages" status=status loading_label="Loading" aria_label="Session length against pages viewed">
                    <HexbinCells />
                    <HexbinXAxis />
                    <HexbinYAxis />
                </HexbinChart>
            </CardContent>
        </Card>
    }
}
// </loading>
