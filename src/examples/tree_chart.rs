//! Examples of Tree Chart: one function each, between its markers.

use crate::site::Gallery;
use crate::ui::button::{Button, Size, Variant};
use crate::ui::card::{Card, CardAction, CardContent, CardDescription, CardHeader, CardTitle};
use crate::ui::chart_frame::TreeNode;
use crate::ui::charts::{ChartTooltip, Status};
use crate::ui::tree_chart::{TreeChart, TreeLabels, TreeLayout, TreeVariant};
use leptos::prelude::*;

pub const GALLERY: Gallery = Gallery {
    slug: "tree-chart",
    title: "Tree Chart",
    summary: "Hierarchies as nodes and links: sideways, top down or in a circle, with branches that fold, and a loading state.",
    examples: &[
        ("tree-default", "Org Chart", "Tree chart", "Hover a team to light its path to the root, or click a group to fold it."),
        ("tree-radial", "Radial Dendrogram", "Tree chart", "Every leaf on the outer ring, grouped toward the center."),
        ("tree-vertical", "Vertical Site Map", "Tree chart", "A tree growing down from its root, with one branch folded until you click it."),
        ("tree-loading", "Tree Loading State", "Tree chart", "A muted stand-in until the tree loads."),
    ],
    source: include_str!("tree_chart.rs"),
    render,
};

fn render(slug: &str) -> AnyView {
    match slug {
        "tree-default" => tree_default().into_any(),
        "tree-radial" => tree_radial().into_any(),
        "tree-vertical" => tree_vertical().into_any(),
        "tree-loading" => tree_loading().into_any(),
        _ => ().into_any(),
    }
}

// <tree-default>
fn tree_default() -> impl IntoView {
    let data = TreeNode::branch("Company", vec![
        TreeNode::branch("Engineering", vec![
            TreeNode::branch("Platform", vec![TreeNode::leaf("Infra", 6.0), TreeNode::leaf("Data", 4.0)]),
            TreeNode::branch("Product", vec![TreeNode::leaf("Web", 7.0), TreeNode::leaf("Mobile", 5.0)]),
        ]),
        TreeNode::branch("Design", vec![TreeNode::leaf("Brand", 2.0), TreeNode::leaf("Research", 3.0)]),
        TreeNode::branch("Go to market", vec![TreeNode::leaf("Sales", 8.0), TreeNode::leaf("Support", 6.0), TreeNode::leaf("Docs", 2.0)]),
    ]);
    view! {
        <Card class="w-full max-w-2xl">
            <CardHeader>
                <CardTitle>"Tree Chart"</CardTitle>
                <CardDescription>"Who sits where"</CardDescription>
            </CardHeader>
            <CardContent>
                <TreeChart data=data value_label="People" aria_label="Org chart with head counts">
                    <TreeLabels />
                    <ChartTooltip />
                </TreeChart>
            </CardContent>
        </Card>
    }
}
// </tree-default>

// <tree-radial>
fn tree_radial() -> impl IntoView {
    let data = TreeNode::branch("Company", vec![
        TreeNode::branch("Engineering", vec![
            TreeNode::branch("Platform", vec![TreeNode::leaf("Infra", 6.0), TreeNode::leaf("Data", 4.0)]),
            TreeNode::branch("Product", vec![TreeNode::leaf("Web", 7.0), TreeNode::leaf("Mobile", 5.0)]),
        ]),
        TreeNode::branch("Design", vec![TreeNode::leaf("Brand", 2.0), TreeNode::leaf("Research", 3.0)]),
        TreeNode::branch("Go to market", vec![TreeNode::leaf("Sales", 8.0), TreeNode::leaf("Support", 6.0), TreeNode::leaf("Docs", 2.0)]),
    ]);
    view! {
        <TreeChart data=data layout=TreeLayout::Radial variant=TreeVariant::Cluster aspect_ratio="1 / 1" class="mx-auto max-w-md" aria_label="Org chart as a radial dendrogram">
            <TreeLabels />
            <ChartTooltip />
        </TreeChart>
    }
}
// </tree-radial>

// <tree-vertical>
fn tree_vertical() -> impl IntoView {
    let data = TreeNode::branch("Company", vec![
        TreeNode::branch("Engineering", vec![
            TreeNode::branch("Platform", vec![TreeNode::leaf("Infra", 6.0), TreeNode::leaf("Data", 4.0)]),
            TreeNode::branch("Product", vec![TreeNode::leaf("Web", 7.0), TreeNode::leaf("Mobile", 5.0)]),
        ]),
        TreeNode::branch("Design", vec![TreeNode::leaf("Brand", 2.0), TreeNode::leaf("Research", 3.0)]),
        TreeNode::branch("Go to market", vec![TreeNode::leaf("Sales", 8.0), TreeNode::leaf("Support", 6.0), TreeNode::leaf("Docs", 2.0)]),
    ]);
    view! {
        <TreeChart data=data layout=TreeLayout::Vertical default_collapsed=vec!["Engineering"] aspect_ratio="16 / 9" aria_label="Org chart, top down, with engineering folded">
            <TreeLabels />
            <ChartTooltip />
        </TreeChart>
    }
}
// </tree-vertical>

// <tree-loading>
fn tree_loading() -> impl IntoView {
    let status = RwSignal::new(Status::Loading);
    let data = TreeNode::branch("Company", vec![
        TreeNode::branch("Engineering", vec![
            TreeNode::branch("Platform", vec![TreeNode::leaf("Infra", 6.0), TreeNode::leaf("Data", 4.0)]),
            TreeNode::branch("Product", vec![TreeNode::leaf("Web", 7.0), TreeNode::leaf("Mobile", 5.0)]),
        ]),
        TreeNode::branch("Design", vec![TreeNode::leaf("Brand", 2.0), TreeNode::leaf("Research", 3.0)]),
        TreeNode::branch("Go to market", vec![TreeNode::leaf("Sales", 8.0), TreeNode::leaf("Support", 6.0), TreeNode::leaf("Docs", 2.0)]),
    ]);
    view! {
        <Card class="w-full max-w-2xl">
            <CardHeader>
                <CardTitle>"Org chart"</CardTitle>
                <CardDescription>"Toggle the status"</CardDescription>
                <CardAction>
                    <Button variant=Variant::Outline size=Size::Sm on:click=move |_| status.update(|now| *now = if *now == Status::Loading { Status::Ready } else { Status::Loading })>
                        {move || if status.get() == Status::Loading { "Show data" } else { "Show loading" }}
                    </Button>
                </CardAction>
            </CardHeader>
            <CardContent>
                <TreeChart data=data status=status loading_label="Loading" aria_label="Org chart">
                    <TreeLabels />
                </TreeChart>
            </CardContent>
        </Card>
    }
}
// </tree-loading>
