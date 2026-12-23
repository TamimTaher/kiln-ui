//! Examples of Marimekko Chart: one function each, between its markers.

use crate::site::Gallery;
use crate::ui::button::{Button, Size, Variant};
use crate::ui::card::{Card, CardAction, CardContent, CardDescription, CardHeader, CardTitle};
use crate::ui::chart_frame::{ChartLegend, ChartLegendHoverProvider, palette};
use crate::ui::charts::{ChartTooltip, Grid, Row, Status, XAxis, YAxis};
use crate::ui::marimekko_chart::{MarimekkoChart, MarimekkoLabels, MarimekkoSegment};
use leptos::prelude::*;

pub const GALLERY: Gallery = Gallery {
    slug: "marimekko-chart",
    title: "Marimekko Chart",
    summary: "Market size and mix in one chart: columns as wide as their totals, split into shares, with a legend and a loading state.",
    examples: &[
        ("marimekko-default", "Revenue Marimekko", "Marimekko chart", "Regions as columns sized by revenue, each split into its channels."),
        ("marimekko-legend", "Marimekko with a Legend", "Marimekko chart", "A legend naming the segments under the chart."),
        ("marimekko-loading", "Marimekko Loading State", "Marimekko chart", "Muted columns while loading, then the segments."),
    ],
    source: include_str!("marimekko_chart.rs"),
    render,
};

fn render(slug: &str) -> AnyView {
    match slug {
        "marimekko-default" => marimekko_default().into_any(),
        "marimekko-legend" => marimekko_legend().into_any(),
        "marimekko-loading" => marimekko_loading().into_any(),
        _ => ().into_any(),
    }
}

// <marimekko-default>
fn marimekko_default() -> impl IntoView {
    let rows = Row::categories(&["North America", "Europe", "Asia Pacific", "Latin America"], &[
        ("self_serve", &[420.0, 310.0, 180.0, 60.0]),
        ("sales_led", &[380.0, 190.0, 240.0, 40.0]),
        ("partners", &[90.0, 120.0, 160.0, 30.0]),
    ]);
    view! {
        <Card class="w-full max-w-2xl">
            <CardHeader>
                <CardTitle>"Marimekko Chart"</CardTitle>
                <CardDescription>"Revenue by region and channel, in $k"</CardDescription>
            </CardHeader>
            <CardContent>
                <MarimekkoChart data=rows format_value=|value| format!("${value:.0}k") aria_label="Revenue by region, split by sales channel">
                    <Grid horizontal=true />
                    <MarimekkoSegment data_key="self_serve" label="Self-serve" />
                    <MarimekkoSegment data_key="sales_led" label="Sales-led" />
                    <MarimekkoSegment data_key="partners" label="Partners" />
                    <MarimekkoLabels />
                    <XAxis />
                    <YAxis format_value=|value| format!("{value:.0}%") />
                    <ChartTooltip />
                </MarimekkoChart>
            </CardContent>
        </Card>
    }
}
// </marimekko-default>

// <marimekko-legend>
fn marimekko_legend() -> impl IntoView {
    let rows = Row::categories(&["North America", "Europe", "Asia Pacific", "Latin America"], &[
        ("self_serve", &[420.0, 310.0, 180.0, 60.0]),
        ("sales_led", &[380.0, 190.0, 240.0, 40.0]),
        ("partners", &[90.0, 120.0, 160.0, 30.0]),
    ]);
    view! {
        <ChartLegendHoverProvider>
            <div class="w-full max-w-2xl rounded-xl border border-border p-5">
                <MarimekkoChart data=rows aria_label="Revenue by region and channel">
                    <Grid horizontal=true />
                    <MarimekkoSegment data_key="self_serve" label="Self-serve" />
                    <MarimekkoSegment data_key="sales_led" label="Sales-led" />
                    <MarimekkoSegment data_key="partners" label="Partners" />
                    <XAxis />
                    <YAxis format_value=|value| format!("{value:.0}%") />
                    <ChartTooltip />
                </MarimekkoChart>
                <ChartLegend class="mt-3" items=["Self-serve", "Sales-led", "Partners"].into_iter().enumerate().map(|(i, name)| (name.to_string(), palette(i))).collect() />
            </div>
        </ChartLegendHoverProvider>
    }
}
// </marimekko-legend>

// <marimekko-loading>
fn marimekko_loading() -> impl IntoView {
    let status = RwSignal::new(Status::Loading);
    let rows = Row::categories(&["North America", "Europe", "Asia Pacific", "Latin America"], &[
        ("self_serve", &[420.0, 310.0, 180.0, 60.0]),
        ("sales_led", &[380.0, 190.0, 240.0, 40.0]),
        ("partners", &[90.0, 120.0, 160.0, 30.0]),
    ]);
    view! {
        <Card class="w-full max-w-2xl">
            <CardHeader>
                <CardTitle>"Revenue"</CardTitle>
                <CardDescription>"Toggle the status"</CardDescription>
                <CardAction>
                    <Button variant=Variant::Outline size=Size::Sm on:click=move |_| status.update(|now| *now = if *now == Status::Loading { Status::Ready } else { Status::Loading })>
                        {move || if status.get() == Status::Loading { "Show data" } else { "Show loading" }}
                    </Button>
                </CardAction>
            </CardHeader>
            <CardContent>
                <MarimekkoChart data=rows status=status loading_label="Loading" aria_label="Revenue by region and channel">
                    <MarimekkoSegment data_key="self_serve" label="Self-serve" />
                    <MarimekkoSegment data_key="sales_led" label="Sales-led" />
                    <MarimekkoSegment data_key="partners" label="Partners" />
                    <XAxis />
                </MarimekkoChart>
            </CardContent>
        </Card>
    }
}
// </marimekko-loading>
