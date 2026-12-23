//! Examples of Network Chart: one function each, between its markers.

use crate::site::Gallery;
use crate::ui::button::{Button, Size, Variant};
use crate::ui::card::{Card, CardAction, CardContent, CardDescription, CardHeader, CardTitle};
use crate::ui::chart_frame::{ChartLegend, ChartLegendHoverProvider, palette};
use crate::ui::charts::{ChartTooltip, Status};
use crate::ui::network_chart::{NetworkChart, NetworkData, NetworkLabels};
use leptos::prelude::*;

pub const GALLERY: Gallery = Gallery {
    slug: "network-chart",
    title: "Network Chart",
    summary: "Graphs laid out by a force simulation: draggable nodes, groups with a legend, and a loading state.",
    examples: &[
        ("network-default", "Service Dependency Graph", "Network chart", "Services linked by their calls. Hover a node to light its neighbors, or drag one to pin it."),
        ("network-legend", "Network with a Team Legend", "Network chart", "Nodes colored by group, with a legend naming the groups."),
        ("network-loading", "Network Loading State", "Network chart", "A muted stand-in until the graph arrives."),
    ],
    source: include_str!("network_chart.rs"),
    render,
};

fn render(slug: &str) -> AnyView {
    match slug {
        "network-default" => network_default().into_any(),
        "network-legend" => network_legend().into_any(),
        "network-loading" => network_loading().into_any(),
        _ => ().into_any(),
    }
}

// <network-default>
fn network_default() -> impl IntoView {
    let data = NetworkData::new(
        &[
            ("gateway", "Edge", 9.0), ("cdn", "Edge", 4.0), ("auth", "Core", 7.0), ("users", "Core", 6.0), ("billing", "Core", 5.0),
            ("orders", "Core", 6.0), ("search", "Data", 4.0), ("postgres", "Data", 8.0), ("redis", "Data", 5.0), ("queue", "Data", 4.0),
            ("mailer", "Workers", 2.0), ("reports", "Workers", 3.0), ("indexer", "Workers", 3.0),
        ],
        &[
            ("gateway", "auth", 3.0), ("gateway", "users", 2.0), ("gateway", "orders", 3.0), ("gateway", "search", 1.0), ("cdn", "gateway", 2.0),
            ("auth", "redis", 2.0), ("auth", "postgres", 1.0), ("users", "postgres", 3.0), ("billing", "postgres", 2.0), ("orders", "postgres", 3.0),
            ("orders", "billing", 2.0), ("orders", "queue", 2.0), ("queue", "mailer", 1.0), ("queue", "reports", 1.0), ("queue", "indexer", 1.0),
            ("indexer", "search", 2.0), ("reports", "postgres", 1.0), ("search", "redis", 1.0),
        ],
    );
    view! {
        <Card class="w-full max-w-2xl">
            <CardHeader>
                <CardTitle>"Network Chart"</CardTitle>
                <CardDescription>"Which service calls which"</CardDescription>
            </CardHeader>
            <CardContent>
                <NetworkChart data=data value_label="Load" aria_label="Service dependency graph">
                    <NetworkLabels min_radius=7.0 />
                    <ChartTooltip />
                </NetworkChart>
            </CardContent>
        </Card>
    }
}
// </network-default>

// <network-legend>
fn network_legend() -> impl IntoView {
    let data = NetworkData::new(
        &[
            ("gateway", "Edge", 9.0), ("cdn", "Edge", 4.0), ("auth", "Core", 7.0), ("users", "Core", 6.0), ("billing", "Core", 5.0),
            ("orders", "Core", 6.0), ("search", "Data", 4.0), ("postgres", "Data", 8.0), ("redis", "Data", 5.0), ("queue", "Data", 4.0),
            ("mailer", "Workers", 2.0), ("reports", "Workers", 3.0), ("indexer", "Workers", 3.0),
        ],
        &[
            ("gateway", "auth", 3.0), ("gateway", "users", 2.0), ("gateway", "orders", 3.0), ("gateway", "search", 1.0), ("cdn", "gateway", 2.0),
            ("auth", "redis", 2.0), ("auth", "postgres", 1.0), ("users", "postgres", 3.0), ("billing", "postgres", 2.0), ("orders", "postgres", 3.0),
            ("orders", "billing", 2.0), ("orders", "queue", 2.0), ("queue", "mailer", 1.0), ("queue", "reports", 1.0), ("queue", "indexer", 1.0),
            ("indexer", "search", 2.0), ("reports", "postgres", 1.0), ("search", "redis", 1.0),
        ],
    );
    view! {
        <ChartLegendHoverProvider>
            <div class="w-full max-w-2xl rounded-xl border border-border p-5">
                <NetworkChart data=data.clone() aria_label="Service dependency graph, by tier">
                    <ChartTooltip />
                </NetworkChart>
                <ChartLegend class="mt-2" items=data.groups().into_iter().enumerate().map(|(i, group)| (group.to_string(), palette(i))).collect() />
            </div>
        </ChartLegendHoverProvider>
    }
}
// </network-legend>

// <network-loading>
fn network_loading() -> impl IntoView {
    let status = RwSignal::new(Status::Loading);
    let data = NetworkData::new(
        &[
            ("gateway", "Edge", 9.0), ("cdn", "Edge", 4.0), ("auth", "Core", 7.0), ("users", "Core", 6.0), ("billing", "Core", 5.0),
            ("orders", "Core", 6.0), ("search", "Data", 4.0), ("postgres", "Data", 8.0), ("redis", "Data", 5.0), ("queue", "Data", 4.0),
            ("mailer", "Workers", 2.0), ("reports", "Workers", 3.0), ("indexer", "Workers", 3.0),
        ],
        &[
            ("gateway", "auth", 3.0), ("gateway", "users", 2.0), ("gateway", "orders", 3.0), ("gateway", "search", 1.0), ("cdn", "gateway", 2.0),
            ("auth", "redis", 2.0), ("auth", "postgres", 1.0), ("users", "postgres", 3.0), ("billing", "postgres", 2.0), ("orders", "postgres", 3.0),
            ("orders", "billing", 2.0), ("orders", "queue", 2.0), ("queue", "mailer", 1.0), ("queue", "reports", 1.0), ("queue", "indexer", 1.0),
            ("indexer", "search", 2.0), ("reports", "postgres", 1.0), ("search", "redis", 1.0),
        ],
    );
    view! {
        <Card class="w-full max-w-2xl">
            <CardHeader>
                <CardTitle>"Services"</CardTitle>
                <CardDescription>"Toggle the status"</CardDescription>
                <CardAction>
                    <Button variant=Variant::Outline size=Size::Sm on:click=move |_| status.update(|now| *now = if *now == Status::Loading { Status::Ready } else { Status::Loading })>
                        {move || if status.get() == Status::Loading { "Show data" } else { "Show loading" }}
                    </Button>
                </CardAction>
            </CardHeader>
            <CardContent>
                <NetworkChart data=data status=status loading_label="Loading" aria_label="Service dependency graph">
                    <NetworkLabels min_radius=7.0 />
                </NetworkChart>
            </CardContent>
        </Card>
    }
}
// </network-loading>
