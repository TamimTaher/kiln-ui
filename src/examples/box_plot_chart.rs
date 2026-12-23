//! Examples of Box Plot: one function each, between its markers.

use crate::site::Gallery;
use crate::ui::box_plot_chart::{BoxPlot, BoxPlotChart, BoxPlotTooltip, BoxPlotXAxis, BoxPlotYAxis};
use crate::ui::button::{Button, Size, Variant};
use crate::ui::card::{Card, CardAction, CardContent, CardDescription, CardHeader, CardTitle};
use crate::ui::charts::{Grid, Orientation, Row, Status};
use leptos::prelude::*;

pub const GALLERY: Gallery = Gallery {
    slug: "box-plot-chart",
    title: "Box Plot",
    summary: "Median, quartiles and outliers per category, worked out from the raw rows: upright or horizontal, grouped, and a loading state.",
    examples: &[
        ("box-plot-default", "Box Plot", "Box plot", "A box per region, with the values past the whiskers drawn as dots."),
        ("box-plot-horizontal", "Horizontal Box Plot", "Box plot", "Categories down the side, boxes running across."),
        ("box-plot-grouped", "Grouped Box Plot", "Box plot", "Two series sharing each category's band."),
        ("box-plot-loading", "Box Plot Loading State", "Box plot", "Skeleton boxes under a label until the status is ready."),
    ],
    source: include_str!("box_plot_chart.rs"),
    render,
};

fn render(slug: &str) -> AnyView {
    match slug {
        "box-plot-default" => box_plot_default().into_any(),
        "box-plot-horizontal" => box_plot_horizontal().into_any(),
        "box-plot-grouped" => box_plot_grouped().into_any(),
        "box-plot-loading" => box_plot_loading().into_any(),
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

// <box-plot-default>
fn box_plot_default() -> impl IntoView {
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
                <CardTitle>"Box Plot"</CardTitle>
                <CardDescription>"Page load time by region, in ms"</CardDescription>
            </CardHeader>
            <CardContent>
                <BoxPlotChart data=rows aria_label="Page load time by region">
                    <Grid horizontal=true />
                    <BoxPlot data_key="desktop" label="Page load" />
                    <BoxPlotXAxis />
                    <BoxPlotYAxis />
                    <BoxPlotTooltip />
                </BoxPlotChart>
            </CardContent>
        </Card>
    }
}
// </box-plot-default>

// <box-plot-horizontal>
fn box_plot_horizontal() -> impl IntoView {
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
                <BoxPlotChart data=rows orientation=Orientation::Horizontal aspect_ratio="16 / 10" aria_label="Page load time by region, as horizontal boxes">
                    <Grid vertical=true />
                    <BoxPlot data_key="desktop" label="Page load" />
                    <BoxPlotXAxis />
                    <BoxPlotYAxis width=72.0 />
                    <BoxPlotTooltip />
                </BoxPlotChart>
            </CardContent>
        </Card>
    }
}
// </box-plot-horizontal>

// <box-plot-grouped>
fn box_plot_grouped() -> impl IntoView {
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
                <BoxPlotChart data=rows aria_label="Page load time by region on desktop and mobile">
                    <Grid horizontal=true />
                    <BoxPlot data_key="desktop" label="Desktop" fill="var(--chart-1)" />
                    <BoxPlot data_key="mobile" label="Mobile" fill="var(--chart-3)" />
                    <BoxPlotXAxis />
                    <BoxPlotYAxis />
                    <BoxPlotTooltip />
                </BoxPlotChart>
            </CardContent>
        </Card>
    }
}
// </box-plot-grouped>

// <box-plot-loading>
fn box_plot_loading() -> impl IntoView {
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
                <BoxPlotChart data=rows status=status loading_label="Loading" aria_label="Page load time by region">
                    <Grid horizontal=true />
                    <BoxPlot data_key="desktop" label="Page load" />
                    <BoxPlotXAxis />
                    <BoxPlotYAxis />
                </BoxPlotChart>
            </CardContent>
        </Card>
    }
}
// </box-plot-loading>
