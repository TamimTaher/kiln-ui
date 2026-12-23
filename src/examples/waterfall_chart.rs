//! Examples of Waterfall Chart: one function each, between its markers.

use crate::site::Gallery;
use crate::ui::bar_chart::{BarXAxis, BarYAxis};
use crate::ui::button::{Button, Size, Variant};
use crate::ui::card::{Card, CardAction, CardContent, CardDescription, CardHeader, CardTitle};
use crate::ui::charts::{ChartTooltip, Grid, Row, Status};
use crate::ui::waterfall_chart::{Waterfall, WaterfallChart, with_closing_total};
use leptos::prelude::*;

pub const GALLERY: Gallery = Gallery {
    slug: "waterfall-chart",
    title: "Waterfall Chart",
    summary: "Bridges from one total to the next: gains and losses, subtotals drawn from zero, a closing total and a loading state.",
    examples: &[
        ("waterfall-default", "Waterfall Chart", "Waterfall chart", "Recurring revenue from one year to the next, gains in one color and losses in another."),
        ("waterfall-subtotals", "Waterfall Chart with Subtotals", "Waterfall chart", "An income statement with its subtotals drawn from zero."),
        ("waterfall-cash-flow", "Cash Flow Waterfall Chart", "Waterfall chart", "Monthly net cash flow with a closing total appended to the data."),
        ("waterfall-loading", "Waterfall Chart Loading State", "Waterfall chart", "A skeleton bridge while the numbers load, then the steps."),
    ],
    source: include_str!("waterfall_chart.rs"),
    render,
};

fn render(slug: &str) -> AnyView {
    match slug {
        "waterfall-default" => waterfall_default().into_any(),
        "waterfall-subtotals" => waterfall_subtotals().into_any(),
        "waterfall-cash-flow" => waterfall_cash_flow().into_any(),
        "waterfall-loading" => waterfall_loading().into_any(),
        _ => ().into_any(),
    }
}

// <waterfall-default>
fn waterfall_default() -> impl IntoView {
    let rows = vec![
        Row::named("Opening", &[("value", 420.0), ("total", 1.0)]),
        Row::named("New", &[("value", 96.0)]),
        Row::named("Expansion", &[("value", 58.0)]),
        Row::named("Contraction", &[("value", -24.0)]),
        Row::named("Churn", &[("value", -61.0)]),
        Row::named("Closing", &[("total", 1.0)]),
    ];
    view! {
        <Card class="w-full max-w-2xl">
            <CardHeader>
                <CardTitle>"Waterfall Chart"</CardTitle>
                <CardDescription>"Recurring revenue, quarter over quarter, in $k"</CardDescription>
            </CardHeader>
            <CardContent>
                <WaterfallChart data=rows aria_label="Recurring revenue bridge for the quarter">
                    <Grid horizontal=true />
                    <Waterfall data_key="value" format_value=|value| format!("${value:.0}k") />
                    <BarXAxis />
                    <BarYAxis />
                    <ChartTooltip />
                </WaterfallChart>
            </CardContent>
        </Card>
    }
}
// </waterfall-default>

// <waterfall-subtotals>
fn waterfall_subtotals() -> impl IntoView {
    let rows = vec![
        Row::named("Revenue", &[("value", 1280.0), ("sum", 1.0)]),
        Row::named("COGS", &[("value", -410.0)]),
        Row::named("Gross", &[("sum", 1.0)]),
        Row::named("R&D", &[("value", -260.0)]),
        Row::named("Sales", &[("value", -310.0)]),
        Row::named("Operating", &[("sum", 1.0)]),
        Row::named("Tax", &[("value", -72.0)]),
        Row::named("Net", &[("sum", 1.0)]),
    ];
    view! {
        <Card class="w-full max-w-2xl">
            <CardHeader>
                <CardTitle>"Income statement"</CardTitle>
                <CardDescription>"Subtotals at gross profit and operating income, in $k"</CardDescription>
            </CardHeader>
            <CardContent>
                <WaterfallChart data=rows aria_label="Income statement from revenue to net income">
                    <Grid horizontal=true />
                    <Waterfall data_key="value" total_key="sum" />
                    <BarXAxis show_all_labels=true />
                    <BarYAxis />
                    <ChartTooltip />
                </WaterfallChart>
            </CardContent>
        </Card>
    }
}
// </waterfall-subtotals>

// <waterfall-cash-flow>
fn waterfall_cash_flow() -> impl IntoView {
    let rows = with_closing_total(
        vec![
            Row::named("Start", &[("value", 86.0), ("total", 1.0)]),
            Row::named("Sales", &[("value", 64.0)]),
            Row::named("Payroll", &[("value", -38.0)]),
            Row::named("Rent", &[("value", -12.0)]),
            Row::named("Tools", &[("value", -7.0)]),
            Row::named("Refunds", &[("value", -4.0)]),
            Row::named("Interest", &[("value", 2.0)]),
        ],
        "End",
        "total",
    );
    view! {
        <Card class="w-full max-w-2xl">
            <CardHeader>
                <CardTitle>"Cash this month"</CardTitle>
                <CardDescription>"No labels or connectors, and a total added at the end"</CardDescription>
            </CardHeader>
            <CardContent>
                <WaterfallChart data=rows aria_label="Cash movements this month, ending in the closing balance">
                    <Grid horizontal=true />
                    <Waterfall data_key="value" show_values=false show_connectors=false />
                    <BarXAxis />
                    <BarYAxis />
                    <ChartTooltip />
                </WaterfallChart>
            </CardContent>
        </Card>
    }
}
// </waterfall-cash-flow>

// <waterfall-loading>
fn waterfall_loading() -> impl IntoView {
    let status = RwSignal::new(Status::Loading);
    let rows = vec![
        Row::named("Opening", &[("value", 420.0), ("total", 1.0)]),
        Row::named("New", &[("value", 96.0)]),
        Row::named("Expansion", &[("value", 58.0)]),
        Row::named("Contraction", &[("value", -24.0)]),
        Row::named("Churn", &[("value", -61.0)]),
        Row::named("Closing", &[("total", 1.0)]),
    ];
    view! {
        <Card class="w-full max-w-2xl">
            <CardHeader>
                <CardTitle>"Recurring revenue"</CardTitle>
                <CardDescription>"Toggle the status"</CardDescription>
                <CardAction>
                    <Button variant=Variant::Outline size=Size::Sm on:click=move |_| status.update(|now| *now = if *now == Status::Loading { Status::Ready } else { Status::Loading })>
                        {move || if status.get() == Status::Loading { "Show data" } else { "Show loading" }}
                    </Button>
                </CardAction>
            </CardHeader>
            <CardContent>
                <WaterfallChart data=rows status=status loading_label="Loading" aria_label="Recurring revenue bridge">
                    <Grid horizontal=true />
                    <Waterfall data_key="value" />
                    <BarXAxis />
                    <BarYAxis />
                    <ChartTooltip />
                </WaterfallChart>
            </CardContent>
        </Card>
    }
}
// </waterfall-loading>
