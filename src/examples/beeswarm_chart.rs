//! Examples of Beeswarm Chart: one function each, between its markers.

use crate::site::Gallery;
use crate::ui::beeswarm_chart::{Beeswarm, BeeswarmChart, BeeswarmTooltip, BeeswarmXAxis, BeeswarmYAxis};
use crate::ui::button::{Button, Size, Variant};
use crate::ui::card::{Card, CardAction, CardContent, CardDescription, CardHeader, CardTitle};
use crate::ui::charts::{Grid, Orientation, Row, Status};
use leptos::prelude::*;

pub const GALLERY: Gallery = Gallery {
    slug: "beeswarm-chart",
    title: "Beeswarm Chart",
    summary: "Every observation as its own dot, packed so none overlap: rows per category, two series in one swarm, upright swarms and a loading state.",
    examples: &[
        ("beeswarm-default", "Beeswarm Chart", "Beeswarm chart", "One dot per observation, packed into its category's row."),
        ("beeswarm-series", "Beeswarm with Two Series", "Beeswarm chart", "Two series share one swarm, and the color tells them apart."),
        ("beeswarm-vertical", "Vertical Beeswarm", "Beeswarm chart", "Categories along the bottom and values up the side."),
        ("beeswarm-loading", "Beeswarm Loading State", "Beeswarm chart", "Skeleton swarms stand in while loading."),
    ],
    source: include_str!("beeswarm_chart.rs"),
    render,
};

fn render(slug: &str) -> AnyView {
    match slug {
        "beeswarm-default" => beeswarm_default().into_any(),
        "beeswarm-series" => beeswarm_series().into_any(),
        "beeswarm-vertical" => beeswarm_vertical().into_any(),
        "beeswarm-loading" => beeswarm_loading().into_any(),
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

// <beeswarm-default>
fn beeswarm_default() -> impl IntoView {
    // bell(seed, count, middle, spread) is this page's sample data: bell-shaped values, the same every time.
    let rows: Vec<Row> = [("Web", 21, 12.0, 3.0), ("Mobile", 22, 19.0, 4.5), ("Data", 23, 27.0, 6.0), ("Infra", 24, 9.0, 2.0)]
        .into_iter()
        .flat_map(|(team, seed, middle, spread)| bell(seed, 48, middle, spread).into_iter().map(move |minutes| Row::named(team, &[("minutes", minutes.max(1.0))])))
        .collect();
    view! {
        <Card class="w-full max-w-2xl">
            <CardHeader>
                <CardTitle>"Beeswarm Chart"</CardTitle>
                <CardDescription>"Deploy time by team, in minutes"</CardDescription>
            </CardHeader>
            <CardContent>
                <BeeswarmChart data=rows aria_label="Deploy time of each deploy, by team">
                    <Grid vertical=true />
                    <Beeswarm data_key="minutes" label="Deploy" />
                    <BeeswarmXAxis />
                    <BeeswarmYAxis width=48.0 />
                    <BeeswarmTooltip />
                </BeeswarmChart>
            </CardContent>
        </Card>
    }
}
// </beeswarm-default>

// <beeswarm-series>
fn beeswarm_series() -> impl IntoView {
    // bell(seed, count, middle, spread) is this page's sample data: bell-shaped values, the same every time.
    let rows: Vec<Row> = bell(31, 70, 24.0, 5.0).into_iter().zip(bell(32, 70, 15.0, 3.5)).map(|(before, after)| Row::named("", &[("before", before), ("after", after)])).collect();
    view! {
        <Card class="w-full max-w-2xl">
            <CardHeader>
                <CardTitle>"Before and after"</CardTitle>
                <CardDescription>"Two samples in one swarm"</CardDescription>
            </CardHeader>
            <CardContent>
                <BeeswarmChart data=rows aspect_ratio="5 / 2" aria_label="Deploy times before and after the pipeline change, in one swarm">
                    <Grid vertical=true />
                    <Beeswarm data_key="before" label="Before" fill="var(--chart-3)" />
                    <Beeswarm data_key="after" label="After" fill="var(--chart-1)" />
                    <BeeswarmXAxis label="Minutes" />
                    <BeeswarmTooltip />
                </BeeswarmChart>
            </CardContent>
        </Card>
    }
}
// </beeswarm-series>

// <beeswarm-vertical>
fn beeswarm_vertical() -> impl IntoView {
    // bell(seed, count, middle, spread) is this page's sample data: bell-shaped values, the same every time.
    let rows: Vec<Row> = [("Web", 21, 12.0, 3.0), ("Mobile", 22, 19.0, 4.5), ("Data", 23, 27.0, 6.0), ("Infra", 24, 9.0, 2.0)]
        .into_iter()
        .flat_map(|(team, seed, middle, spread)| bell(seed, 48, middle, spread).into_iter().map(move |minutes| Row::named(team, &[("minutes", minutes.max(1.0))])))
        .collect();
    view! {
        <Card class="w-full max-w-2xl">
            <CardHeader>
                <CardTitle>"Deploy time"</CardTitle>
                <CardDescription>"A column per team"</CardDescription>
            </CardHeader>
            <CardContent>
                <BeeswarmChart data=rows orientation=Orientation::Vertical aria_label="Deploy time by team, as vertical swarms">
                    <Grid horizontal=true />
                    <Beeswarm data_key="minutes" label="Deploy" radius=3.0 />
                    <BeeswarmXAxis />
                    <BeeswarmYAxis />
                    <BeeswarmTooltip />
                </BeeswarmChart>
            </CardContent>
        </Card>
    }
}
// </beeswarm-vertical>

// <beeswarm-loading>
fn beeswarm_loading() -> impl IntoView {
    let status = RwSignal::new(Status::Loading);
    // bell(seed, count, middle, spread) is this page's sample data: bell-shaped values, the same every time.
    let rows: Vec<Row> = [("Web", 21, 12.0, 3.0), ("Mobile", 22, 19.0, 4.5), ("Data", 23, 27.0, 6.0), ("Infra", 24, 9.0, 2.0)]
        .into_iter()
        .flat_map(|(team, seed, middle, spread)| bell(seed, 48, middle, spread).into_iter().map(move |minutes| Row::named(team, &[("minutes", minutes.max(1.0))])))
        .collect();
    view! {
        <Card class="w-full max-w-2xl">
            <CardHeader>
                <CardTitle>"Deploy time"</CardTitle>
                <CardDescription>"Toggle the status"</CardDescription>
                <CardAction>
                    <Button variant=Variant::Outline size=Size::Sm on:click=move |_| status.update(|now| *now = if *now == Status::Loading { Status::Ready } else { Status::Loading })>
                        {move || if status.get() == Status::Loading { "Show data" } else { "Show loading" }}
                    </Button>
                </CardAction>
            </CardHeader>
            <CardContent>
                <BeeswarmChart data=rows status=status loading_label="Loading" aria_label="Deploy time by team">
                    <Grid vertical=true />
                    <Beeswarm data_key="minutes" label="Deploy" />
                    <BeeswarmXAxis />
                    <BeeswarmYAxis width=48.0 />
                </BeeswarmChart>
            </CardContent>
        </Card>
    }
}
// </beeswarm-loading>
