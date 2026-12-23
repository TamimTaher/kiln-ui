//! Examples of Histogram: one function each, between its markers.

use crate::site::Gallery;
use crate::ui::button::{Button, Size, Variant};
use crate::ui::card::{Card, CardAction, CardContent, CardDescription, CardHeader, CardTitle};
use crate::ui::chart_frame::{ChartLegend, ChartLegendHoverProvider};
use crate::ui::charts::{Grid, Row, Status};
use crate::ui::histogram_chart::{Histogram, HistogramChart, HistogramTooltip, HistogramXAxis, HistogramYAxis, Thresholds};
use leptos::prelude::*;

pub const GALLERY: Gallery = Gallery {
    slug: "histogram-chart",
    title: "Histogram",
    summary: "How one measure is spread: bins you choose, two series overlapping or stacked on shared bins, and a loading state.",
    examples: &[
        ("histogram-default", "Histogram", "Histogram", "Response times counted into bins, with a tail to the right."),
        ("histogram-overlay", "Overlapping Histograms", "Histogram", "Two series on the same bins, drawn over each other so the shift between them shows."),
        ("histogram-stacked", "Stacked Histogram", "Histogram", "Two series stacked in each bin, so the bar's height is their sum."),
        ("histogram-loading", "Histogram Loading State", "Histogram", "A button swaps a skeleton of bins for the real ones and back."),
    ],
    source: include_str!("histogram_chart.rs"),
    render,
};

fn render(slug: &str) -> AnyView {
    match slug {
        "histogram-default" => histogram_default().into_any(),
        "histogram-overlay" => histogram_overlay().into_any(),
        "histogram-stacked" => histogram_stacked().into_any(),
        "histogram-loading" => histogram_loading().into_any(),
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

// <histogram-default>
fn histogram_default() -> impl IntoView {
    // bell(seed, count, middle, spread) is this page's sample data: bell-shaped values, the same every time.
    let (before, after) = (bell(1, 400, 420.0, 90.0), bell(2, 400, 310.0, 60.0));
    let rows: Vec<Row> = before.iter().zip(&after).map(|(before, after)| Row::named("", &[("before", *before), ("after", *after)])).collect();
    view! {
        <Card class="w-full max-w-2xl">
            <CardHeader>
                <CardTitle>"Histogram"</CardTitle>
                <CardDescription>"Response times of 400 requests, in ms"</CardDescription>
            </CardHeader>
            <CardContent>
                <HistogramChart data=rows thresholds=Thresholds::Count(24) aria_label="Response times of 400 requests">
                    <Grid horizontal=true />
                    <Histogram data_key="before" label="Requests" />
                    <HistogramXAxis />
                    <HistogramYAxis />
                    <HistogramTooltip />
                </HistogramChart>
            </CardContent>
        </Card>
    }
}
// </histogram-default>

// <histogram-overlay>
fn histogram_overlay() -> impl IntoView {
    // bell(seed, count, middle, spread) is this page's sample data: bell-shaped values, the same every time.
    let (before, after) = (bell(1, 400, 420.0, 90.0), bell(2, 400, 310.0, 60.0));
    let rows: Vec<Row> = before.iter().zip(&after).map(|(before, after)| Row::named("", &[("before", *before), ("after", *after)])).collect();
    view! {
        <ChartLegendHoverProvider>
            <div class="w-full max-w-2xl rounded-xl border border-border p-5">
                <HistogramChart data=rows thresholds=Thresholds::Count(24) aria_label="Response times before and after the release">
                    <Grid horizontal=true />
                    <Histogram data_key="before" label="Before" fill="var(--chart-3)" />
                    <Histogram data_key="after" label="After" fill="var(--chart-1)" />
                    <HistogramXAxis />
                    <HistogramYAxis />
                    <HistogramTooltip />
                </HistogramChart>
                <ChartLegend class="mt-3" items=vec![("Before".to_string(), "var(--chart-3)".to_string()), ("After".to_string(), "var(--chart-1)".to_string())] />
            </div>
        </ChartLegendHoverProvider>
    }
}
// </histogram-overlay>

// <histogram-stacked>
fn histogram_stacked() -> impl IntoView {
    // bell(seed, count, middle, spread) is this page's sample data: bell-shaped values, the same every time.
    let (before, after) = (bell(1, 400, 420.0, 90.0), bell(2, 400, 310.0, 60.0));
    let rows: Vec<Row> = before.iter().zip(&after).map(|(before, after)| Row::named("", &[("before", *before), ("after", *after)])).collect();
    view! {
        <Card class="w-full max-w-2xl">
            <CardHeader>
                <CardTitle>"Both releases"</CardTitle>
                <CardDescription>"Stacked bin for bin"</CardDescription>
            </CardHeader>
            <CardContent>
                <HistogramChart data=rows thresholds=Thresholds::Count(20) stacked=true aria_label="Response times of both releases, stacked">
                    <Grid horizontal=true />
                    <Histogram data_key="before" label="Before" fill="var(--chart-3)" />
                    <Histogram data_key="after" label="After" fill="var(--chart-1)" />
                    <HistogramXAxis />
                    <HistogramYAxis />
                    <HistogramTooltip />
                </HistogramChart>
            </CardContent>
        </Card>
    }
}
// </histogram-stacked>

// <histogram-loading>
fn histogram_loading() -> impl IntoView {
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
                <HistogramChart data=rows status=status loading_label="Loading" aria_label="Response times">
                    <Grid horizontal=true />
                    <Histogram data_key="before" label="Requests" />
                    <HistogramXAxis />
                    <HistogramYAxis />
                </HistogramChart>
            </CardContent>
        </Card>
    }
}
// </histogram-loading>
