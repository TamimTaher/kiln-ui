//! Examples of Ridgeline Plot: one function each, between its markers.

use crate::site::Gallery;
use crate::ui::button::{Button, Size, Variant};
use crate::ui::card::{Card, CardAction, CardContent, CardDescription, CardHeader, CardTitle};
use crate::ui::charts::{Grid, Row, Status};
use crate::ui::ridgeline_chart::{Ridgeline, RidgelineChart, RidgelineTooltip, RidgelineXAxis, RidgelineYAxis};
use leptos::prelude::*;

pub const GALLERY: Gallery = Gallery {
    slug: "ridgeline-chart",
    title: "Ridgeline Plot",
    summary: "Many distributions in little height, one ridge per category: one color or one per row, and a loading state.",
    examples: &[
        ("ridgeline-default", "Ridgeline Plot", "Ridgeline plot", "A ridge per month in one color, the hump drifting month by month."),
        ("ridgeline-colors", "Ridgeline with a Color per Row", "Ridgeline plot", "Each row takes the next theme color, with less overlap between rows."),
        ("ridgeline-loading", "Ridgeline Loading State", "Ridgeline plot", "Skeleton ridges fill the rows while loading."),
    ],
    source: include_str!("ridgeline_chart.rs"),
    render,
};

fn render(slug: &str) -> AnyView {
    match slug {
        "ridgeline-default" => ridgeline_default().into_any(),
        "ridgeline-colors" => ridgeline_colors().into_any(),
        "ridgeline-loading" => ridgeline_loading().into_any(),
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

// <ridgeline-default>
fn ridgeline_default() -> impl IntoView {
    // bell(seed, count, middle, spread) is this page's sample data: bell-shaped values, the same every time.
    let rows: Vec<Row> = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug"]
        .into_iter()
        .enumerate()
        .flat_map(|(i, month)| bell(50 + i as u32, 120, 14.0 + 2.2 * i as f64 + 5.0 * (i as f64 * 1.3).sin(), 4.0 + 0.4 * i as f64).into_iter().map(move |minutes| Row::named(month, &[("minutes", minutes.max(0.5))])))
        .collect();
    view! {
        <Card class="w-full max-w-2xl">
            <CardHeader>
                <CardTitle>"Ridgeline Plot"</CardTitle>
                <CardDescription>"Session length by month, in minutes"</CardDescription>
            </CardHeader>
            <CardContent>
                <RidgelineChart data=rows aspect_ratio="16 / 10" aria_label="Session length by month, January to August">
                    <Grid vertical=true />
                    <Ridgeline data_key="minutes" label="Sessions" fill="var(--chart-1)" />
                    <RidgelineXAxis />
                    <RidgelineYAxis />
                    <RidgelineTooltip />
                </RidgelineChart>
            </CardContent>
        </Card>
    }
}
// </ridgeline-default>

// <ridgeline-colors>
fn ridgeline_colors() -> impl IntoView {
    // bell(seed, count, middle, spread) is this page's sample data: bell-shaped values, the same every time.
    let rows: Vec<Row> = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug"]
        .into_iter()
        .enumerate()
        .flat_map(|(i, month)| bell(50 + i as u32, 120, 14.0 + 2.2 * i as f64 + 5.0 * (i as f64 * 1.3).sin(), 4.0 + 0.4 * i as f64).into_iter().map(move |minutes| Row::named(month, &[("minutes", minutes.max(0.5))])))
        .collect();
    view! {
        <Card class="w-full max-w-2xl">
            <CardHeader>
                <CardTitle>"Session length"</CardTitle>
                <CardDescription>"A color per month"</CardDescription>
            </CardHeader>
            <CardContent>
                <RidgelineChart data=rows aspect_ratio="16 / 10" aria_label="Session length by month, a color per month">
                    <Ridgeline data_key="minutes" label="Sessions" />
                    <RidgelineXAxis label="Minutes" />
                    <RidgelineYAxis />
                    <RidgelineTooltip />
                </RidgelineChart>
            </CardContent>
        </Card>
    }
}
// </ridgeline-colors>

// <ridgeline-loading>
fn ridgeline_loading() -> impl IntoView {
    let status = RwSignal::new(Status::Loading);
    // bell(seed, count, middle, spread) is this page's sample data: bell-shaped values, the same every time.
    let rows: Vec<Row> = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug"]
        .into_iter()
        .enumerate()
        .flat_map(|(i, month)| bell(50 + i as u32, 120, 14.0 + 2.2 * i as f64 + 5.0 * (i as f64 * 1.3).sin(), 4.0 + 0.4 * i as f64).into_iter().map(move |minutes| Row::named(month, &[("minutes", minutes.max(0.5))])))
        .collect();
    view! {
        <Card class="w-full max-w-2xl">
            <CardHeader>
                <CardTitle>"Session length"</CardTitle>
                <CardDescription>"Toggle the status"</CardDescription>
                <CardAction>
                    <Button variant=Variant::Outline size=Size::Sm on:click=move |_| status.update(|now| *now = if *now == Status::Loading { Status::Ready } else { Status::Loading })>
                        {move || if status.get() == Status::Loading { "Show data" } else { "Show loading" }}
                    </Button>
                </CardAction>
            </CardHeader>
            <CardContent>
                <RidgelineChart data=rows status=status loading_label="Loading" aspect_ratio="16 / 10" aria_label="Session length by month">
                    <Ridgeline data_key="minutes" label="Sessions" fill="var(--chart-1)" />
                    <RidgelineXAxis />
                    <RidgelineYAxis />
                </RidgelineChart>
            </CardContent>
        </Card>
    }
}
// </ridgeline-loading>
