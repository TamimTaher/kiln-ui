//! Examples of Sankey Diagram: one function each, between its markers.

use crate::site::Gallery;
use crate::ui::button::{Button, Size, Variant};
use crate::ui::card::{Card, CardContent, CardDescription, CardHeader, CardTitle};
use crate::ui::chart_layers::{ChartPattern, PatternPreset};
use crate::ui::charts::{Margin, compact};
use crate::ui::sankey_chart::{LabelOrientation, SankeyChart, SankeyData, SankeyLink, SankeyNode, SankeyTooltip};
use leptos::prelude::*;

pub const GALLERY: Gallery = Gallery {
    slug: "sankey-chart",
    title: "Sankey Diagram",
    summary: "Flows from one stage to the next, each link as wide as its value: gradient, solid and single-color links, vertical labels, hatched flows and a hover you can drive.",
    examples: &[
        ("sankey-default", "Sankey of Site Traffic", "Sankey diagram", "Visits from their sources through pages to outcomes, each link a gradient between its two nodes."),
        ("sankey-vertical-labels", "Sankey with Vertical Labels", "Sankey diagram", "Names turned to run along the nodes, so the side margins can shrink."),
        ("sankey-category-colors", "Sankey Colored by Stage", "Sankey diagram", "Nodes and links take the color of their stage instead of one each."),
        ("sankey-solid-links", "Sankey with Solid Links", "Sankey diagram", "Gradients off: every flow takes the color of the node it leaves."),
        ("sankey-single-color", "Single-Color Sankey", "Sankey diagram", "Every flow in one theme color at 30% opacity, so the widths alone carry the comparison."),
        ("sankey-no-labels", "Sankey without Labels", "Sankey diagram", "A compact diagram with no labels: you read it by hovering."),
        ("sankey-pattern-lines", "Sankey with Striped Flows", "Sankey diagram", "The flows that end in one outcome are hatched, from a pattern defined inside the chart."),
        ("sankey-legend", "Sankey with a Legend", "Sankey diagram", "Buttons beside the chart share its hovered node, so pointing at one lights everything it feeds."),
        ("sankey-patterns", "Sankey with Hatched Flows", "Sankey diagram", "Trials by channel and plan: flows into Upgraded hatched one way, flows into Churned another."),
    ],
    source: include_str!("sankey_chart.rs"),
    render,
};

fn render(slug: &str) -> AnyView {
    match slug {
        "sankey-default" => sankey_default().into_any(),
        "sankey-vertical-labels" => sankey_vertical_labels().into_any(),
        "sankey-category-colors" => sankey_category_colors().into_any(),
        "sankey-solid-links" => sankey_solid_links().into_any(),
        "sankey-single-color" => sankey_single_color().into_any(),
        "sankey-no-labels" => sankey_no_labels().into_any(),
        "sankey-pattern-lines" => sankey_pattern_lines().into_any(),
        "sankey-legend" => sankey_legend().into_any(),
        "sankey-patterns" => sankey_patterns().into_any(),
        _ => ().into_any(),
    }
}

// <sankey-default>
fn sankey_default() -> impl IntoView {
    let data = SankeyData {
        nodes: vec!["Search", "Social", "Email", "Landing page", "Pricing", "Docs", "Signed up", "Left"],
        links: vec![(0, 3, 5200.0), (1, 3, 2100.0), (2, 4, 1400.0), (3, 4, 3100.0), (3, 5, 1900.0), (3, 7, 2300.0), (4, 6, 2400.0), (4, 7, 2100.0), (5, 6, 800.0), (5, 7, 1100.0)],
    };
    view! {
        <Card class="w-full max-w-2xl">
            <CardHeader>
                <CardTitle>"Sankey Diagram"</CardTitle>
                <CardDescription>"Where a month of visits went"</CardDescription>
            </CardHeader>
            <CardContent>
                <SankeyChart data=data aria_label="Where a month of visits went, from source to sign-up">
                    <SankeyNode format_value=compact />
                    <SankeyTooltip value_label="Visits" />
                </SankeyChart>
            </CardContent>
        </Card>
    }
}
// </sankey-default>

// <sankey-vertical-labels>
fn sankey_vertical_labels() -> impl IntoView {
    let data = SankeyData {
        nodes: vec!["Search", "Social", "Email", "Landing page", "Pricing", "Docs", "Signed up", "Left"],
        links: vec![(0, 3, 5200.0), (1, 3, 2100.0), (2, 4, 1400.0), (3, 4, 3100.0), (3, 5, 1900.0), (3, 7, 2300.0), (4, 6, 2400.0), (4, 7, 2100.0), (5, 6, 800.0), (5, 7, 1100.0)],
    };
    view! {
        <div class="grid w-full max-w-3xl gap-4 sm:grid-cols-2">
            <div class="rounded-xl border border-border p-4">
                <p class="mb-2 text-sm font-medium">"Names along the nodes"</p>
                <SankeyChart data=data.clone() margin=Margin::new(8.0, 22.0, 8.0, 8.0) aspect_ratio="4 / 3" aria_label="Visits, with vertical labels">
                    <SankeyNode label_orientation=LabelOrientation::Vertical />
                    <SankeyTooltip value_label="Visits" />
                </SankeyChart>
            </div>
            <div class="rounded-xl border border-border p-4">
                <p class="mb-2 text-sm font-medium">"No labels: hover to read"</p>
                <SankeyChart data=data margin=Margin::new(8.0, 8.0, 8.0, 8.0) aspect_ratio="4 / 3" aria_label="Visits, read by hovering">
                    <SankeyNode show_labels=false />
                    <SankeyTooltip value_label="Visits" />
                </SankeyChart>
            </div>
        </div>
    }
}
// </sankey-vertical-labels>

// <sankey-category-colors>
fn sankey_category_colors() -> impl IntoView {
    let data = SankeyData {
        nodes: vec!["Search", "Social", "Email", "Landing page", "Pricing", "Docs", "Signed up", "Left"],
        links: vec![(0, 3, 5200.0), (1, 3, 2100.0), (2, 4, 1400.0), (3, 4, 3100.0), (3, 5, 1900.0), (3, 7, 2300.0), (4, 6, 2400.0), (4, 7, 2100.0), (5, 6, 800.0), (5, 7, 1100.0)],
    };
    view! {
        <Card class="w-full max-w-2xl">
            <CardHeader>
                <CardTitle>"Colored by stage"</CardTitle>
                <CardDescription>"Sources, pages, and outcomes"</CardDescription>
            </CardHeader>
            <CardContent>
                <SankeyChart data=data aria_label="Visits colored by stage">
                    <SankeyLink get_node_color=|index, _| ["var(--chart-1)", "var(--chart-1)", "var(--chart-1)", "var(--chart-2)", "var(--chart-3)", "var(--chart-3)", "var(--chart-4)", "var(--muted-foreground)"][index].to_string() use_gradient=false />
                    <SankeyNode get_node_color=|index, _| ["var(--chart-1)", "var(--chart-1)", "var(--chart-1)", "var(--chart-2)", "var(--chart-3)", "var(--chart-3)", "var(--chart-4)", "var(--muted-foreground)"][index].to_string() format_value=compact />
                    <SankeyTooltip value_label="Visits" />
                </SankeyChart>
            </CardContent>
        </Card>
    }
}
// </sankey-category-colors>

// <sankey-solid-links>
fn sankey_solid_links() -> impl IntoView {
    let data = SankeyData {
        nodes: vec!["Email", "Chat", "Phone", "Tier 1", "Tier 2", "Solved", "Refunded", "Escalated"],
        links: vec![(0, 3, 420.0), (1, 3, 610.0), (2, 4, 180.0), (2, 3, 90.0), (3, 5, 760.0), (3, 4, 360.0), (4, 5, 310.0), (4, 6, 140.0), (4, 7, 90.0)],
    };
    view! {
        <SankeyChart data=data aria_label="Support tickets from channel to outcome, with solid links">
            <SankeyLink use_gradient=false />
            <SankeyNode />
            <SankeyTooltip value_label="Tickets" />
        </SankeyChart>
    }
}
// </sankey-solid-links>

// <sankey-single-color>
fn sankey_single_color() -> impl IntoView {
    let data = SankeyData {
        nodes: vec!["Email", "Chat", "Phone", "Tier 1", "Tier 2", "Solved", "Refunded", "Escalated"],
        links: vec![(0, 3, 420.0), (1, 3, 610.0), (2, 4, 180.0), (2, 3, 90.0), (3, 5, 760.0), (3, 4, 360.0), (4, 5, 310.0), (4, 6, 140.0), (4, 7, 90.0)],
    };
    view! {
        <SankeyChart data=data aria_label="Support tickets from channel to outcome, in one color">
            <SankeyLink stroke="var(--chart-1)" stroke_opacity=0.3 use_gradient=false />
            <SankeyNode fill="var(--chart-1)" />
            <SankeyTooltip value_label="Tickets" />
        </SankeyChart>
    }
}
// </sankey-single-color>

// <sankey-no-labels>
fn sankey_no_labels() -> impl IntoView {
    let data = SankeyData {
        nodes: vec!["Email", "Chat", "Phone", "Tier 1", "Tier 2", "Solved", "Refunded", "Escalated"],
        links: vec![(0, 3, 420.0), (1, 3, 610.0), (2, 4, 180.0), (2, 3, 90.0), (3, 5, 760.0), (3, 4, 360.0), (4, 5, 310.0), (4, 6, 140.0), (4, 7, 90.0)],
    };
    view! {
        <SankeyChart data=data margin=Margin::new(8.0, 8.0, 8.0, 8.0) aspect_ratio="2 / 1" class="mx-auto max-w-md" aria_label="Support tickets from channel to outcome, without labels">
            <SankeyNode show_labels=false show_value_labels=false />
            <SankeyTooltip value_label="Tickets" />
        </SankeyChart>
    }
}
// </sankey-no-labels>

// <sankey-pattern-lines>
fn sankey_pattern_lines() -> impl IntoView {
    let data = SankeyData {
        nodes: vec!["Search", "Social", "Email", "Landing page", "Pricing", "Docs", "Signed up", "Left"],
        links: vec![(0, 3, 5200.0), (1, 3, 2100.0), (2, 4, 1400.0), (3, 4, 3100.0), (3, 5, 1900.0), (3, 7, 2300.0), (4, 6, 2400.0), (4, 7, 2100.0), (5, 6, 800.0), (5, 7, 1100.0)],
    };
    view! {
        <Card class="w-full max-w-2xl">
            <CardHeader>
                <CardTitle>"Visits"</CardTitle>
                <CardDescription>"Everything that ends in leaving is hatched"</CardDescription>
            </CardHeader>
            <CardContent>
                <SankeyChart data=data aria_label="Visits, with the flows that end in leaving hatched">
                    <ChartPattern id="sankey-hatch".to_string() color="var(--muted-foreground)" size=6.0 />
                    <SankeyLink get_link_pattern=|_, target| (target == 7).then_some("sankey-hatch") />
                    <SankeyNode format_value=compact />
                    <SankeyTooltip value_label="Visits" />
                </SankeyChart>
            </CardContent>
        </Card>
    }
}
// </sankey-pattern-lines>

// <sankey-legend>
fn sankey_legend() -> impl IntoView {
    let data = SankeyData {
        nodes: vec!["Search", "Social", "Email", "Landing page", "Pricing", "Docs", "Signed up", "Left"],
        links: vec![(0, 3, 5200.0), (1, 3, 2100.0), (2, 4, 1400.0), (3, 4, 3100.0), (3, 5, 1900.0), (3, 7, 2300.0), (4, 6, 2400.0), (4, 7, 2100.0), (5, 6, 800.0), (5, 7, 1100.0)],
    };
    let hovered = RwSignal::new(None::<usize>);
    view! {
        <div class="w-full max-w-2xl rounded-xl border border-border p-5">
            <div class="mb-3 flex flex-wrap gap-2">
                {[(0, "Search"), (1, "Social"), (2, "Email")]
                    .into_iter()
                    .map(|(index, name)| view! { <Button variant=Variant::Outline size=Size::Sm on:pointerenter=move |_| hovered.set(Some(index)) on:pointerleave=move |_| hovered.set(None)>{name}</Button> })
                    .collect_view()}
            </div>
            <SankeyChart data=data hovered_node_index=hovered aria_label="Visits; hover a source above to light its flows">
                <SankeyNode format_value=compact />
            </SankeyChart>
        </div>
    }
}
// </sankey-legend>

// <sankey-patterns>
fn sankey_patterns() -> impl IntoView {
    let data = SankeyData {
        nodes: vec!["Search", "Referral", "Ads", "Starter", "Team", "Upgraded", "Churned"],
        links: vec![(0, 3, 900.0), (0, 4, 400.0), (1, 4, 520.0), (1, 3, 180.0), (2, 3, 640.0), (3, 5, 610.0), (3, 6, 1110.0), (4, 5, 640.0), (4, 6, 280.0)],
    };
    view! {
        <SankeyChart data=data aria_label="Trials by channel and plan, hatched by outcome">
            <ChartPattern id="sankey-patterns-up".to_string() color="oklch(0.72 0.19 150)" size=6.0 />
            <ChartPattern id="sankey-patterns-down".to_string() preset=PatternPreset::Dots color="var(--destructive)" size=6.0 />
            <SankeyLink get_link_pattern=|_, target| match target {
                5 => Some("sankey-patterns-up"),
                6 => Some("sankey-patterns-down"),
                _ => None,
            } />
            <SankeyNode />
            <SankeyTooltip value_label="Trials" />
        </SankeyChart>
    }
}
// </sankey-patterns>
