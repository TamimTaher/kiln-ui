//! Examples of Violin Plot: one function each, between its markers.

use crate::site::Gallery;
use crate::ui::button::{Button, Size, Variant};
use crate::ui::card::{Card, CardAction, CardContent, CardDescription, CardHeader, CardTitle};
use crate::ui::charts::{Grid, Orientation, Row, Status};
use crate::ui::violin_chart::{Violin, ViolinChart, ViolinTooltip, ViolinXAxis, ViolinYAxis};
use leptos::prelude::*;

pub const GALLERY: Gallery = Gallery {
    slug: "violin-chart",
    title: "Violin Plot",
    summary: "The full shape of each category's values: upright or horizontal, two series per category, and a loading state.",
    examples: &[
        ("violin-default", "Violin Plot", "Violin plot", "A violin per region, with the middle half as a bar and the median as a dot."),
        ("violin-horizontal", "Horizontal Violin Plot", "Violin plot", "Categories down the side, each violin lying in its row."),
        ("violin-grouped", "Grouped Violin Plot", "Violin plot", "Two series paired in every category."),
        ("violin-loading", "Violin Plot Loading State", "Violin plot", "Placeholder violins hold the space while loading."),
    ],
    source: include_str!("violin_chart.rs"),
    render,
};

fn render(slug: &str) -> AnyView {
    match slug {
        "violin-default" => violin_default().into_any(),
        "violin-horizontal" => violin_horizontal().into_any(),
        "violin-grouped" => violin_grouped().into_any(),
        "violin-loading" => violin_loading().into_any(),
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

// <violin-default>
fn violin_default() -> impl IntoView {
    // bell(seed, count, middle, spread) is this page's sample data: bell-shaped values, the same every time.
    let rows: Vec<Row> = [("Virginia", 11, 180.0, 40.0), ("Oregon", 12, 210.0, 55.0), ("Frankfurt", 13, 260.0, 45.0), ("Singapore", 14, 340.0, 80.0), ("Sydney", 15, 390.0, 70.0)]
        .into_iter()
        .flat_map(|(region, seed, middle, spread)| {
            // A few slow requests in every region, far out in the tail.
            let slow = bell(seed + 40, 3, middle + spread * 4.0, spread * 0.4);
            bell(seed, 80, middle, spread).into_iter().chain(slow).zip(bell(seed + 20, 83, middle * 1.35, spread * 1.2)).map(move |(desktop, mobile)| Row::named(region, &[("desktop", desktop), ("mobile", mobile)]))
        })
        .collect();
    view! {
        <Card class="w-full max-w-2xl">
            <CardHeader>
                <CardTitle>"Violin Plot"</CardTitle>
                <CardDescription>"Page load time by region, in ms"</CardDescription>
            </CardHeader>
            <CardContent>
                <ViolinChart data=rows aria_label="Page load time by region, as violins">
                    <Grid horizontal=true />
                    <Violin data_key="desktop" label="Page load" />
                    <ViolinXAxis />
                    <ViolinYAxis />
                    <ViolinTooltip />
                </ViolinChart>
            </CardContent>
        </Card>
    }
}
// </violin-default>

// <violin-horizontal>
fn violin_horizontal() -> impl IntoView {
    // bell(seed, count, middle, spread) is this page's sample data: bell-shaped values, the same every time.
    let rows: Vec<Row> = [("Virginia", 11, 180.0, 40.0), ("Oregon", 12, 210.0, 55.0), ("Frankfurt", 13, 260.0, 45.0), ("Singapore", 14, 340.0, 80.0), ("Sydney", 15, 390.0, 70.0)]
        .into_iter()
        .flat_map(|(region, seed, middle, spread)| {
            // A few slow requests in every region, far out in the tail.
            let slow = bell(seed + 40, 3, middle + spread * 4.0, spread * 0.4);
            bell(seed, 80, middle, spread).into_iter().chain(slow).zip(bell(seed + 20, 83, middle * 1.35, spread * 1.2)).map(move |(desktop, mobile)| Row::named(region, &[("desktop", desktop), ("mobile", mobile)]))
        })
        .collect();
    view! {
        <Card class="w-full max-w-2xl">
            <CardHeader>
                <CardTitle>"Page load time"</CardTitle>
                <CardDescription>"Categories down the side"</CardDescription>
            </CardHeader>
            <CardContent>
                <ViolinChart data=rows orientation=Orientation::Horizontal aspect_ratio="16 / 10" aria_label="Page load time by region, as horizontal violins">
                    <Grid vertical=true />
                    <Violin data_key="desktop" label="Page load" />
                    <ViolinXAxis />
                    <ViolinYAxis width=72.0 />
                    <ViolinTooltip />
                </ViolinChart>
            </CardContent>
        </Card>
    }
}
// </violin-horizontal>

// <violin-grouped>
fn violin_grouped() -> impl IntoView {
    // bell(seed, count, middle, spread) is this page's sample data: bell-shaped values, the same every time.
    let rows: Vec<Row> = [("Virginia", 11, 180.0, 40.0), ("Oregon", 12, 210.0, 55.0), ("Frankfurt", 13, 260.0, 45.0), ("Singapore", 14, 340.0, 80.0), ("Sydney", 15, 390.0, 70.0)]
        .into_iter()
        .flat_map(|(region, seed, middle, spread)| {
            // A few slow requests in every region, far out in the tail.
            let slow = bell(seed + 40, 3, middle + spread * 4.0, spread * 0.4);
            bell(seed, 80, middle, spread).into_iter().chain(slow).zip(bell(seed + 20, 83, middle * 1.35, spread * 1.2)).map(move |(desktop, mobile)| Row::named(region, &[("desktop", desktop), ("mobile", mobile)]))
        })
        .collect();
    view! {
        <Card class="w-full max-w-2xl">
            <CardHeader>
                <CardTitle>"Desktop and mobile"</CardTitle>
                <CardDescription>"Side by side in each region"</CardDescription>
            </CardHeader>
            <CardContent>
                <ViolinChart data=rows aria_label="Page load time by region on desktop and mobile, as violins">
                    <Grid horizontal=true />
                    <Violin data_key="desktop" label="Desktop" fill="var(--chart-1)" />
                    <Violin data_key="mobile" label="Mobile" fill="var(--chart-3)" />
                    <ViolinXAxis />
                    <ViolinYAxis />
                    <ViolinTooltip />
                </ViolinChart>
            </CardContent>
        </Card>
    }
}
// </violin-grouped>

// <violin-loading>
fn violin_loading() -> impl IntoView {
    let status = RwSignal::new(Status::Loading);
    // bell(seed, count, middle, spread) is this page's sample data: bell-shaped values, the same every time.
    let rows: Vec<Row> = [("Virginia", 11, 180.0, 40.0), ("Oregon", 12, 210.0, 55.0), ("Frankfurt", 13, 260.0, 45.0), ("Singapore", 14, 340.0, 80.0), ("Sydney", 15, 390.0, 70.0)]
        .into_iter()
        .flat_map(|(region, seed, middle, spread)| {
            // A few slow requests in every region, far out in the tail.
            let slow = bell(seed + 40, 3, middle + spread * 4.0, spread * 0.4);
            bell(seed, 80, middle, spread).into_iter().chain(slow).zip(bell(seed + 20, 83, middle * 1.35, spread * 1.2)).map(move |(desktop, mobile)| Row::named(region, &[("desktop", desktop), ("mobile", mobile)]))
        })
        .collect();
    view! {
        <Card class="w-full max-w-2xl">
            <CardHeader>
                <CardTitle>"Page load time"</CardTitle>
                <CardDescription>"Toggle the status"</CardDescription>
                <CardAction>
                    <Button variant=Variant::Outline size=Size::Sm on:click=move |_| status.update(|now| *now = if *now == Status::Loading { Status::Ready } else { Status::Loading })>
                        {move || if status.get() == Status::Loading { "Show data" } else { "Show loading" }}
                    </Button>
                </CardAction>
            </CardHeader>
            <CardContent>
                <ViolinChart data=rows status=status loading_label="Loading" aria_label="Page load time by region">
                    <Grid horizontal=true />
                    <Violin data_key="desktop" label="Page load" />
                    <ViolinXAxis />
                    <ViolinYAxis />
                </ViolinChart>
            </CardContent>
        </Card>
    }
}
// </violin-loading>
