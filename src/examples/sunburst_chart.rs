//! Examples of Sunburst Chart: one function each, between its markers.

use crate::site::Gallery;
use crate::ui::card::{Card, CardContent, CardDescription, CardHeader, CardTitle};
use crate::ui::chart_frame::TreeNode;
use crate::ui::chart_layers::PatternLines;
use crate::ui::charts::ChartTooltip;
use crate::ui::sunburst_chart::{SunburstBreadcrumb, SunburstCenter, SunburstChart, SunburstHint, SunburstLabels, SunburstSegment, build_arcs};
use leptos::prelude::*;

pub const GALLERY: Gallery = Gallery {
    slug: "sunburst-chart",
    title: "Sunburst Chart",
    summary: "Hierarchies as nested rings: zoom into a branch, follow a breadcrumb, color or hatch single segments, and drive the chart from a legend.",
    examples: &[
        ("sunburst-default", "Sunburst Chart", "Sunburst chart", "Rings of a budget: hovering grows a branch, clicking zooms into it and the center zooms back out."),
        ("sunburst-breadcrumb", "Sunburst Chart with Breadcrumb", "Sunburst chart", "A breadcrumb above the chart that zooms back to any level, and a line below naming where you are."),
        ("sunburst-segment-colors", "Sunburst Chart with Segment Colors", "Sunburst chart", "An override per arc keeps one branch in color and turns the others gray."),
        ("sunburst-patterns", "Sunburst Chart with Patterns", "Sunburst chart", "Some segments hatched, from a pattern defined inside the chart."),
        ("sunburst-legend", "Sunburst Chart with Legend", "Sunburst chart", "A department list that grows a branch on hover and zooms on click."),
        ("sunburst-custom-hint", "Sunburst Chart with Custom Hint", "Sunburst chart", "No labels on the rings: a line below says what to do, and the tooltip names the hovered segment."),
    ],
    source: include_str!("sunburst_chart.rs"),
    render,
};

fn render(slug: &str) -> AnyView {
    match slug {
        "sunburst-default" => sunburst_default().into_any(),
        "sunburst-breadcrumb" => sunburst_breadcrumb().into_any(),
        "sunburst-segment-colors" => sunburst_segment_colors().into_any(),
        "sunburst-patterns" => sunburst_patterns().into_any(),
        "sunburst-legend" => sunburst_legend().into_any(),
        "sunburst-custom-hint" => sunburst_custom_hint().into_any(),
        _ => ().into_any(),
    }
}

// <sunburst-default>
fn sunburst_default() -> impl IntoView {
    let data = TreeNode::branch("Budget", vec![
        TreeNode::branch("Engineering", vec![
            TreeNode::branch("Product", vec![TreeNode::leaf("Web", 620.0), TreeNode::leaf("Mobile", 480.0)]),
            TreeNode::branch("Platform", vec![TreeNode::leaf("Infra", 540.0), TreeNode::leaf("Data", 310.0)]),
        ]),
        TreeNode::branch("Go to market", vec![TreeNode::leaf("Sales", 700.0), TreeNode::leaf("Marketing", 520.0), TreeNode::leaf("Support", 280.0)]),
        TreeNode::branch("Operations", vec![TreeNode::leaf("Finance", 190.0), TreeNode::leaf("People", 240.0), TreeNode::leaf("Legal", 120.0)]),
    ]);
    view! {
        <Card class="w-full max-w-md">
            <CardHeader>
                <CardTitle>"Sunburst Chart"</CardTitle>
                <CardDescription>"The year's budget, in $k"</CardDescription>
            </CardHeader>
            <CardContent>
                <SunburstChart data=data class="mx-auto max-w-80" aria_label="The year's budget by department and team">
                    <SunburstCenter />
                    <SunburstLabels />
                    <ChartTooltip />
                </SunburstChart>
            </CardContent>
        </Card>
    }
}
// </sunburst-default>

// <sunburst-breadcrumb>
fn sunburst_breadcrumb() -> impl IntoView {
    let data = TreeNode::branch("Budget", vec![
        TreeNode::branch("Engineering", vec![
            TreeNode::branch("Product", vec![TreeNode::leaf("Web", 620.0), TreeNode::leaf("Mobile", 480.0)]),
            TreeNode::branch("Platform", vec![TreeNode::leaf("Infra", 540.0), TreeNode::leaf("Data", 310.0)]),
        ]),
        TreeNode::branch("Go to market", vec![TreeNode::leaf("Sales", 700.0), TreeNode::leaf("Marketing", 520.0), TreeNode::leaf("Support", 280.0)]),
        TreeNode::branch("Operations", vec![TreeNode::leaf("Finance", 190.0), TreeNode::leaf("People", 240.0), TreeNode::leaf("Legal", 120.0)]),
    ]);
    let focus = RwSignal::new(String::new());
    view! {
        <Card class="w-full max-w-md">
            <CardHeader>
                <CardTitle>"Budget"</CardTitle>
                <CardDescription>"Click Engineering, then Product"</CardDescription>
            </CardHeader>
            <CardContent>
                <SunburstChart data=data focus_id=focus class="mx-auto max-w-80" aria_label="Budget; click a department to zoom into it">
                    <SunburstCenter />
                    <SunburstLabels />
                    <SunburstBreadcrumb />
                    <SunburstHint />
                </SunburstChart>
                <p class="mt-2 text-center text-xs text-muted-foreground">{move || if focus.get().is_empty() { "Showing everything".to_string() } else { format!("Zoomed into {}", focus.get()) }}</p>
            </CardContent>
        </Card>
    }
}
// </sunburst-breadcrumb>

// <sunburst-segment-colors>
fn sunburst_segment_colors() -> impl IntoView {
    let data = TreeNode::branch("Budget", vec![
        TreeNode::branch("Engineering", vec![
            TreeNode::branch("Product", vec![TreeNode::leaf("Web", 620.0), TreeNode::leaf("Mobile", 480.0)]),
            TreeNode::branch("Platform", vec![TreeNode::leaf("Infra", 540.0), TreeNode::leaf("Data", 310.0)]),
        ]),
        TreeNode::branch("Go to market", vec![TreeNode::leaf("Sales", 700.0), TreeNode::leaf("Marketing", 520.0), TreeNode::leaf("Support", 280.0)]),
        TreeNode::branch("Operations", vec![TreeNode::leaf("Finance", 190.0), TreeNode::leaf("People", 240.0), TreeNode::leaf("Legal", 120.0)]),
    ]);
    let arcs = build_arcs(&data);
    view! {
        <Card class="w-full max-w-md">
            <CardHeader>
                <CardTitle>"Budget"</CardTitle>
                <CardDescription>"One department picked out"</CardDescription>
            </CardHeader>
            <CardContent>
                <SunburstChart data=data class="mx-auto max-w-80" aria_label="Budget with go to market picked out">
                    {arcs.into_iter().enumerate().map(|(index, arc)| view! { <SunburstSegment index=index color=if arc.branch == 1 { "var(--chart-1)" } else { "var(--muted-foreground)" } /> }).collect_view()}
                    <SunburstLabels />
                    <ChartTooltip />
                </SunburstChart>
            </CardContent>
        </Card>
    }
}
// </sunburst-segment-colors>

// <sunburst-patterns>
fn sunburst_patterns() -> impl IntoView {
    let data = TreeNode::branch("Budget", vec![
        TreeNode::branch("Engineering", vec![
            TreeNode::branch("Product", vec![TreeNode::leaf("Web", 620.0), TreeNode::leaf("Mobile", 480.0).color("url(#sunburst-hatch)")]),
            TreeNode::branch("Platform", vec![TreeNode::leaf("Infra", 540.0), TreeNode::leaf("Data", 310.0)]),
        ]),
        TreeNode::branch("Go to market", vec![TreeNode::leaf("Sales", 700.0), TreeNode::leaf("Marketing", 520.0).color("url(#sunburst-hatch)"), TreeNode::leaf("Support", 280.0)]),
        TreeNode::branch("Operations", vec![TreeNode::leaf("Finance", 190.0), TreeNode::leaf("People", 240.0), TreeNode::leaf("Legal", 120.0)]),
    ]);
    view! {
        <Card class="w-full max-w-md">
            <CardHeader>
                <CardTitle>"Budget"</CardTitle>
                <CardDescription>"The unfunded teams are hatched"</CardDescription>
            </CardHeader>
            <CardContent>
                <SunburstChart data=data class="mx-auto max-w-80" aria_label="Budget with unfunded teams hatched">
                    <PatternLines id="sunburst-hatch".to_string() color="var(--chart-2)" size=6.0 stroke_width=2.0 />
                    <SunburstLabels />
                    <ChartTooltip />
                </SunburstChart>
            </CardContent>
        </Card>
    }
}
// </sunburst-patterns>

// <sunburst-legend>
fn sunburst_legend() -> impl IntoView {
    let data = TreeNode::branch("Budget", vec![
        TreeNode::branch("Engineering", vec![
            TreeNode::branch("Product", vec![TreeNode::leaf("Web", 620.0), TreeNode::leaf("Mobile", 480.0)]),
            TreeNode::branch("Platform", vec![TreeNode::leaf("Infra", 540.0), TreeNode::leaf("Data", 310.0)]),
        ]),
        TreeNode::branch("Go to market", vec![TreeNode::leaf("Sales", 700.0), TreeNode::leaf("Marketing", 520.0), TreeNode::leaf("Support", 280.0)]),
        TreeNode::branch("Operations", vec![TreeNode::leaf("Finance", 190.0), TreeNode::leaf("People", 240.0), TreeNode::leaf("Legal", 120.0)]),
    ]);
    let (focus, hovered) = (RwSignal::new(String::new()), RwSignal::new(None::<usize>));
    // The top-level arcs: their index among all arcs, their name and their total.
    let departments: Vec<(usize, String, f64)> = build_arcs(&data).into_iter().enumerate().filter(|(_, arc)| arc.depth == 1).map(|(index, arc)| (index, arc.name, arc.value)).collect();
    view! {
        <div class="flex w-full max-w-lg items-center gap-5 rounded-xl border border-border p-5">
            <SunburstChart data=data focus_id=focus hovered_index=hovered class="w-52 shrink-0" aria_label="Budget by department">
                <SunburstCenter />
            </SunburstChart>
            <ul class="flex flex-1 flex-col gap-1 text-sm">
                {departments
                    .into_iter()
                    .map(|(index, name, total)| {
                        view! {
                            <li>
                                <button
                                    type="button"
                                    class="flex w-full items-center justify-between rounded-md px-2 py-1 text-left hover:bg-muted"
                                    on:pointerenter=move |_| hovered.set(Some(index))
                                    on:pointerleave=move |_| hovered.set(None)
                                    on:click={
                                        let name = name.clone();
                                        move |_| focus.set(name.clone())
                                    }
                                >
                                    <span>{name.clone()}</span>
                                    <span class="tabular-nums text-muted-foreground">{format!("${total:.0}k")}</span>
                                </button>
                            </li>
                        }
                    })
                    .collect_view()}
            </ul>
        </div>
    }
}
// </sunburst-legend>

// <sunburst-custom-hint>
fn sunburst_custom_hint() -> impl IntoView {
    let data = TreeNode::branch("Budget", vec![
        TreeNode::branch("Engineering", vec![
            TreeNode::branch("Product", vec![TreeNode::leaf("Web", 620.0), TreeNode::leaf("Mobile", 480.0)]),
            TreeNode::branch("Platform", vec![TreeNode::leaf("Infra", 540.0), TreeNode::leaf("Data", 310.0)]),
        ]),
        TreeNode::branch("Go to market", vec![TreeNode::leaf("Sales", 700.0), TreeNode::leaf("Marketing", 520.0), TreeNode::leaf("Support", 280.0)]),
        TreeNode::branch("Operations", vec![TreeNode::leaf("Finance", 190.0), TreeNode::leaf("People", 240.0), TreeNode::leaf("Legal", 120.0)]),
    ]);
    view! {
        <SunburstChart data=data class="mx-auto max-w-80" aria_label="The year's budget by department and team, without labels">
            <SunburstCenter />
            <SunburstHint text="Hover a segment for its cost, click to zoom" />
            <ChartTooltip />
        </SunburstChart>
    }
}
// </sunburst-custom-hint>
