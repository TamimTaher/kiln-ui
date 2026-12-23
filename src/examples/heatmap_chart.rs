//! Examples of Heatmap: one function each, between its markers.

use crate::site::Gallery;
use crate::ui::button::{Button, Size, Variant};
use crate::ui::card::{Card, CardAction, CardContent, CardDescription, CardHeader, CardTitle};
use crate::ui::chart_layers::PatternPreset;
use crate::ui::charts::{DAY, Status, date, weekday};
use crate::ui::heatmap_chart::{HeatmapCells, HeatmapChart, HeatmapInteractionProvider, HeatmapLegend, HeatmapSeparator, HeatmapTooltip, HeatmapXAxis, HeatmapYAxis, LegendVariant, LevelStyle};
use leptos::prelude::*;

pub const GALLERY: Gallery = Gallery {
    slug: "heatmap-chart",
    title: "Heatmap",
    summary: "Daily activity on a calendar grid: levels and patterns, faded weekends, quarters, legends, round cells, dividers, scrolling and a loading state.",
    examples: &[
        ("heatmap-default", "Contribution Heatmap", "Heatmap", "A year of daily counts in week columns, with month and weekday labels and a legend."),
        ("heatmap-patterns", "Heatmap with a Striped Level", "Heatmap", "Levels in your own colors, with one of them striped, and a legend that matches."),
        ("heatmap-weekdays", "Heatmap with Faded Weekends", "Heatmap", "Weeks start on Monday, and the weekend rows step back along with their labels."),
        ("heatmap-quarters", "Heatmap Split by Quarter", "Heatmap", "January to October, with a gap, a line and a label at the start of each quarter."),
        ("heatmap-gradient-legend", "Heatmap with a Gradient Legend", "Heatmap", "One continuous bar from quiet days to the busiest, in place of five swatches."),
        ("heatmap-dots", "Dot Heatmap", "Heatmap", "Round cells, with dividers between the quarters."),
        ("heatmap-separators-solid", "Heatmap with Solid Dividers", "Heatmap", "Plain lines between quarters with their labels above the grid, and every other weekday named."),
        ("heatmap-separators-dashed", "Heatmap with Dashed Dividers", "Heatmap", "Dashed quarter lines, and no weekday labels at all."),
        ("heatmap-active-scale", "Heatmap That Lifts on Hover", "Heatmap", "The hovered day stands out while the rest fade, and the legends light the level it belongs to."),
        ("heatmap-scroll", "Scrolling Heatmap", "Heatmap", "Cells of a fixed size that scroll sideways in a narrow card."),
        ("heatmap-loading", "Heatmap Loading State", "Heatmap", "Skeleton cells until loading is switched off, then the real ones."),
    ],
    source: include_str!("heatmap_chart.rs"),
    render,
};

fn render(slug: &str) -> AnyView {
    match slug {
        "heatmap-default" => heatmap_default().into_any(),
        "heatmap-patterns" => heatmap_patterns().into_any(),
        "heatmap-weekdays" => heatmap_weekdays().into_any(),
        "heatmap-quarters" => heatmap_quarters().into_any(),
        "heatmap-gradient-legend" => heatmap_gradient_legend().into_any(),
        "heatmap-dots" => heatmap_dots().into_any(),
        "heatmap-separators-solid" => heatmap_separators_solid().into_any(),
        "heatmap-separators-dashed" => heatmap_separators_dashed().into_any(),
        "heatmap-active-scale" => heatmap_active_scale().into_any(),
        "heatmap-scroll" => heatmap_scroll().into_any(),
        "heatmap-loading" => heatmap_loading().into_any(),
        _ => ().into_any(),
    }
}

/// The page's sample data: a count per day, quieter at weekends.
#[allow(dead_code)]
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

// <heatmap-default>
fn heatmap_default() -> impl IntoView {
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
// </heatmap-default>

// <heatmap-patterns>
fn heatmap_patterns() -> impl IntoView {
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
// </heatmap-patterns>

// <heatmap-weekdays>
fn heatmap_weekdays() -> impl IntoView {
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
// </heatmap-weekdays>

// <heatmap-quarters>
fn heatmap_quarters() -> impl IntoView {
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
// </heatmap-quarters>

// <heatmap-gradient-legend>
fn heatmap_gradient_legend() -> impl IntoView {
    // activity(from, days) is this gallery's sample data: a count per day.
    let data = activity(date(2026, 1, 1), 365);
    view! {
        <Card class="w-full max-w-3xl">
            <CardHeader>
                <CardTitle>"Contributions in 2026"</CardTitle>
                <CardDescription>"With a gradient legend"</CardDescription>
            </CardHeader>
            <CardContent>
                <HeatmapInteractionProvider>
                    <HeatmapChart data=data aria_label="Contributions in 2026">
                        <HeatmapCells />
                        <HeatmapXAxis />
                        <HeatmapYAxis />
                        <HeatmapTooltip />
                    </HeatmapChart>
                    <HeatmapLegend class="mt-3" variant=LegendVariant::Gradient less_label="Quiet" more_label="Busy" />
                </HeatmapInteractionProvider>
            </CardContent>
        </Card>
    }
}
// </heatmap-gradient-legend>

// <heatmap-dots>
fn heatmap_dots() -> impl IntoView {
    // activity(from, days) is this gallery's sample data: a count per day.
    let data = activity(date(2026, 1, 1), 365);
    view! {
        <Card class="w-full max-w-3xl">
            <CardHeader>
                <CardTitle>"Contributions in 2026"</CardTitle>
                <CardDescription>"Round cells"</CardDescription>
            </CardHeader>
            <CardContent>
                <HeatmapChart data=data aria_label="Contributions in 2026">
                    <HeatmapCells corner_radius=99.0 inactive_opacity=0.5 />
                    <HeatmapXAxis />
                    <HeatmapYAxis />
                    <HeatmapTooltip />
                    <HeatmapSeparator />
                </HeatmapChart>
            </CardContent>
        </Card>
    }
}
// </heatmap-dots>

// <heatmap-separators-solid>
fn heatmap_separators_solid() -> impl IntoView {
    // activity(from, days) is this gallery's sample data: a count per day.
    let data = activity(date(2026, 1, 1), 365);
    view! {
        <Card class="w-full max-w-3xl">
            <CardHeader>
                <CardTitle>"Contributions in 2026"</CardTitle>
                <CardDescription>"Solid lines between quarters"</CardDescription>
            </CardHeader>
            <CardContent>
                <HeatmapChart data=data aria_label="Contributions in 2026">
                    <HeatmapCells />
                    <HeatmapYAxis tick_filter=|row| row % 2 == 1 />
                    <HeatmapTooltip />
                    <HeatmapSeparator show_labels=true />
                </HeatmapChart>
            </CardContent>
        </Card>
    }
}
// </heatmap-separators-solid>

// <heatmap-separators-dashed>
fn heatmap_separators_dashed() -> impl IntoView {
    // activity(from, days) is this gallery's sample data: a count per day.
    let data = activity(date(2026, 1, 1), 365);
    view! {
        <Card class="w-full max-w-3xl">
            <CardHeader>
                <CardTitle>"Contributions in 2026"</CardTitle>
                <CardDescription>"Dashed lines, no weekday labels"</CardDescription>
            </CardHeader>
            <CardContent>
                <HeatmapChart data=data aria_label="Contributions in 2026">
                    <HeatmapCells />
                    <HeatmapXAxis />
                    <HeatmapTooltip />
                    <HeatmapSeparator dashed=true spacing=8.0 />
                </HeatmapChart>
            </CardContent>
        </Card>
    }
}
// </heatmap-separators-dashed>

// <heatmap-active-scale>
fn heatmap_active_scale() -> impl IntoView {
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
// </heatmap-active-scale>

// <heatmap-scroll>
fn heatmap_scroll() -> impl IntoView {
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
// </heatmap-scroll>

// <heatmap-loading>
fn heatmap_loading() -> impl IntoView {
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
// </heatmap-loading>
