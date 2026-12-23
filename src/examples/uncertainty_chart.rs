//! Examples of Uncertainty Chart: one function each, between its markers.

use crate::site::Gallery;
use crate::ui::bar_chart::{BarXAxis, BarYAxis};
use crate::ui::button::{Button, Size, Variant};
use crate::ui::card::{Card, CardAction, CardContent, CardDescription, CardHeader, CardTitle};
use crate::ui::charts::{ChartTooltip, DAY, Grid, Orientation, Row, Status, XAxis, YAxis, date};
use crate::ui::uncertainty_chart::{ErrorBar, ErrorBarChart, Ribbon, RibbonChart, RibbonLine};
use leptos::prelude::*;

pub const GALLERY: Gallery = Gallery {
    slug: "uncertainty-chart",
    title: "Uncertainty Chart",
    summary: "Estimates with their intervals: error bars, a forest plot, percentile ribbons, a forecast fan and a loading state.",
    examples: &[
        ("uncertainty-default", "Error Bar Chart", "Uncertainty chart", "A rate per A/B variant with its confidence interval, and the control's rate as a dashed line."),
        ("uncertainty-forest", "Forest Plot", "Uncertainty chart", "Experiments listed down the side, each effect and interval read against a line at zero."),
        ("uncertainty-ribbon", "Ribbon Chart with Percentile Bands", "Uncertainty chart", "A median inside two nested percentile bands."),
        ("uncertainty-forecast", "Forecast Fan Chart", "Uncertainty chart", "Actual values, then a dashed forecast inside intervals that widen with time."),
        ("uncertainty-loading", "Error Bar Chart Loading State", "Uncertainty chart", "Placeholders hold the plot until the estimates load."),
    ],
    source: include_str!("uncertainty_chart.rs"),
    render,
};

fn render(slug: &str) -> AnyView {
    match slug {
        "uncertainty-default" => uncertainty_default().into_any(),
        "uncertainty-forest" => uncertainty_forest().into_any(),
        "uncertainty-ribbon" => uncertainty_ribbon().into_any(),
        "uncertainty-forecast" => uncertainty_forecast().into_any(),
        "uncertainty-loading" => uncertainty_loading().into_any(),
        _ => ().into_any(),
    }
}

// <uncertainty-default>
fn uncertainty_default() -> impl IntoView {
    let rows = vec![
        Row::named("Control", &[("rate", 4.1), ("low", 3.6), ("high", 4.6)]),
        Row::named("Short form", &[("rate", 4.9), ("low", 4.3), ("high", 5.5)]),
        Row::named("One page", &[("rate", 5.6), ("low", 4.8), ("high", 6.4)]),
        Row::named("Social proof", &[("rate", 4.4), ("low", 3.7), ("high", 5.1)]),
    ];
    view! {
        <Card class="w-full max-w-2xl">
            <CardHeader>
                <CardTitle>"Uncertainty Chart"</CardTitle>
                <CardDescription>"Conversion rate by variant, with 95% intervals"</CardDescription>
            </CardHeader>
            <CardContent>
                <ErrorBarChart data=rows reference=4.1 aria_label="Conversion rate by variant with 95% intervals, against the control">
                    <Grid horizontal=true />
                    <ErrorBar data_key="rate" low_key="low" high_key="high" label="Conversion" />
                    <BarXAxis />
                    <BarYAxis format_value=|value| format!("{value:.1}%") />
                    <ChartTooltip format_value=|value| format!("{value:.1}%") />
                </ErrorBarChart>
            </CardContent>
        </Card>
    }
}
// </uncertainty-default>

// <uncertainty-forest>
fn uncertainty_forest() -> impl IntoView {
    let rows = vec![
        Row::named("Onboarding tour", &[("effect", 2.4), ("low", 0.9), ("high", 3.9)]),
        Row::named("Weekly digest", &[("effect", 1.1), ("low", -0.4), ("high", 2.6)]),
        Row::named("Dark mode", &[("effect", 0.2), ("low", -1.2), ("high", 1.6)]),
        Row::named("Annual discount", &[("effect", 3.3), ("low", 1.6), ("high", 5.0)]),
        Row::named("Shorter trial", &[("effect", -1.8), ("low", -3.4), ("high", -0.2)]),
    ];
    view! {
        <Card class="w-full max-w-2xl">
            <CardHeader>
                <CardTitle>"Effect on retention"</CardTitle>
                <CardDescription>"Difference from control, in points"</CardDescription>
            </CardHeader>
            <CardContent>
                <ErrorBarChart data=rows orientation=Orientation::Horizontal reference=0.0 aspect_ratio="16 / 9" aria_label="Effect of each change on retention, with intervals around zero">
                    <Grid vertical=true />
                    <ErrorBar data_key="effect" low_key="low" high_key="high" label="Effect" />
                    <BarXAxis />
                    <BarYAxis width=124.0 />
                    <ChartTooltip />
                </ErrorBarChart>
            </CardContent>
        </Card>
    }
}
// </uncertainty-forest>

// <uncertainty-ribbon>
fn uncertainty_ribbon() -> impl IntoView {
    let rows: Vec<Row> = (0..30)
        .map(|i| {
            let t = i as f64;
            let median = 210.0 + 28.0 * (t / 4.5).sin() + 1.5 * t;
            let wide = 70.0 + 22.0 * (t / 3.0).cos().abs();
            Row::at(date(2026, 10, 1) + t * DAY, &[("p50", median), ("p25", median - wide * 0.4), ("p75", median + wide * 0.45), ("p5", median - wide), ("p95", median + wide * 1.3)])
        })
        .collect();
    view! {
        <Card class="w-full max-w-2xl">
            <CardHeader>
                <CardTitle>"Response time"</CardTitle>
                <CardDescription>"The median inside its 50% and 90% bands"</CardDescription>
            </CardHeader>
            <CardContent>
                <RibbonChart data=rows aria_label="Median response time inside its 50 and 90 percent bands">
                    <Grid horizontal=true />
                    <Ribbon low_key="p5" high_key="p95" fill_opacity=0.12 />
                    <Ribbon low_key="p25" high_key="p75" fill_opacity=0.24 />
                    <RibbonLine data_key="p50" label="Median" />
                    <XAxis />
                    <YAxis />
                    <ChartTooltip format_value=|value| format!("{value:.0} ms") />
                </RibbonChart>
            </CardContent>
        </Card>
    }
}
// </uncertainty-ribbon>

// <uncertainty-forecast>
fn uncertainty_forecast() -> impl IntoView {
    let rows: Vec<Row> = (0..31)
        .map(|i| {
            let (day, t) = (date(2026, 10, 1) + i as f64 * DAY, i as f64);
            let trend = 640.0 + 9.0 * t;
            let orders = trend + 70.0 * (t / 2.6).sin();
            match i {
                0..=19 => Row::at(day, &[("orders", orders)]),
                20 => Row::at(day, &[("orders", orders), ("forecast", orders), ("low", orders), ("high", orders)]),
                _ => Row::at(day, &[("forecast", trend), ("low", trend - 22.0 * (t - 20.0)), ("high", trend + 22.0 * (t - 20.0))]),
            }
        })
        .collect();
    view! {
        <Card class="w-full max-w-2xl">
            <CardHeader>
                <CardTitle>"Demand"</CardTitle>
                <CardDescription>"Three weeks of orders and ten days ahead"</CardDescription>
            </CardHeader>
            <CardContent>
                <RibbonChart data=rows aria_label="Orders so far and a ten day forecast with its interval">
                    <Grid horizontal=true />
                    <Ribbon low_key="low" high_key="high" />
                    <RibbonLine data_key="orders" label="Orders" />
                    <RibbonLine data_key="forecast" label="Forecast" stroke_dasharray="5 5" />
                    <XAxis />
                    <YAxis />
                    <ChartTooltip />
                </RibbonChart>
            </CardContent>
        </Card>
    }
}
// </uncertainty-forecast>

// <uncertainty-loading>
fn uncertainty_loading() -> impl IntoView {
    let status = RwSignal::new(Status::Loading);
    let rows = vec![
        Row::named("Control", &[("rate", 4.1), ("low", 3.6), ("high", 4.6)]),
        Row::named("Short form", &[("rate", 4.9), ("low", 4.3), ("high", 5.5)]),
        Row::named("One page", &[("rate", 5.6), ("low", 4.8), ("high", 6.4)]),
        Row::named("Social proof", &[("rate", 4.4), ("low", 3.7), ("high", 5.1)]),
    ];
    view! {
        <Card class="w-full max-w-2xl">
            <CardHeader>
                <CardTitle>"Conversion rate"</CardTitle>
                <CardDescription>"Toggle the status"</CardDescription>
                <CardAction>
                    <Button variant=Variant::Outline size=Size::Sm on:click=move |_| status.update(|now| *now = if *now == Status::Loading { Status::Ready } else { Status::Loading })>
                        {move || if status.get() == Status::Loading { "Show data" } else { "Show loading" }}
                    </Button>
                </CardAction>
            </CardHeader>
            <CardContent>
                <ErrorBarChart data=rows status=status loading_label="Loading" aria_label="Conversion rate by variant">
                    <Grid horizontal=true />
                    <ErrorBar data_key="rate" low_key="low" high_key="high" />
                    <BarXAxis />
                    <BarYAxis />
                    <ChartTooltip />
                </ErrorBarChart>
            </CardContent>
        </Card>
    }
}
// </uncertainty-loading>
