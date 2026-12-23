//! Examples of Scatter Chart: one function each, between its markers.

use crate::site::Gallery;
use crate::ui::card::{Card, CardContent, CardDescription, CardHeader, CardTitle};
use crate::ui::charts::{ChartTooltip, DAY, Grid, Jitter, Row, XAxis, YAxis, date};
use crate::ui::scatter_chart::{InactiveMode, Scatter, ScatterChart};
use leptos::prelude::*;

pub const GALLERY: Gallery = Gallery {
    slug: "scatter-chart",
    title: "Scatter Chart",
    summary: "Scatter charts for individual readings over time: ringed, solid and outlined dots, jitter for dots that share a date, and thousands of dots at once.",
    examples: &[
        ("scatter-default", "Scatter Chart", "Scatter chart", "Two channels as ringed dots. Hovering a day blurs every other day."),
        ("scatter-rings", "Scatter Chart with Offset Rings", "Scatter chart", "Dots with a gap before their ring, and a second series with an outline instead."),
        ("scatter-solid", "Scatter Chart with Solid Dots", "Scatter chart", "Two months of small plain dots, dense enough to read as a cloud."),
        ("scatter-outline", "Scatter Chart with Outlines", "Scatter chart", "A thin muted outline around each dot, on an axis in percent."),
        ("scatter-jitter", "Scatter Chart with Jitter", "Scatter chart", "Thirty readings a day share a date; jitter spreads them sideways into a strip."),
        ("scatter-large-data", "Scatter Chart with Large Data", "Scatter chart", "4,000 dots over ten days, small and without hover effects so the chart stays quick."),
    ],
    source: include_str!("scatter_chart.rs"),
    render,
};

fn render(slug: &str) -> AnyView {
    match slug {
        "scatter-default" => scatter_default().into_any(),
        "scatter-rings" => scatter_rings().into_any(),
        "scatter-solid" => scatter_solid().into_any(),
        "scatter-outline" => scatter_outline().into_any(),
        "scatter-jitter" => scatter_jitter().into_any(),
        "scatter-large-data" => scatter_large_data().into_any(),
        _ => ().into_any(),
    }
}

// <scatter-default>
fn scatter_default() -> impl IntoView {
    let rows = Row::daily((2026, 10, 1), &[
        ("organic", &[447.0, 426.0, 445.0, 502.0, 491.0, 472.0, 372.0, 365.0, 397.0, 463.0, 481.0, 508.0, 540.0, 406.0, 488.0, 409.0, 388.0, 470.0, 518.0, 516.0, 532.0, 539.0, 536.0, 404.0, 477.0, 470.0, 382.0, 505.0, 575.0, 569.0]),
        ("referral", &[313.0, 327.0, 309.0, 278.0, 237.0, 195.0, 292.0, 308.0, 351.0, 301.0, 264.0, 220.0, 261.0, 302.0, 326.0, 233.0, 233.0, 252.0, 274.0, 259.0, 289.0, 242.0, 294.0, 297.0, 256.0, 347.0, 324.0, 302.0, 267.0, 210.0]),
    ]);
    view! {
        <Card class="w-full max-w-2xl">
            <CardHeader>
                <CardTitle>"Visits per day"</CardTitle>
                <CardDescription>"The other days blur while one is hovered"</CardDescription>
            </CardHeader>
            <CardContent>
                <ScatterChart data=rows aria_label="Organic and referral visits per day">
                    <Grid horizontal=true />
                    <Scatter data_key="organic" label="Organic" inactive_mode=InactiveMode::Blur inactive_opacity=0.25 />
                    <Scatter data_key="referral" label="Referral" fill="var(--chart-3)" inactive_mode=InactiveMode::Blur inactive_opacity=0.25 />
                    <XAxis />
                    <YAxis />
                    <ChartTooltip />
                </ScatterChart>
            </CardContent>
        </Card>
    }
}
// </scatter-default>

// <scatter-rings>
fn scatter_rings() -> impl IntoView {
    let rows = Row::daily((2026, 10, 1), &[
        ("organic", &[447.0, 426.0, 445.0, 502.0, 491.0, 472.0, 372.0, 365.0, 397.0, 463.0, 481.0, 508.0, 540.0, 406.0, 488.0, 409.0, 388.0, 470.0, 518.0, 516.0, 532.0, 539.0, 536.0, 404.0, 477.0, 470.0, 382.0, 505.0, 575.0, 569.0]),
        ("referral", &[313.0, 327.0, 309.0, 278.0, 237.0, 195.0, 292.0, 308.0, 351.0, 301.0, 264.0, 220.0, 261.0, 302.0, 326.0, 233.0, 233.0, 252.0, 274.0, 259.0, 289.0, 242.0, 294.0, 297.0, 256.0, 347.0, 324.0, 302.0, 267.0, 210.0]),
    ]);
    view! {
        <Card class="w-full max-w-2xl">
            <CardHeader>
                <CardTitle>"Visits per day"</CardTitle>
                <CardDescription>"A ring on one series, a ring and an outline on the other"</CardDescription>
            </CardHeader>
            <CardContent>
                <ScatterChart data=rows aria_label="Organic and referral visits per day">
                    <Grid horizontal=true />
                    <Scatter data_key="organic" label="Organic" radius=4.0 stroke_width=1.5 ring_gap=2.5 />
                    <Scatter data_key="referral" label="Referral" fill="var(--chart-4)" radius=3.5 stroke_width=1.5 outline_width=1.5 outline_color="var(--muted-foreground)" />
                    <XAxis />
                    <YAxis />
                    <ChartTooltip />
                </ScatterChart>
            </CardContent>
        </Card>
    }
}
// </scatter-rings>

// <scatter-solid>
fn scatter_solid() -> impl IntoView {
    let rows = Row::daily((2026, 9, 1), &[
        ("linux", &[290.0, 306.0, 381.0, 344.0, 314.0, 310.0, 264.0, 315.0, 281.0, 334.0, 256.0, 283.0, 373.0, 368.0, 326.0, 348.0, 312.0, 291.0, 347.0, 284.0, 340.0, 317.0, 365.0, 348.0, 345.0, 347.0, 378.0, 330.0, 297.0, 301.0, 252.0, 282.0, 265.0, 331.0, 366.0, 298.0, 388.0, 362.0, 364.0, 363.0, 286.0, 263.0, 328.0, 274.0, 358.0, 351.0, 374.0, 352.0, 341.0, 287.0, 347.0, 353.0, 304.0, 352.0, 295.0, 291.0, 368.0, 350.0, 388.0, 338.0]),
        ("macos", &[437.0, 495.0, 443.0, 456.0, 375.0, 423.0, 376.0, 446.0, 468.0, 384.0, 423.0, 509.0, 434.0, 366.0, 342.0, 364.0, 403.0, 510.0, 455.0, 477.0, 439.0, 347.0, 334.0, 392.0, 472.0, 429.0, 431.0, 437.0, 358.0, 445.0, 374.0, 463.0, 452.0, 384.0, 507.0, 433.0, 405.0, 411.0, 371.0, 342.0, 420.0, 491.0, 463.0, 464.0, 429.0, 428.0, 428.0, 460.0, 360.0, 433.0, 425.0, 451.0, 404.0, 396.0, 405.0, 357.0, 481.0, 455.0, 462.0, 459.0]),
    ]);
    view! {
        <Card class="w-full max-w-2xl">
            <CardHeader>
                <CardTitle>"Build times"</CardTitle>
                <CardDescription>"Two months of daily builds on two runners"</CardDescription>
            </CardHeader>
            <CardContent>
                <ScatterChart data=rows aria_label="Daily build times on two runners over two months">
                    <Grid horizontal=true />
                    <Scatter data_key="linux" label="Linux" radius=3.0 />
                    <Scatter data_key="macos" label="macOS" fill="var(--chart-4)" radius=3.0 />
                    <XAxis />
                    <YAxis />
                    <ChartTooltip />
                </ScatterChart>
            </CardContent>
        </Card>
    }
}
// </scatter-solid>

// <scatter-outline>
fn scatter_outline() -> impl IntoView {
    let rows = Row::daily((2026, 10, 1), &[
        ("rate", &[2.99, 3.44, 3.67, 3.2, 2.79, 2.87, 2.87, 3.51, 3.88, 3.93, 3.68, 3.02, 2.99, 2.79, 3.0, 3.58, 4.29, 3.76, 2.92, 2.78, 2.83, 3.7, 4.01, 4.08, 3.89, 3.14, 3.02, 2.67]),
    ]);
    view! {
        <Card class="w-full max-w-2xl">
            <CardHeader>
                <CardTitle>"Conversion rate"</CardTitle>
                <CardDescription>"Outlined dots, in percent"</CardDescription>
            </CardHeader>
            <CardContent>
                <ScatterChart data=rows aria_label="Daily conversion rate as outlined dots">
                    <Grid horizontal=true />
                    <Scatter data_key="rate" label="Conversion" radius=4.5 outline_width=1.5 outline_color="var(--muted-foreground)" />
                    <XAxis />
                    <YAxis format_value=|value| format!("{value:.1}%") />
                    <ChartTooltip format_value=|value| format!("{value:.2}%") />
                </ScatterChart>
            </CardContent>
        </Card>
    }
}
// </scatter-outline>

// <scatter-jitter>
fn scatter_jitter() -> impl IntoView {
    // Seven days, thirty rows on each: the rows of a day share its date.
    let rows: Vec<Row> = (0..210)
        .map(|i| {
            let (day, n) = ((i / 30) as f64, (i % 30) as f64);
            let slow = if i % 37 == 0 { 260.0 } else { 0.0 };
            Row::at(date(2026, 10, 5) + day * DAY, &[("ms", 180.0 + 14.0 * day + 60.0 * (n * 2.4 + day).sin().abs() + 25.0 * (n * 0.9).cos() + slow)])
        })
        .collect();
    view! {
        <Card class="w-full max-w-2xl">
            <CardHeader>
                <CardTitle>"Response times"</CardTitle>
                <CardDescription>"Thirty requests sampled each day"</CardDescription>
            </CardHeader>
            <CardContent>
                <ScatterChart data=rows jitter={Jitter { x: 0.6, ..Jitter::default() }} aria_label="Response times of thirty sampled requests a day">
                    <Grid horizontal=true />
                    <Scatter data_key="ms" label="Response (ms)" radius=3.0 fade_on_hover=false />
                    <XAxis num_ticks=7 />
                    <YAxis />
                </ScatterChart>
            </CardContent>
        </Card>
    }
}
// </scatter-jitter>

// <scatter-large-data>
fn scatter_large_data() -> impl IntoView {
    let rows: Vec<Row> = (0..4000)
        .map(|i| {
            let (day, n) = ((i / 400) as f64, i as f64);
            let tail = if i % 53 == 0 { 420.0 * (n * 0.37).sin().abs() } else { 0.0 };
            Row::at(date(2026, 10, 1) + day * DAY, &[("ms", 140.0 + 55.0 * (n * 12.9898).sin().abs() + 40.0 * (n * 78.233).cos().abs() + tail)])
        })
        .collect();
    view! {
        <Card class="w-full max-w-2xl">
            <CardHeader>
                <CardTitle>"Checkout latency"</CardTitle>
                <CardDescription>"4,000 requests over ten days"</CardDescription>
            </CardHeader>
            <CardContent>
                <ScatterChart data=rows jitter={Jitter { x: 1.0, ..Jitter::default() }} aria_label="Latency of 4,000 checkout requests over ten days">
                    <Grid horizontal=true />
                    <Scatter data_key="ms" label="Latency (ms)" radius=1.6 fade_on_hover=false animate=false />
                    <XAxis num_ticks=5 />
                    <YAxis />
                </ScatterChart>
            </CardContent>
        </Card>
    }
}
// </scatter-large-data>
