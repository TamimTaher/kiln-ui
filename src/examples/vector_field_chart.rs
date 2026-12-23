//! Examples of Vector Field: one function each, between its markers.

use crate::site::Gallery;
use crate::ui::button::{Button, Size, Variant};
use crate::ui::card::{Card, CardAction, CardContent, CardDescription, CardHeader, CardTitle};
use crate::ui::charts::{Row, Status};
use crate::ui::vector_field_chart::{VectorFieldArrows, VectorFieldChart, VectorFieldGrid, VectorFieldLegend, VectorFieldTooltip, VectorFieldXAxis, VectorFieldYAxis};
use leptos::prelude::*;

pub const GALLERY: Gallery = Gallery {
    slug: "vector-field-chart",
    title: "Vector Field",
    summary: "A direction and a strength at many places at once: arrows from components or from a heading and a speed, and a loading state.",
    examples: &[
        ("vector-field-default", "Vector Field", "Vector field", "Wind as one arrow per sample, longer and deeper in color where it is stronger."),
        ("vector-field-stations", "Vector Field of Weather Stations", "Vector field", "Arrows from a heading and a speed instead of east and north components."),
        ("vector-field-loading", "Vector Field Loading State", "Vector field", "A skeleton while loading, then the field."),
    ],
    source: include_str!("vector_field_chart.rs"),
    render,
};

fn render(slug: &str) -> AnyView {
    match slug {
        "vector-field-default" => vector_field_default().into_any(),
        "vector-field-stations" => vector_field_stations().into_any(),
        "vector-field-loading" => vector_field_loading().into_any(),
        _ => ().into_any(),
    }
}

// <vector-field-default>
fn vector_field_default() -> impl IntoView {
    // A grid of samples: wind swirling around a low at (8, 52).
    let rows: Vec<Row> = (0..12)
        .flat_map(|column| (0..8).map(move |row| (2.0 + column as f64, 48.5 + row as f64)))
        .map(|(longitude, latitude)| {
            let (dx, dy) = (longitude - 8.0, latitude - 52.0);
            let far = (dx * dx + dy * dy).sqrt().max(0.6);
            // Faster near the low, turning counterclockwise around it.
            let speed = 26.0 / (1.0 + far * 0.55);
            Row::named("", &[("longitude", longitude), ("latitude", latitude), ("u", -dy / far * speed), ("v", dx / far * speed)])
        })
        .collect();
    view! {
        <Card class="w-full max-w-2xl">
            <CardHeader>
                <CardTitle>"Vector Field"</CardTitle>
                <CardDescription>"Wind around a low, in knots"</CardDescription>
            </CardHeader>
            <CardContent>
                <VectorFieldChart data=rows x_data_key="longitude" y_data_key="latitude" aria_label="Wind direction and speed around a low over the North Sea">
                    <VectorFieldGrid horizontal=true vertical=true />
                    <VectorFieldArrows />
                    <VectorFieldXAxis format_value=|value| format!("{value:.0}°E") />
                    <VectorFieldYAxis format_value=|value| format!("{value:.0}°N") />
                    <VectorFieldTooltip value_label="Speed" format_value=|value| format!("{value:.0} kn") />
                    <VectorFieldLegend title="Wind speed" />
                </VectorFieldChart>
            </CardContent>
        </Card>
    }
}
// </vector-field-default>

// <vector-field-stations>
fn vector_field_stations() -> impl IntoView {
    let rows: Vec<Row> = (0..14)
        .flat_map(|along| (0..5).map(move |across| (along as f64, across as f64)))
        .map(|(x, y)| {
            // The stream runs east, bending with the channel, fastest in the middle.
            let heading = 90.0 + 28.0 * (x / 2.2).sin();
            let knots = 0.6 + 2.4 * (1.0 - ((y - 2.0) / 2.6).powi(2));
            Row::named("", &[("x", x), ("y", y), ("heading", heading), ("knots", knots)])
        })
        .collect();
    view! {
        <Card class="w-full max-w-2xl">
            <CardHeader>
                <CardTitle>"Current"</CardTitle>
                <CardDescription>"From a heading and a speed"</CardDescription>
            </CardHeader>
            <CardContent>
                <VectorFieldChart data=rows aria_label="Current direction and speed along a channel">
                    <VectorFieldGrid horizontal=true />
                    <VectorFieldArrows angle_data_key="heading" magnitude_data_key="knots" />
                    <VectorFieldXAxis label="Kilometers along the channel" />
                    <VectorFieldYAxis />
                    <VectorFieldTooltip value_label="Speed" format_value=|value| format!("{value:.1} kn") />
                    <VectorFieldLegend title="Knots" />
                </VectorFieldChart>
            </CardContent>
        </Card>
    }
}
// </vector-field-stations>

// <vector-field-loading>
fn vector_field_loading() -> impl IntoView {
    let status = RwSignal::new(Status::Loading);
    // A grid of samples: wind swirling around a low at (8, 52).
    let rows: Vec<Row> = (0..12)
        .flat_map(|column| (0..8).map(move |row| (2.0 + column as f64, 48.5 + row as f64)))
        .map(|(longitude, latitude)| {
            let (dx, dy) = (longitude - 8.0, latitude - 52.0);
            let far = (dx * dx + dy * dy).sqrt().max(0.6);
            // Faster near the low, turning counterclockwise around it.
            let speed = 26.0 / (1.0 + far * 0.55);
            Row::named("", &[("longitude", longitude), ("latitude", latitude), ("u", -dy / far * speed), ("v", dx / far * speed)])
        })
        .collect();
    view! {
        <Card class="w-full max-w-2xl">
            <CardHeader>
                <CardTitle>"Wind"</CardTitle>
                <CardDescription>"Toggle the status"</CardDescription>
                <CardAction>
                    <Button variant=Variant::Outline size=Size::Sm on:click=move |_| status.update(|now| *now = if *now == Status::Loading { Status::Ready } else { Status::Loading })>
                        {move || if status.get() == Status::Loading { "Show data" } else { "Show loading" }}
                    </Button>
                </CardAction>
            </CardHeader>
            <CardContent>
                <VectorFieldChart data=rows x_data_key="longitude" y_data_key="latitude" status=status loading_label="Loading" aria_label="Wind direction and speed">
                    <VectorFieldArrows />
                    <VectorFieldXAxis />
                    <VectorFieldYAxis />
                </VectorFieldChart>
            </CardContent>
        </Card>
    }
}
// </vector-field-loading>
