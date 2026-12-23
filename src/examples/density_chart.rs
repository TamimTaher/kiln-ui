//! Examples of Density Chart: one function each, between its markers.

use crate::site::Gallery;
use crate::ui::button::{Button, Size, Variant};
use crate::ui::card::{Card, CardAction, CardContent, CardDescription, CardHeader, CardTitle};
use crate::ui::charts::{Row, Status};
use crate::ui::density_chart::{DensityChart, DensityContours, DensityGrid, DensityLegend, DensityPoints, DensityTooltip, DensityXAxis, DensityYAxis};
use leptos::prelude::*;

pub const GALLERY: Gallery = Gallery {
    slug: "density-chart",
    title: "Density Chart",
    summary: "Where a scatter's points pile up, as contour bands: one estimate or one per group, contours alone, and a loading state.",
    examples: &[
        ("density-default", "Density Chart", "Density chart", "Contour bands under the dots of a scatter."),
        ("density-groups", "Density Chart with Groups", "Density chart", "Each group with its own estimate and color, and a legend naming them."),
        ("density-contours", "Density Chart with Contours Only", "Density chart", "The contour levels alone, with no dots."),
        ("density-loading", "Density Chart Loading State", "Density chart", "A skeleton while loading, then the contours."),
    ],
    source: include_str!("density_chart.rs"),
    render,
};

fn render(slug: &str) -> AnyView {
    match slug {
        "density-default" => density_default().into_any(),
        "density-groups" => density_groups().into_any(),
        "density-contours" => density_contours().into_any(),
        "density-loading" => density_loading().into_any(),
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

// <density-default>
fn density_default() -> impl IntoView {
    // bell(seed, count, middle, spread) is this page's sample data: bell-shaped values, the same every time.
    let rows: Vec<Row> = bell(73, 260, 38.0, 14.0).into_iter().zip(bell(74, 260, 240.0, 60.0)).map(|(days, fare)| Row::named("", &[("days", days.max(1.0)), ("fare", fare.max(60.0))])).collect();
    view! {
        <Card class="w-full max-w-2xl">
            <CardHeader>
                <CardTitle>"Density Chart"</CardTitle>
                <CardDescription>"Fare against days booked ahead"</CardDescription>
            </CardHeader>
            <CardContent>
                <DensityChart data=rows x_data_key="days" y_data_key="fare" aria_label="Fare paid against days booked ahead, for 260 bookings">
                    <DensityGrid horizontal=true />
                    <DensityContours />
                    <DensityPoints x_label="Days ahead" y_label="Fare" />
                    <DensityXAxis label="Days booked ahead" />
                    <DensityYAxis />
                    <DensityTooltip />
                </DensityChart>
            </CardContent>
        </Card>
    }
}
// </density-default>

// <density-groups>
fn density_groups() -> impl IntoView {
    // bell(seed, count, middle, spread) is this page's sample data: bell-shaped values, the same every time.
    let rows: Vec<Row> = [("Economy", 71, 38.0, 14.0, 240.0, 60.0), ("Business", 72, 16.0, 8.0, 610.0, 110.0)]
        .into_iter()
        .flat_map(|(class, seed, days, days_spread, fare, fare_spread)| bell(seed, 160, days, days_spread).into_iter().zip(bell(seed + 9, 160, fare, fare_spread)).map(move |(days, fare)| Row::named(class, &[("days", days.max(1.0)), ("fare", fare.max(60.0))])))
        .collect();
    view! {
        <Card class="w-full max-w-2xl">
            <CardHeader>
                <CardTitle>"Economy and business"</CardTitle>
                <CardDescription>"Two classes, two estimates"</CardDescription>
            </CardHeader>
            <CardContent>
                <DensityChart data=rows x_data_key="days" y_data_key="fare" aria_label="Fare against days booked ahead, for economy and business bookings">
                    <DensityGrid horizontal=true />
                    <DensityContours />
                    <DensityPoints x_label="Days ahead" y_label="Fare" />
                    <DensityXAxis label="Days booked ahead" />
                    <DensityYAxis />
                    <DensityTooltip format_value=|value| format!("{value:.0}") />
                    <DensityLegend />
                </DensityChart>
            </CardContent>
        </Card>
    }
}
// </density-groups>

// <density-contours>
fn density_contours() -> impl IntoView {
    // bell(seed, count, middle, spread) is this page's sample data: bell-shaped values, the same every time.
    let rows: Vec<Row> = bell(75, 220, 50.0, 13.0)
        .into_iter()
        .zip(bell(76, 220, 20.0, 9.0))
        .chain(bell(77, 70, 82.0, 6.0).into_iter().zip(bell(78, 70, 88.0, 5.0)))
        .map(|(x, y)| Row::named("", &[("x", x), ("y", y)]))
        .collect();
    view! {
        <div class="w-full max-w-xs rounded-xl border border-border p-4">
            <p class="mb-2 text-sm font-medium">"Where people tap"</p>
            <DensityChart data=rows aspect_ratio="3 / 4" x_domain=(0.0, 100.0) y_domain=(0.0, 100.0) aria_label="Taps on the home screen" aria_description="Taps gather at the bottom center, around the main button, with a smaller cluster at the top right.">
                <DensityContours thresholds=14 fill_opacity=0.07 stroke_width=0.0 bandwidth=16.0 />
            </DensityChart>
        </div>
    }
}
// </density-contours>

// <density-loading>
fn density_loading() -> impl IntoView {
    let status = RwSignal::new(Status::Loading);
    // bell(seed, count, middle, spread) is this page's sample data: bell-shaped values, the same every time.
    let rows: Vec<Row> = bell(73, 260, 38.0, 14.0).into_iter().zip(bell(74, 260, 240.0, 60.0)).map(|(days, fare)| Row::named("", &[("days", days.max(1.0)), ("fare", fare.max(60.0))])).collect();
    view! {
        <Card class="w-full max-w-2xl">
            <CardHeader>
                <CardTitle>"Bookings"</CardTitle>
                <CardDescription>"Toggle the status"</CardDescription>
                <CardAction>
                    <Button variant=Variant::Outline size=Size::Sm on:click=move |_| status.update(|now| *now = if *now == Status::Loading { Status::Ready } else { Status::Loading })>
                        {move || if status.get() == Status::Loading { "Show data" } else { "Show loading" }}
                    </Button>
                </CardAction>
            </CardHeader>
            <CardContent>
                <DensityChart data=rows x_data_key="days" y_data_key="fare" status=status loading_label="Loading" aria_label="Fare against days booked ahead">
                    <DensityContours />
                    <DensityPoints />
                    <DensityXAxis />
                    <DensityYAxis />
                </DensityChart>
            </CardContent>
        </Card>
    }
}
// </density-loading>
