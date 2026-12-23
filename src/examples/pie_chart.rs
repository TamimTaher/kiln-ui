//! Examples of Pie Chart: one function each, between its markers.

use crate::site::Gallery;
use crate::ui::pie_chart::{PieLabelPosition, PieRing};
use crate::ui::button::{Button, Size, Variant};
use crate::ui::card::{Card, CardContent, CardDescription, CardHeader, CardTitle};
use crate::ui::chart_frame::{ChartLegend, ChartLegendHoverProvider, Datum, palette};
use crate::ui::chart_layers::{ChartPattern, LinearGradient, PatternPreset};
use crate::ui::charts::{ChartTooltip, compact};
use crate::ui::pie_chart::{HoverEffect, PieCenter, PieChart, PieSlice};
use crate::ui::select::Select;
use leptos::prelude::*;
use std::f64::consts::FRAC_PI_2;

pub const GALLERY: Gallery = Gallery {
    slug: "pie-chart",
    title: "Pie Chart",
    summary: "Pies and donuts for parts of a whole: center totals, legends, half donuts, hover effects, glows, gradients and patterns.",
    examples: &[
        ("pie-default", "Pie Chart", "Pie chart", "Revenue across five categories. The hovered slice moves out and the others dim."),
        ("pie-center", "Donut Chart with Center Total", "Pie chart", "The total sits in the hole and changes to the hovered slice's value and label."),
        ("pie-center-custom", "Donut Chart with Custom Center", "Pie chart", "The center is your own markup over the chart: the total at rest, the hovered line's figures otherwise."),
        ("pie-hover-legend", "Pie Chart with Legend", "Pie chart", "A donut and a legend with values share one hovered index, so each highlights the other."),
        ("pie-half-donut", "Half Donut Chart", "Pie chart", "Rounded, spaced slices on a half circle."),
        ("pie-pattern", "Pie Chart with Pattern", "Pie chart", "One slice hatched, from a pattern defined inside the chart, and one filled with a gradient."),
        ("pie-pattern-presets", "Pie Chart with Pattern Presets", "Pie chart", "A bill by service, each slice filled with a different pattern preset over a tint of its color."),
        ("pie-pattern-tile", "Pie Chart with a Pattern Tile", "Pie chart", "One slice filled with a tile of your own, plus signs drawn as plain SVG, beside the presets."),
        ("pie-center-share", "Donut Chart with Share in the Center", "Pie chart", "The center shows the total at rest, then the hovered slice's value and its share in the slice's color."),
        ("pie-hover-effects", "Pie Chart with Hover Effects", "Pie chart", "A solid pie with a switch between its hover effects: the slice moves out, grows, or stays where it is."),
        ("pie-donut-grow", "Donut Chart with Grow Hover", "Pie chart", "The hovered slice grows outward instead of moving, and the center changes to its value."),
        ("pie-glow", "Donut Chart with Glow", "Pie chart", "Rounded, spaced slices, and the hovered one glows in its own color."),
        ("pie-gradients", "Pie Chart with Gradients", "Pie chart", "Every slice filled with a gradient between two theme colors."),
        ("pie-patterns", "Donut Chart with Patterns", "Pie chart", "A donut whose slices each carry their own pattern."),
        ("pie-no-separators", "Pie Chart without Separators", "Pie chart", "Neighboring slices touch along a clean edge."),
        ("pie-outside-values", "Pie Chart with Outside Values", "Pie chart", "Leader lines connect each slice to its numeric label."),
        ("pie-custom-values", "Pie Chart with Custom Labels", "Pie chart", "The formatted values sit outside the pie without leader lines."),
        ("pie-inside-labels", "Pie Chart with Inside Labels", "Pie chart", "Category names are drawn inside the slices."),
        ("pie-donut", "Donut Chart", "Pie chart", "A simple donut shows shares around an empty center."),
        ("pie-selected-slice", "Donut Chart with a Highlighted Slice", "Pie chart", "One slice stays enlarged as the reader explores the others."),
        ("pie-concentric", "Concentric Pie Chart", "Pie chart", "Compare the distribution of two periods on the same center."),
        ("pie-select-slice", "Interactive Donut Chart", "Pie chart", "Choose a category to highlight its slice and display its value in the center."),
    ],
    source: include_str!("pie_chart.rs"),
    render,
};

fn render(slug: &str) -> AnyView {
    match slug {
        "pie-default" => pie_default().into_any(),
        "pie-center" => pie_center().into_any(),
        "pie-center-custom" => pie_center_custom().into_any(),
        "pie-hover-legend" => pie_hover_legend().into_any(),
        "pie-half-donut" => pie_half_donut().into_any(),
        "pie-pattern" => pie_pattern().into_any(),
        "pie-pattern-presets" => pie_pattern_presets().into_any(),
        "pie-pattern-tile" => pie_pattern_tile().into_any(),
        "pie-center-share" => pie_center_share().into_any(),
        "pie-hover-effects" => pie_hover_effects().into_any(),
        "pie-donut-grow" => pie_donut_grow().into_any(),
        "pie-glow" => pie_glow().into_any(),
        "pie-gradients" => pie_gradients().into_any(),
        "pie-patterns" => pie_patterns().into_any(),
        "pie-no-separators" => pie_no_separators().into_any(),
        "pie-outside-values" => pie_outside_values().into_any(),
        "pie-custom-values" => pie_custom_values().into_any(),
        "pie-inside-labels" => pie_inside_labels().into_any(),
        "pie-donut" => pie_donut().into_any(),
        "pie-selected-slice" => pie_selected_slice().into_any(),
        "pie-concentric" => pie_concentric().into_any(),
        "pie-select-slice" => pie_select_slice().into_any(),
        _ => ().into_any(),
    }
}

// <pie-no-separators>
fn pie_no_separators() -> impl IntoView {
    let data = vec![
        Datum::new("Books", 94.0),
        Datum::new("Music", 72.0),
        Datum::new("Games", 64.0),
        Datum::new("Film", 48.0),
    ];
    view! {
        <PieChart data=data class="mx-auto max-w-80" aria_label="Library loans by format without slice separators" separator_width=0.0>
            <ChartTooltip />
        </PieChart>
    }
}
// </pie-no-separators>

// <pie-outside-values>
fn pie_outside_values() -> impl IntoView {
    let data = vec![
        Datum::new("Books", 94.0),
        Datum::new("Music", 72.0),
        Datum::new("Games", 64.0),
        Datum::new("Film", 48.0),
    ];
    view! {
        <PieChart data=data class="mx-auto max-w-80" aria_label="Library loans with values outside the pie" label_position=PieLabelPosition::Outside separator_width=1.5 hover_offset=0.0>
            <ChartTooltip />
        </PieChart>
    }
}
// </pie-outside-values>

// <pie-custom-values>
fn pie_custom_values() -> impl IntoView {
    let data = vec![
        Datum::new("Books", 94.0),
        Datum::new("Music", 72.0),
        Datum::new("Games", 64.0),
        Datum::new("Film", 48.0),
    ];
    view! {
        <PieChart data=data class="mx-auto max-w-80" aria_label="Library loans with custom labels outside the pie" label_position=PieLabelPosition::Outside show_leader_lines=false hover_offset=0.0 label_text=Callback::new(|item: Datum| format!("{:.0} loans", item.value))>
            <ChartTooltip />
        </PieChart>
    }
}
// </pie-custom-values>

// <pie-inside-labels>
fn pie_inside_labels() -> impl IntoView {
    let data = vec![
        Datum::new("Books", 94.0),
        Datum::new("Music", 72.0),
        Datum::new("Games", 64.0),
        Datum::new("Film", 48.0),
    ];
    view! {
        <PieChart data=data class="mx-auto max-w-80" aria_label="Library loans with category labels inside the pie" label_position=PieLabelPosition::Inside hover_offset=0.0 label_text=Callback::new(|item: Datum| item.label)>
            <ChartTooltip />
        </PieChart>
    }
}
// </pie-inside-labels>

// <pie-donut>
fn pie_donut() -> impl IntoView {
    let data = vec![
        Datum::new("Books", 94.0),
        Datum::new("Music", 72.0),
        Datum::new("Games", 64.0),
        Datum::new("Film", 48.0),
    ];
    view! {
        <PieChart data=data class="mx-auto max-w-80" aria_label="Library loans as a donut" inner_radius=60.0 separator_width=2.0>
            <ChartTooltip />
        </PieChart>
    }
}
// </pie-donut>

// <pie-selected-slice>
fn pie_selected_slice() -> impl IntoView {
    let data = vec![
        Datum::new("Books", 94.0),
        Datum::new("Music", 72.0),
        Datum::new("Games", 64.0),
        Datum::new("Film", 48.0),
    ];
    view! {
        <PieChart data=data class="mx-auto max-w-80" aria_label="Library loans with the Music slice highlighted" inner_radius=60.0 separator_width=2.0 selected_index=Some(1)>
            <ChartTooltip />
        </PieChart>
    }
}
// </pie-selected-slice>

// <pie-concentric>
fn pie_concentric() -> impl IntoView {
    let loans = |period: &str, counts: [f64; 4]| {
        ["Books", "Music", "Games", "Film"]
            .into_iter()
            .zip(counts)
            .map(|(format, count)| Datum::new(format!("{format} · {period}"), count))
            .collect::<Vec<_>>()
    };
    let earlier = loans("Earlier", [62.0, 49.0, 34.0, 39.0]);
    let recent = loans("Recent", [94.0, 72.0, 64.0, 48.0]);
    view! {
        <PieChart data=earlier outer_ratio=0.57 hover_offset=0.0 class="mx-auto max-w-80" aria_label="Library loans by format: earlier period inside and recent period outside">
            <PieRing data=recent inner_ratio=0.65 pad_angle=0.025 />
            <ChartTooltip />
        </PieChart>
    }
}
// </pie-concentric>

// <pie-select-slice>
fn pie_select_slice() -> impl IntoView {
    let data = vec![
        Datum::new("Books", 94.0),
        Datum::new("Music", 72.0),
        Datum::new("Games", 64.0),
        Datum::new("Film", 48.0),
    ];
    let selected = RwSignal::new(Some(0_usize));
    let choices = data.iter().map(|item| item.label.clone()).collect::<Vec<_>>();
    view! {
        <div class="grid w-full max-w-sm gap-2">
            <div class="flex items-center justify-end gap-2 text-sm">
                <label for="pie-format-select">"Format"</label>
                <Select id="pie-format-select" label="Format" class="bg-background" on_change=move |value: String| selected.set(value.parse().ok())>
                    {choices.into_iter().enumerate().map(|(index, name)| view! { <option value=index.to_string()>{name}</option> }).collect_view()}
                </Select>
            </div>
            <PieChart data=data inner_radius=55.0 selected_index=selected selection_ring=true separator_width=2.0 aria_label="Library loans by format with a selected slice">
                <PieCenter />
                <ChartTooltip />
            </PieChart>
        </div>
    }
}
// </pie-select-slice>


// <pie-default>
fn pie_default() -> impl IntoView {
    let data = vec![
        Datum::new("Subscriptions", 48200.0),
        Datum::new("Services", 21400.0),
        Datum::new("Hardware", 12800.0),
        Datum::new("Training", 7600.0),
        Datum::new("Other", 3100.0),
    ];
    view! {
        <PieChart data=data class="mx-auto max-w-64" aria_label="Revenue by category">
            <ChartTooltip />
        </PieChart>
    }
}
// </pie-default>

// <pie-center>
fn pie_center() -> impl IntoView {
    let data = vec![
        Datum::new("Chrome", 6180.0),
        Datum::new("Safari", 2240.0),
        Datum::new("Firefox", 860.0),
        Datum::new("Edge", 540.0),
        Datum::new("Other", 310.0),
    ];
    view! {
        <Card class="w-full max-w-sm">
            <CardHeader>
                <CardTitle>"Visits by browser"</CardTitle>
                <CardDescription>"Hover a slice"</CardDescription>
            </CardHeader>
            <CardContent>
                <PieChart data=data inner_radius=74.0 class="mx-auto max-w-64" aria_label="Visits by browser, as a donut with the total in the middle">
                    <PieCenter default_label="Visits" format_value=compact />
                </PieChart>
            </CardContent>
        </Card>
    }
}
// </pie-center>

// <pie-center-custom>
fn pie_center_custom() -> impl IntoView {
    let data = Signal::stored(vec![
        Datum::new("Subscriptions", 48200.0),
        Datum::new("Services", 21400.0),
        Datum::new("Hardware", 12800.0),
        Datum::new("Training", 7600.0),
        Datum::new("Other", 3100.0),
    ]);
    let hovered = RwSignal::new(None::<usize>);
    view! {
        <div class="relative mx-auto w-full max-w-64">
            <PieChart data=data inner_radius=80.0 hovered_index=hovered aria_label="Revenue by product line" />
            <div class="pointer-events-none absolute inset-0 flex flex-col items-center justify-center text-center">
                {move || {
                    let slices = data.get();
                    let total: f64 = slices.iter().map(|slice| slice.value).sum();
                    match hovered.get().and_then(|index| slices.get(index).cloned().map(|slice| (index, slice))) {
                        Some((_, slice)) => view! {
                            <p class="text-xs text-muted-foreground">{slice.label.clone()}</p>
                            <p class="text-2xl font-semibold tabular-nums">{format!("${}", compact(slice.value))}</p>
                            <p class="text-xs text-muted-foreground">"this quarter"</p>
                        }
                        .into_any(),
                        None => view! {
                            <p class="text-xs text-muted-foreground">"All product lines"</p>
                            <p class="text-2xl font-semibold tabular-nums">{format!("${}", compact(total))}</p>
                            <p class="text-xs text-muted-foreground">"5 lines"</p>
                        }
                        .into_any(),
                    }
                }}
            </div>
        </div>
    }
}
// </pie-center-custom>

// <pie-hover-legend>
fn pie_hover_legend() -> impl IntoView {
    let data = vec![
        Datum::new("Chrome", 6180.0),
        Datum::new("Safari", 2240.0),
        Datum::new("Firefox", 860.0),
        Datum::new("Edge", 540.0),
        Datum::new("Other", 310.0),
    ];
    view! {
        <ChartLegendHoverProvider>
            <div class="flex w-full max-w-md items-center gap-6 rounded-xl border border-border p-5">
                <PieChart data=data inner_radius=52.0 class="w-44 shrink-0" aria_label="Visits by browser">
                    <PieCenter default_label="Visits" format_value=compact />
                </PieChart>
                <ChartLegend
                    vertical=true
                    class="flex-1"
                    items=["Chrome", "Safari", "Firefox", "Edge", "Other"].into_iter().enumerate().map(|(i, name)| (name.to_string(), palette(i))).collect()
                    values=vec!["61%".to_string(), "22%".to_string(), "8%".to_string(), "5%".to_string(), "3%".to_string()]
                />
            </div>
        </ChartLegendHoverProvider>
    }
}
// </pie-hover-legend>

// <pie-half-donut>
fn pie_half_donut() -> impl IntoView {
    let data = vec![Datum::new("Photos", 48.0), Datum::new("Video", 31.0), Datum::new("Documents", 12.0), Datum::new("Backups", 9.0)];
    view! {
        <Card class="w-full max-w-md">
            <CardHeader>
                <CardTitle>"Storage used"</CardTitle>
                <CardDescription>"By kind, in GB"</CardDescription>
            </CardHeader>
            <CardContent>
                <PieChart data=data inner_radius=92.0 start_angle={-FRAC_PI_2} end_angle=FRAC_PI_2 pad_angle=0.04 corner_radius=5.0 aspect_ratio="2 / 1" aria_label="Storage used by kind, as a half donut">
                    <ChartTooltip />
                </PieChart>
            </CardContent>
        </Card>
    }
}
// </pie-half-donut>

// <pie-pattern>
fn pie_pattern() -> impl IntoView {
    let data = vec![Datum::new("Team", 420.0), Datum::new("Solo", 310.0), Datum::new("Enterprise", 140.0), Datum::new("Trial", 230.0).color("url(#pie-hatch)")];
    view! {
        <Card class="w-full max-w-sm">
            <CardHeader>
                <CardTitle>"Plan mix"</CardTitle>
                <CardDescription>"The trial slice is hatched"</CardDescription>
            </CardHeader>
            <CardContent>
                <PieChart data=data inner_radius=56.0 pad_angle=0.02 class="mx-auto max-w-64" aria_label="Customers by plan, with trials hatched">
                    <ChartPattern id="pie-hatch".to_string() color="var(--chart-2)" size=7.0 stroke_width=2.5 />
                    <LinearGradient id="pie-glow" stops=vec![(0.0, "var(--chart-1)", 1.0), (1.0, "var(--chart-4)", 1.0)] />
                    <PieSlice index=0 fill="url(#pie-glow)" />
                    <ChartTooltip />
                </PieChart>
            </CardContent>
        </Card>
    }
}
// </pie-pattern>

// <pie-pattern-presets>
fn pie_pattern_presets() -> impl IntoView {
    let data = vec![
        Datum::new("Compute", 4200.0).color("url(#pie-presets-a)"),
        Datum::new("Storage", 2600.0).color("url(#pie-presets-b)"),
        Datum::new("Network", 1500.0).color("url(#pie-presets-c)"),
        Datum::new("Support", 900.0).color("url(#pie-presets-d)"),
    ];
    view! {
        <PieChart data=data class="mx-auto max-w-64" aria_label="Monthly bill by service, each slice with its own pattern">
            <ChartPattern id="pie-presets-a".to_string() preset=PatternPreset::Diagonal color="var(--chart-1)" background="color-mix(in oklab, var(--chart-1) 18%, transparent)".to_string() size=7.0 />
            <ChartPattern id="pie-presets-b".to_string() preset=PatternPreset::Horizontal color="var(--chart-2)" background="color-mix(in oklab, var(--chart-2) 18%, transparent)".to_string() size=7.0 />
            <ChartPattern id="pie-presets-c".to_string() preset=PatternPreset::Dots color="var(--chart-3)" background="color-mix(in oklab, var(--chart-3) 18%, transparent)".to_string() size=7.0 />
            <ChartPattern id="pie-presets-d".to_string() preset=PatternPreset::Grid color="var(--chart-4)" background="color-mix(in oklab, var(--chart-4) 18%, transparent)".to_string() size=7.0 />
            <ChartTooltip />
        </PieChart>
    }
}
// </pie-pattern-presets>

// <pie-pattern-tile>
fn pie_pattern_tile() -> impl IntoView {
    let data = vec![Datum::new("Team", 420.0).color("url(#pie-tile-plus)"), Datum::new("Solo", 310.0), Datum::new("Enterprise", 140.0).color("url(#pie-tile-dots)"), Datum::new("Trial", 230.0)];
    view! {
        <PieChart data=data pad_angle=0.02 class="mx-auto max-w-64" aria_label="Customers by plan, one slice with a custom pattern tile">
            <defs>
                <pattern id="pie-tile-plus" width="10" height="10" patternUnits="userSpaceOnUse">
                    <rect width="10" height="10" fill="color-mix(in oklab, var(--chart-1) 18%, transparent)" />
                    <path d="M5 2v6M2 5h6" stroke="var(--chart-1)" stroke-width="1.5" />
                </pattern>
            </defs>
            <ChartPattern id="pie-tile-dots".to_string() preset=PatternPreset::Dots color="var(--chart-3)" size=6.0 />
            <ChartTooltip />
        </PieChart>
    }
}
// </pie-pattern-tile>

// <pie-center-share>
fn pie_center_share() -> impl IntoView {
    let data = Signal::stored(vec![
        Datum::new("Subscriptions", 48200.0),
        Datum::new("Services", 21400.0),
        Datum::new("Hardware", 12800.0),
        Datum::new("Training", 7600.0),
        Datum::new("Other", 3100.0),
    ]);
    let hovered = RwSignal::new(None::<usize>);
    view! {
        <div class="relative mx-auto w-full max-w-64">
            <PieChart data=data inner_radius=80.0 hovered_index=hovered aria_label="Revenue by product line" />
            <div class="pointer-events-none absolute inset-0 flex flex-col items-center justify-center text-center">
                {move || {
                    let slices = data.get();
                    let total: f64 = slices.iter().map(|slice| slice.value).sum();
                    match hovered.get().and_then(|index| slices.get(index).cloned().map(|slice| (index, slice))) {
                        Some((index, slice)) => view! {
                            <p class="text-2xl font-semibold tabular-nums">{format!("${}", compact(slice.value))}</p>
                            <p class="text-sm font-medium tabular-nums" style=format!("color:{}", palette(index))>{format!("{:.0}% {}", slice.value / total * 100.0, slice.label)}</p>
                        }
                        .into_any(),
                        None => view! {
                            <p class="text-2xl font-semibold tabular-nums">{format!("${}", compact(total))}</p>
                            <p class="text-sm text-muted-foreground">"Total"</p>
                        }
                        .into_any(),
                    }
                }}
            </div>
        </div>
    }
}
// </pie-center-share>

// <pie-hover-effects>
fn pie_hover_effects() -> impl IntoView {
    let data = Signal::stored(vec![
        Datum::new("Subscriptions", 48200.0),
        Datum::new("Services", 21400.0),
        Datum::new("Hardware", 12800.0),
        Datum::new("Training", 7600.0),
        Datum::new("Other", 3100.0),
    ]);
    let effect = RwSignal::new(HoverEffect::Offset);
    view! {
        <div class="flex w-full max-w-64 flex-col items-center gap-4">
            <div class="flex gap-1">
                <Button variant=Variant::Outline size=Size::Sm on:click=move |_| effect.set(HoverEffect::Offset)>"Move out"</Button>
                <Button variant=Variant::Outline size=Size::Sm on:click=move |_| effect.set(HoverEffect::Grow)>"Grow"</Button>
                <Button variant=Variant::Outline size=Size::Sm on:click=move |_| effect.set(HoverEffect::None)>"Stay"</Button>
            </div>
            {move || {
                let chosen = effect.get();
                view! {
                    <PieChart data=data class="w-full" animation_duration=0.0 aria_label="Revenue by category, with a choice of hover effects">
                        {(0..5).map(|i| view! { <PieSlice index=i hover_effect=chosen /> }).collect_view()}
                        <ChartTooltip />
                    </PieChart>
                }
            }}
        </div>
    }
}
// </pie-hover-effects>

// <pie-donut-grow>
fn pie_donut_grow() -> impl IntoView {
    let data = vec![
        Datum::new("Subscriptions", 48200.0),
        Datum::new("Services", 21400.0),
        Datum::new("Hardware", 12800.0),
        Datum::new("Training", 7600.0),
        Datum::new("Other", 3100.0),
    ];
    view! {
        <PieChart data=data inner_radius=70.0 class="mx-auto max-w-64" aria_label="Revenue by category">
            {(0..5).map(|i| view! { <PieSlice index=i hover_effect=HoverEffect::Grow /> }).collect_view()}
            <PieCenter default_label="Revenue" prefix="$" format_value=compact />
        </PieChart>
    }
}
// </pie-donut-grow>

// <pie-glow>
fn pie_glow() -> impl IntoView {
    let data = vec![
        Datum::new("Subscriptions", 48200.0),
        Datum::new("Services", 21400.0),
        Datum::new("Hardware", 12800.0),
        Datum::new("Training", 7600.0),
        Datum::new("Other", 3100.0),
    ];
    view! {
        <PieChart data=data inner_radius=64.0 pad_angle=0.04 corner_radius=6.0 class="mx-auto max-w-64" aria_label="Revenue by category">
            {(0..5).map(|i| view! { <PieSlice index=i show_glow=true hover_effect=HoverEffect::Grow /> }).collect_view()}
            <ChartTooltip />
        </PieChart>
    }
}
// </pie-glow>

// <pie-gradients>
fn pie_gradients() -> impl IntoView {
    let data = vec![
        Datum::new("Subscriptions", 48200.0).color("url(#pie-gradients-1)"),
        Datum::new("Services", 21400.0).color("url(#pie-gradients-2)"),
        Datum::new("Hardware", 12800.0).color("url(#pie-gradients-3)"),
        Datum::new("Training", 7600.0).color("url(#pie-gradients-4)"),
        Datum::new("Other", 3100.0).color("url(#pie-gradients-5)"),
    ];
    view! {
        <PieChart data=data class="mx-auto max-w-64" aria_label="Revenue by category">
            <LinearGradient id="pie-gradients-1" stops=vec![(0.0, "var(--chart-1)", 1.0), (1.0, "var(--chart-2)", 0.55)] />
            <LinearGradient id="pie-gradients-2" stops=vec![(0.0, "var(--chart-2)", 1.0), (1.0, "var(--chart-3)", 0.55)] />
            <LinearGradient id="pie-gradients-3" stops=vec![(0.0, "var(--chart-3)", 1.0), (1.0, "var(--chart-4)", 0.55)] />
            <LinearGradient id="pie-gradients-4" stops=vec![(0.0, "var(--chart-4)", 1.0), (1.0, "var(--chart-5)", 0.55)] />
            <LinearGradient id="pie-gradients-5" stops=vec![(0.0, "var(--chart-5)", 1.0), (1.0, "var(--chart-1)", 0.55)] />
            <ChartTooltip />
        </PieChart>
    }
}
// </pie-gradients>

// <pie-patterns>
fn pie_patterns() -> impl IntoView {
    let data = vec![
        Datum::new("Compute", 4200.0).color("url(#pie-patterns-a)"),
        Datum::new("Storage", 2600.0).color("url(#pie-patterns-b)"),
        Datum::new("Network", 1500.0).color("url(#pie-patterns-c)"),
        Datum::new("Support", 900.0).color("url(#pie-patterns-d)"),
    ];
    view! {
        <PieChart data=data inner_radius=58.0 pad_angle=0.02 class="mx-auto max-w-64" aria_label="Monthly bill by service, as a patterned donut">
            <ChartPattern id="pie-patterns-a".to_string() preset=PatternPreset::Diagonal color="var(--chart-1)" background="color-mix(in oklab, var(--chart-1) 18%, transparent)".to_string() size=7.0 />
            <ChartPattern id="pie-patterns-b".to_string() preset=PatternPreset::Dots color="var(--chart-2)" background="color-mix(in oklab, var(--chart-2) 18%, transparent)".to_string() size=7.0 />
            <ChartPattern id="pie-patterns-c".to_string() preset=PatternPreset::Vertical color="var(--chart-3)" background="color-mix(in oklab, var(--chart-3) 18%, transparent)".to_string() size=7.0 />
            <ChartPattern id="pie-patterns-d".to_string() preset=PatternPreset::Cross color="var(--chart-4)" background="color-mix(in oklab, var(--chart-4) 18%, transparent)".to_string() size=7.0 />
            <PieCenter default_label="Bill" prefix="$" format_value=compact />
        </PieChart>
    }
}
// </pie-patterns>
