use crate::site::Doc;
use crate::ui::button::{Button, Size, Variant};
use crate::ui::card::{Card, CardAction, CardContent, CardDescription, CardHeader, CardTitle};
use crate::ui::chart_layers::PatternPreset;
use crate::ui::charts::{DAY, Status, date, weekday};
use crate::ui::heatmap_chart::{HeatmapCells, HeatmapChart, HeatmapInteractionProvider, HeatmapLegend, HeatmapSeparator, HeatmapTooltip, HeatmapXAxis, HeatmapYAxis, LegendVariant, LevelStyle};
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "heatmap-chart",
    group: "Proportion",
    title: "Heatmap",
    icon: crate::icons::CHART_COLUMN,
    summary: "Daily activity on a calendar grid, a column per week. Each level takes a theme shade or a pattern, and the legend picks out a level's days on hover.",
    intro: "A calendar heatmap shows a year at a glance: one cell per day, darker for busier. `data` is one entry per day, its date and its count; the chart lays them out a column per week and maps each count to one of five levels: 0, 1, 2, 3, and 4 or more. `HeatmapCells` draws the grid, so a chart without it is empty. The legend sits outside the chart, and `HeatmapInteractionProvider` is what links the two.",
    file: "src/ui/heatmap_chart.rs",
    source: include_str!("../ui/heatmap_chart.rs"),
    depends: &[],
    extra_files: &[
        ("src/ui/charts.rs", include_str!("../ui/charts.rs")),
        ("src/ui/chart_frame.rs", include_str!("../ui/chart_frame.rs")),
        ("src/ui/chart_layers.rs", include_str!("../ui/chart_layers.rs")),
        ("src/ui/chart_plot.rs", include_str!("../ui/chart_plot.rs")),
        ("src/ui/class.rs", include_str!("../ui/class.rs")),
    ],
    crates: &["cargo add leptos --features csr", crate::site::CHART_WEB],
    usage: "use crate::ui::charts::date;
use crate::ui::heatmap_chart::{HeatmapCells, HeatmapChart, HeatmapInteractionProvider, HeatmapLegend, HeatmapTooltip, HeatmapXAxis, HeatmapYAxis};

// One entry per day: its date and its count.
let data = vec![(date(2026, 1, 1), 0.0), (date(2026, 1, 2), 3.0), (date(2026, 1, 3), 1.0)];

view! {
    <HeatmapInteractionProvider>
        <div class=\"flex flex-col gap-3\">
            <HeatmapChart data=data aria_label=\"Contributions this year\">
                <HeatmapCells />
                <HeatmapXAxis />
                <HeatmapYAxis />
                <HeatmapTooltip />
            </HeatmapChart>
            <HeatmapLegend />
        </div>
    </HeatmapInteractionProvider>
}",
    a11y: "The chart is announced as an image named by `aria_label`; add `aria_description` for the takeaway, since a screen reader can't see the shape of the data. Colors alone never carry the meaning: every value is also printed, in a label, a legend or the tooltip. With reduced motion the entrance is skipped. A year of cells is a lot to describe: give the total and the busiest stretch in `aria_description`.",
    keys: &[],
    demos: &[
        ("levels", "Levels, colors and patterns", "Counts fall into five levels: 0, 1, 2, 3, and 4 or more. `level_styles` gives each level a color and, optionally, a pattern preset such as Diagonal. Pass the same list to `HeatmapLegend` so its swatches match. To recolor without patterns, `level_colors` takes the five colors alone. For a scale of your own, pass `color_scale`, a function from a count to a color."),
        ("week", "Week start and faded rows", "`week_start_day=1` starts the grid on Monday; your data needs no change, only the rows rotate. `row_opacity` on `HeatmapCells` takes one opacity per displayed row. Give `HeatmapYAxis` the same list so the weekend labels fade with their cells."),
        ("quarters", "Quarters and other groups", "Add `HeatmapSeparator` and each calendar quarter opens with a gap, a line and, with `show_labels`, its name. `spacing` widens the gap and `dashed` dashes the line. For fixed groups instead of quarters, use `group_by` as `GroupBy::Every(4)`. The example also sets `x_domain` to show January to October only."),
        ("linking", "Linking the legend", "Wrap the chart and the legend in `HeatmapInteractionProvider`. Hovering a day then lights its level's swatch, and hovering a swatch dims every day outside that level. `inactive_opacity` on `HeatmapCells` sets how far the rest fade. `variant` set to Gradient turns the legend into one bar."),
        ("size", "Cell size and scrolling", "Cells shrink to fit the width by default. For a fixed size, set `bin_size` in pixels and put the chart in an element that scrolls sideways: a long range then scrolls instead of shrinking."),
        ("many", "Many cells", "Each cell is an SVG element, and two years of days, some 730 of them, still draw at once. Past a few thousand cells, such as a year of days by hour, aggregate before you draw."),
        ("loading", "Loading state", "Pass `status` as `Status::Loading` while the counts are on their way and the grid pulses placeholder cells. Switch to Ready and the days appear in the same box."),
    ],
    demo_source: include_str!("heatmap_chart.rs"),
    render,
    api: &[
        (
            "HeatmapChart",
            &[
                ("data", "Signal<Vec<(f64, f64)>>", "required", "One entry per day: its date, in milliseconds since 1970, and its count."),
                ("x_domain", "Option<(f64, f64)>", "None", "The dates to show, in place of all of them."),
                ("bin_size", "Option<f64>", "None", "A fixed cell size in pixels. Left out, the cells shrink to fit the width."),
                ("gap", "f64", "3.0", "Pixels between cells."),
                ("level_styles", "Vec<LevelStyle>", "[]", "A `color`, and optionally a `pattern`, per level: five of them."),
                ("level_colors", "Option<[&'static str; 5]>", "None", "The five levels' colors, when no level needs a pattern."),
                ("color_scale", "Option<fn(f64) -> String>", "None", "A scale of your own, from a count to a color, in place of the levels."),
                ("week_start_day", "u32", "0", "The day a week starts on, with Sunday as 0."),
                ("status", "Signal<Status>", "Ready", "`Status::Loading` draws placeholder cells."),
                ("loading_label", "String", "\"\"", "A line of text over the loading skeleton."),
                ("animation_duration", "f64", "900.0", "How long the entrance takes, in milliseconds; 0 skips it."),
                ("class", "String", "\"\"", "Extra classes for the container."),
                ("aria_label", "String", "\"Heatmap\"", "The chart's name for screen readers."),
                ("aria_description", "String", "\"\"", "The takeaway, for screen readers."),
                ("children", "Children", "required", "The cells, the axes, a separator, a tooltip."),
            ],
        ),
        (
            "HeatmapCells",
            &[
                ("corner_radius", "f64", "2.5", "The cells' corner radius."),
                ("inactive_opacity", "f64", "0.25", "The opacity of the days outside the hovered level."),
                ("row_opacity", "Vec<f64>", "[]", "An opacity per displayed row, to fade the weekend for instance."),
            ],
        ),
        (
            "HeatmapXAxis",
            &[
            ],
        ),
        (
            "HeatmapYAxis",
            &[
                ("tick_filter", "Option<fn(usize) -> bool>", "None", "Whether a displayed row, from 0 to 6, gets its name. Left out, every other row does."),
                ("row_opacity", "Vec<f64>", "[]", "An opacity per displayed row, to match the cells'."),
            ],
        ),
        (
            "HeatmapSeparator",
            &[
                ("group_by", "GroupBy", "Quarter", "Quarter, or `GroupBy::Every(n)` for a group every n columns."),
                ("spacing", "f64", "12.0", "The gap before a group, in pixels."),
                ("show_labels", "bool", "false", "Each group's name above it."),
                ("dashed", "bool", "false", "A dashed line in place of a solid one."),
            ],
        ),
        (
            "HeatmapTooltip",
            &[
            ],
        ),
        (
            "HeatmapLegend",
            &[
                ("less_label", "&'static str", "\"Less\"", "The word before the swatches."),
                ("more_label", "&'static str", "\"More\"", "The word after them."),
                ("cell_size", "f64", "12.0", "The swatches' size, in pixels."),
                ("variant", "LegendVariant", "Cells", "Cells, or Gradient for one bar."),
                ("level_styles", "Vec<LevelStyle>", "[]", "The same styles given to the chart, so the swatches match."),
                ("class", "String", "\"\"", "Extra classes for the legend."),
            ],
        ),
        (
            "HeatmapInteractionProvider",
            &[
                ("children", "Children", "required", "The chart and its legend."),
            ],
        ),
    ],
};

demos!(hero, levels, week, quarters, linking, size, many, loading);

/// The page's sample data: a count per day, quieter at weekends.
fn activity(from: f64, days: usize) -> Vec<(f64, f64)> {
    (0..days)
        .map(|i| {
            let (t, date) = (i as f64, from + i as f64 * DAY);
            let weekend = weekday(date) == 0 || weekday(date) == 6;
            let busy = 2.2 + 1.8 * (t / 23.0).sin() + 1.4 * (t * 1.37).sin() + 0.9 * (t * 0.61).cos();
            (date, (busy * if weekend { 0.3 } else { 1.0 }).round().max(0.0))
        })
        .collect()
}

// <hero>
fn hero() -> impl IntoView {
    // activity(from, days) is this page's sample data: a count per day.
    let data = activity(date(2026, 1, 1), 365);
    view! {
        <Card class="w-full max-w-3xl">
            <CardHeader>
                <CardTitle>"Heatmap"</CardTitle>
                <CardDescription>"Contributions in 2026"</CardDescription>
            </CardHeader>
            <CardContent>
                <HeatmapInteractionProvider>
                    <HeatmapChart data=data aria_label="Contributions per day in 2026">
                        <HeatmapCells />
                        <HeatmapXAxis />
                        <HeatmapYAxis />
                        <HeatmapTooltip />
                    </HeatmapChart>
                    <HeatmapLegend class="mt-3" />
                </HeatmapInteractionProvider>
            </CardContent>
        </Card>
    }
}
// </hero>

// <levels>
fn levels() -> impl IntoView {
    // activity(from, days) is this page's sample data: a count per day.
    let data = activity(date(2026, 1, 1), 365);
    let styles = vec![
        LevelStyle { color: "color-mix(in oklab, var(--muted-foreground) 16%, transparent)", pattern: None },
        LevelStyle { color: "oklch(0.86 0.09 150)", pattern: None },
        LevelStyle { color: "oklch(0.74 0.15 150)", pattern: None },
        LevelStyle { color: "oklch(0.62 0.17 150)", pattern: None },
        LevelStyle { color: "oklch(0.72 0.19 150)", pattern: Some(PatternPreset::Diagonal) },
    ];
    view! {
        <Card class="w-full max-w-3xl">
            <CardHeader>
                <CardTitle>"Contributions"</CardTitle>
                <CardDescription>"A green scale, the busiest level hatched"</CardDescription>
            </CardHeader>
            <CardContent>
                <HeatmapChart data=data level_styles=styles.clone() aria_label="Contributions per day, in greens">
                        <HeatmapCells />
                        <HeatmapXAxis />
                        <HeatmapYAxis />
                        <HeatmapTooltip />
                </HeatmapChart>
                <HeatmapLegend class="mt-3" level_styles=styles />
            </CardContent>
        </Card>
    }
}
// </levels>

// <week>
fn week() -> impl IntoView {
    // activity(from, days) is this page's sample data: a count per day.
    let data = activity(date(2026, 1, 1), 365);
    view! {
        <Card class="w-full max-w-3xl">
            <CardHeader>
                <CardTitle>"Contributions"</CardTitle>
                <CardDescription>"Monday first, the weekend faded"</CardDescription>
            </CardHeader>
            <CardContent>
                <HeatmapChart data=data week_start_day=1 aria_label="Contributions per day, weeks starting on Monday">
                    <HeatmapCells row_opacity=vec![1.0, 1.0, 1.0, 1.0, 1.0, 0.45, 0.45] />
                    <HeatmapXAxis />
                    <HeatmapYAxis tick_filter=|row| row % 2 == 0 row_opacity=vec![1.0, 1.0, 1.0, 1.0, 1.0, 0.45, 0.45] />
                    <HeatmapTooltip />
                </HeatmapChart>
            </CardContent>
        </Card>
    }
}
// </week>

// <quarters>
fn quarters() -> impl IntoView {
    // activity(from, days) is this page's sample data: a count per day.
    let data = activity(date(2026, 1, 1), 365);
    view! {
        <Card class="w-full max-w-3xl">
            <CardHeader>
                <CardTitle>"Contributions"</CardTitle>
                <CardDescription>"January to October, by quarter"</CardDescription>
            </CardHeader>
            <CardContent>
                <HeatmapChart data=data x_domain=(date(2026, 1, 1), date(2026, 10, 31)) aria_label="Contributions per day from January to October, grouped by quarter">
                        <HeatmapCells />
                        <HeatmapXAxis />
                        <HeatmapYAxis />
                        <HeatmapTooltip />
                    <HeatmapSeparator show_labels=true dashed=true />
                </HeatmapChart>
            </CardContent>
        </Card>
    }
}
// </quarters>

// <linking>
fn linking() -> impl IntoView {
    // activity(from, days) is this page's sample data: a count per day.
    let data = activity(date(2026, 1, 1), 365);
    view! {
        <Card class="w-full max-w-3xl">
            <CardHeader>
                <CardTitle>"Contributions"</CardTitle>
                <CardDescription>"Hover a swatch"</CardDescription>
            </CardHeader>
            <CardContent>
                <HeatmapInteractionProvider>
                    <HeatmapChart data=data aria_label="Contributions per day, linked to the legend below">
                        <HeatmapCells inactive_opacity=0.12 />
                        <HeatmapXAxis />
                        <HeatmapYAxis />
                        <HeatmapTooltip />
                    </HeatmapChart>
                    <div class="mt-3 flex items-center justify-between">
                        <HeatmapLegend variant=LegendVariant::Gradient less_label="Quiet" more_label="Busy" />
                        <HeatmapLegend />
                    </div>
                </HeatmapInteractionProvider>
            </CardContent>
        </Card>
    }
}
// </linking>

// <size>
fn size() -> impl IntoView {
    // activity(from, days) is this page's sample data: a count per day.
    let data = activity(date(2026, 1, 1), 365);
    view! {
        <div class="w-full max-w-sm rounded-xl border border-border p-4">
            <p class="mb-3 text-sm font-medium">"Scroll sideways"</p>
            <div class="overflow-x-auto pb-2">
                <HeatmapChart data=data bin_size=14.0 aria_label="Contributions per day at a fixed cell size">
                    <HeatmapCells corner_radius=4.0 />
                    <HeatmapXAxis />
                    <HeatmapYAxis />
                    <HeatmapTooltip />
                </HeatmapChart>
            </div>
        </div>
    }
}
// </size>

// <many>
fn many() -> impl IntoView {
    // activity(from, days) is this page's sample data: a count per day.
    let data = activity(date(2025, 1, 1), 730);
    view! {
        <Card class="w-full max-w-3xl">
            <CardHeader>
                <CardTitle>"Two years"</CardTitle>
                <CardDescription>"730 days at the same width"</CardDescription>
            </CardHeader>
            <CardContent>
                <HeatmapChart data=data gap=2.0 aria_label="Contributions per day over two years">
                    <HeatmapCells corner_radius=1.5 />
                    <HeatmapXAxis />
                    <HeatmapTooltip />
                </HeatmapChart>
            </CardContent>
        </Card>
    }
}
// </many>

// <loading>
fn loading() -> impl IntoView {
    let status = RwSignal::new(Status::Loading);
    // activity(from, days) is this page's sample data: a count per day.
    let data = activity(date(2026, 1, 1), 365);
    view! {
        <Card class="w-full max-w-3xl">
            <CardHeader>
                <CardTitle>"Contributions"</CardTitle>
                <CardDescription>"Toggle the status"</CardDescription>
                <CardAction>
                    <Button variant=Variant::Outline size=Size::Sm on:click=move |_| status.update(|now| *now = if *now == Status::Loading { Status::Ready } else { Status::Loading })>
                        {move || if status.get() == Status::Loading { "Show data" } else { "Show loading" }}
                    </Button>
                </CardAction>
            </CardHeader>
            <CardContent>
                <HeatmapChart data=data status=status loading_label="Loading" aria_label="Contributions per day">
                        <HeatmapCells />
                        <HeatmapXAxis />
                        <HeatmapYAxis />
                        <HeatmapTooltip />
                </HeatmapChart>
            </CardContent>
        </Card>
    }
}
// </loading>
