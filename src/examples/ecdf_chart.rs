//! Examples of ECDF Chart: one function each, between its markers.

use crate::site::Gallery;
use crate::ui::button::{Button, Size, Variant};
use crate::ui::card::{Card, CardAction, CardContent, CardDescription, CardHeader, CardTitle};
use crate::ui::charts::{Grid, Row, Status};
use crate::ui::ecdf_chart::{Ecdf, EcdfChart, EcdfTooltip, EcdfXAxis, EcdfYAxis};
use leptos::prelude::*;

pub const GALLERY: Gallery = Gallery {
    slug: "ecdf-chart",
    title: "ECDF Chart",
    summary: "The share of values at or below any point: percentile guides, two samples on one chart, and a loading state.",
    examples: &[
        ("ecdf-default", "ECDF Chart", "ECDF chart", "One series with dashed guides at the median and a high percentile."),
        ("ecdf-compare", "ECDF Comparing Two Releases", "ECDF chart", "Before and after on one chart: the gap between the lines is the speed-up."),
        ("ecdf-loading", "ECDF Loading State", "ECDF chart", "A skeleton until the toggle flips the status."),
    ],
    source: include_str!("ecdf_chart.rs"),
    render,
};

fn render(slug: &str) -> AnyView {
    match slug {
        "ecdf-default" => ecdf_default().into_any(),
        "ecdf-compare" => ecdf_compare().into_any(),
        "ecdf-loading" => ecdf_loading().into_any(),
        _ => ().into_any(),
    }
}

/// The page's sample data: `count` bell-shaped values around `middle`, the same every time for one seed.
#[allow(dead_code)]
fn bell(seed: u32, count: usize, middle: f64, spread: f64) -> Vec<f64> {
    let mut state = seed.wrapping_mul(2_654_435_761).wrapping_add(1);
    (0..count)
        .map(|_| {
            let mut sum = 0.0;
            for _ in 0..4 {
                state = state.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
                sum += f64::from(state >> 8) / 16_777_216.0;
            }
            middle + spread * (sum - 2.0) * 1.7
        })
        .collect()
}

// <ecdf-default>
fn ecdf_default() -> impl IntoView {
    // bell(seed, count, middle, spread) is this page's sample data: bell-shaped values, the same every time.
    let (before, after) = (bell(1, 400, 420.0, 90.0), bell(2, 400, 310.0, 60.0));
    let rows: Vec<Row> = before.iter().zip(&after).map(|(before, after)| Row::named("", &[("before", *before), ("after", *after)])).collect();
    view! {
        <Card class="w-full max-w-2xl">
            <CardHeader>
                <CardTitle>"Response times"</CardTitle>
                <CardDescription>"p50, p90 and p99"</CardDescription>
            </CardHeader>
            <CardContent>
                <EcdfChart data=rows percentiles=vec![0.5, 0.9, 0.99] aria_label="Response times with guides at the median, the 90th and the 99th percentile">
                    <Ecdf data_key="before" label="Requests" />
                    <EcdfXAxis label="Response time (ms)" />
                    <EcdfYAxis />
                    <EcdfTooltip />
                </EcdfChart>
            </CardContent>
        </Card>
    }
}
// </ecdf-default>

// <ecdf-compare>
fn ecdf_compare() -> impl IntoView {
    // bell(seed, count, middle, spread) is this page's sample data: bell-shaped values, the same every time.
    let (before, after) = (bell(1, 400, 420.0, 90.0), bell(2, 400, 310.0, 60.0));
    let rows: Vec<Row> = before.iter().zip(&after).map(|(before, after)| Row::named("", &[("before", *before), ("after", *after)])).collect();
    view! {
        <Card class="w-full max-w-2xl">
            <CardHeader>
                <CardTitle>"Before and after"</CardTitle>
                <CardDescription>"The release moved the whole curve left"</CardDescription>
            </CardHeader>
            <CardContent>
                <EcdfChart data=rows percentiles=vec![0.5] aria_label="Response times before and after the release, as cumulative shares">
                    <Grid horizontal=true />
                    <Ecdf data_key="before" label="Before" stroke="var(--chart-3)" />
                    <Ecdf data_key="after" label="After" stroke="var(--chart-1)" />
                    <EcdfXAxis />
                    <EcdfYAxis />
                    <EcdfTooltip />
                </EcdfChart>
            </CardContent>
        </Card>
    }
}
// </ecdf-compare>

// <ecdf-loading>
fn ecdf_loading() -> impl IntoView {
    let status = RwSignal::new(Status::Loading);
    // bell(seed, count, middle, spread) is this page's sample data: bell-shaped values, the same every time.
    let (before, after) = (bell(1, 400, 420.0, 90.0), bell(2, 400, 310.0, 60.0));
    let rows: Vec<Row> = before.iter().zip(&after).map(|(before, after)| Row::named("", &[("before", *before), ("after", *after)])).collect();
    view! {
        <Card class="w-full max-w-2xl">
            <CardHeader>
                <CardTitle>"Response times"</CardTitle>
                <CardDescription>"Toggle the status"</CardDescription>
                <CardAction>
                    <Button variant=Variant::Outline size=Size::Sm on:click=move |_| status.update(|now| *now = if *now == Status::Loading { Status::Ready } else { Status::Loading })>
                        {move || if status.get() == Status::Loading { "Show data" } else { "Show loading" }}
                    </Button>
                </CardAction>
            </CardHeader>
            <CardContent>
                <EcdfChart data=rows status=status loading_label="Loading" aria_label="Response times, as a cumulative share">
                    <Grid horizontal=true />
                    <Ecdf data_key="before" label="Requests" />
                    <EcdfXAxis />
                    <EcdfYAxis />
                </EcdfChart>
            </CardContent>
        </Card>
    }
}
// </ecdf-loading>
