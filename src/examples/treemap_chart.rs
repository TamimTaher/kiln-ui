//! Examples of Treemap: one function each, between its markers.

use crate::site::Gallery;
use crate::ui::button::{Button, Size, Variant};
use crate::ui::card::{Card, CardAction, CardContent, CardDescription, CardHeader, CardTitle};
use crate::ui::chart_frame::TreeNode;
use crate::ui::charts::{ChartTooltip, Status, compact};
use crate::ui::treemap_chart::{Tile, TreemapChart, TreemapLabels};
use leptos::prelude::*;

pub const GALLERY: Gallery = Gallery {
    slug: "treemap-chart",
    title: "Treemap",
    summary: "What takes up the space: branches framed around their cells, drill-down, flat tiles and a loading state.",
    examples: &[
        ("treemap-default", "Cloud Spend Treemap", "Treemap", "Teams as framed branches of their services, sized by cost."),
        ("treemap-drilldown", "Treemap with Drill-Down", "Treemap", "Click a branch to zoom into it; a button takes you back."),
        ("treemap-portfolio", "Portfolio Treemap", "Treemap", "Other ways to cut the box up, and labels with their values."),
        ("treemap-loading", "Treemap Loading State", "Treemap", "Muted tiles while loading is on, then the real cells."),
    ],
    source: include_str!("treemap_chart.rs"),
    render,
};

fn render(slug: &str) -> AnyView {
    match slug {
        "treemap-default" => treemap_default().into_any(),
        "treemap-drilldown" => treemap_drilldown().into_any(),
        "treemap-portfolio" => treemap_portfolio().into_any(),
        "treemap-loading" => treemap_loading().into_any(),
        _ => ().into_any(),
    }
}

// <treemap-default>
fn treemap_default() -> impl IntoView {
    let data = TreeNode::branch("Cloud bill", vec![
        TreeNode::branch("Compute", vec![TreeNode::leaf("API servers", 4200.0), TreeNode::leaf("Workers", 2600.0), TreeNode::leaf("Batch jobs", 1400.0), TreeNode::leaf("CI runners", 900.0)]),
        TreeNode::branch("Storage", vec![TreeNode::leaf("Object store", 2100.0), TreeNode::leaf("Backups", 1300.0), TreeNode::leaf("Logs", 700.0)]),
        TreeNode::branch("Database", vec![TreeNode::leaf("Primary", 2400.0), TreeNode::leaf("Replicas", 1500.0), TreeNode::leaf("Cache", 600.0)]),
        TreeNode::branch("Network", vec![TreeNode::leaf("Egress", 1100.0), TreeNode::leaf("CDN", 800.0)]),
    ]);
    view! {
        <Card class="w-full max-w-2xl">
            <CardHeader>
                <CardTitle>"Treemap"</CardTitle>
                <CardDescription>"This month's cloud bill"</CardDescription>
            </CardHeader>
            <CardContent>
                <TreemapChart data=data format_value=|value| format!("${}", compact(value)) value_label="Monthly cost" aria_label="This month's cloud bill by service">
                    <TreemapLabels />
                    <ChartTooltip />
                </TreemapChart>
            </CardContent>
        </Card>
    }
}
// </treemap-default>

// <treemap-drilldown>
fn treemap_drilldown() -> impl IntoView {
    let data = TreeNode::branch("Cloud bill", vec![
        TreeNode::branch("Compute", vec![TreeNode::leaf("API servers", 4200.0), TreeNode::leaf("Workers", 2600.0), TreeNode::leaf("Batch jobs", 1400.0), TreeNode::leaf("CI runners", 900.0)]),
        TreeNode::branch("Storage", vec![TreeNode::leaf("Object store", 2100.0), TreeNode::leaf("Backups", 1300.0), TreeNode::leaf("Logs", 700.0)]),
        TreeNode::branch("Database", vec![TreeNode::leaf("Primary", 2400.0), TreeNode::leaf("Replicas", 1500.0), TreeNode::leaf("Cache", 600.0)]),
        TreeNode::branch("Network", vec![TreeNode::leaf("Egress", 1100.0), TreeNode::leaf("CDN", 800.0)]),
    ]);
    let at = RwSignal::new(Vec::<usize>::new());
    view! {
        <div class="w-full max-w-2xl rounded-xl border border-border p-5">
            <TreemapChart data=data depth=1 format_value=|value| format!("${}", compact(value)) value_label="Monthly cost" on_drill_change=Callback::new(move |path: Vec<usize>| at.set(path)) aria_label="Cloud bill; click a service to see inside it">
                <TreemapLabels />
                <ChartTooltip />
            </TreemapChart>
            <p class="mt-3 text-sm text-muted-foreground">{move || match at.get().first() {
                Some(index) => format!("Inside {}", ["Compute", "Storage", "Database", "Network"][*index]),
                None => "At the top: click a service".to_string(),
            }}</p>
        </div>
    }
}
// </treemap-drilldown>

// <treemap-portfolio>
fn treemap_portfolio() -> impl IntoView {
    let data = TreeNode::branch("Cloud bill", vec![
        TreeNode::branch("Compute", vec![TreeNode::leaf("API servers", 4200.0), TreeNode::leaf("Workers", 2600.0), TreeNode::leaf("Batch jobs", 1400.0), TreeNode::leaf("CI runners", 900.0)]),
        TreeNode::branch("Storage", vec![TreeNode::leaf("Object store", 2100.0), TreeNode::leaf("Backups", 1300.0), TreeNode::leaf("Logs", 700.0)]),
        TreeNode::branch("Database", vec![TreeNode::leaf("Primary", 2400.0), TreeNode::leaf("Replicas", 1500.0), TreeNode::leaf("Cache", 600.0)]),
        TreeNode::branch("Network", vec![TreeNode::leaf("Egress", 1100.0), TreeNode::leaf("CDN", 800.0)]),
    ]);
    view! {
        <div class="grid w-full max-w-3xl gap-4 sm:grid-cols-3">
            {[("Squarify", Tile::Squarify), ("Binary", Tile::Binary), ("Slice and dice", Tile::SliceDice)]
                .into_iter()
                .map(|(name, tile)| {
                    view! {
                        <div class="rounded-xl border border-border p-3">
                            <p class="mb-2 text-sm font-medium">{name}</p>
                            <TreemapChart data=data.clone() tile=tile gap=2.0 radius=3.0 aspect_ratio="1 / 1" drill_down=false aria_label=format!("Cloud bill, {name} tiling")>
                                <TreemapLabels show_headers=false show_values=false />
                            </TreemapChart>
                        </div>
                    }
                })
                .collect_view()}
        </div>
    }
}
// </treemap-portfolio>

// <treemap-loading>
fn treemap_loading() -> impl IntoView {
    let status = RwSignal::new(Status::Loading);
    let data = TreeNode::branch("Cloud bill", vec![
        TreeNode::branch("Compute", vec![TreeNode::leaf("API servers", 4200.0), TreeNode::leaf("Workers", 2600.0), TreeNode::leaf("Batch jobs", 1400.0), TreeNode::leaf("CI runners", 900.0)]),
        TreeNode::branch("Storage", vec![TreeNode::leaf("Object store", 2100.0), TreeNode::leaf("Backups", 1300.0), TreeNode::leaf("Logs", 700.0)]),
        TreeNode::branch("Database", vec![TreeNode::leaf("Primary", 2400.0), TreeNode::leaf("Replicas", 1500.0), TreeNode::leaf("Cache", 600.0)]),
        TreeNode::branch("Network", vec![TreeNode::leaf("Egress", 1100.0), TreeNode::leaf("CDN", 800.0)]),
    ]);
    view! {
        <Card class="w-full max-w-2xl">
            <CardHeader>
                <CardTitle>"Cloud bill"</CardTitle>
                <CardDescription>"Toggle the status"</CardDescription>
                <CardAction>
                    <Button variant=Variant::Outline size=Size::Sm on:click=move |_| status.update(|now| *now = if *now == Status::Loading { Status::Ready } else { Status::Loading })>
                        {move || if status.get() == Status::Loading { "Show data" } else { "Show loading" }}
                    </Button>
                </CardAction>
            </CardHeader>
            <CardContent>
                <TreemapChart data=data status=status loading_label="Loading" format_value=|value| format!("${}", compact(value)) value_label="Monthly cost" aria_label="This month's cloud bill">
                    <TreemapLabels />
                </TreemapChart>
            </CardContent>
        </Card>
    }
}
// </treemap-loading>
