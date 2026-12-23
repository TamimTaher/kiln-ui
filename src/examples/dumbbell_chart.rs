//! Examples of Dumbbell Chart: one function each, between its markers.

use crate::site::Gallery;
use crate::ui::bar_chart::{BarXAxis, BarYAxis};
use crate::ui::button::{Button, Size, Variant};
use crate::ui::card::{Card, CardAction, CardContent, CardDescription, CardHeader, CardTitle};
use crate::ui::chart_frame::{ChartLegend, ChartLegendHoverProvider};
use crate::ui::charts::{ChartTooltip, Grid, Orientation, Row, Status};
use crate::ui::dumbbell_chart::{Dumbbell, DumbbellChart};
use leptos::prelude::*;

pub const GALLERY: Gallery = Gallery {
    slug: "dumbbell-chart",
    title: "Dumbbell Chart",
    summary: "Two values per category and the gap between them: horizontal or upright, with labels and a legend, and a loading state.",
    examples: &[
        ("dumbbell-default", "Dumbbell Chart", "Dumbbell chart", "A before and an after per region, the bar between them showing the change."),
        ("dumbbell-legend", "Dumbbell Chart with Legend", "Dumbbell chart", "Both ends labeled, with a legend naming the two surveys."),
        ("dumbbell-vertical", "Vertical Dumbbell Chart", "Dumbbell chart", "Dumbbells standing upright, so each gap reads as a drop."),
        ("dumbbell-loading", "Dumbbell Chart Loading State", "Dumbbell chart", "A skeleton that a toggle swaps for the data."),
    ],
    source: include_str!("dumbbell_chart.rs"),
    render,
};

fn render(slug: &str) -> AnyView {
    match slug {
        "dumbbell-default" => dumbbell_default().into_any(),
        "dumbbell-legend" => dumbbell_legend().into_any(),
        "dumbbell-vertical" => dumbbell_vertical().into_any(),
        "dumbbell-loading" => dumbbell_loading().into_any(),
        _ => ().into_any(),
    }
}

// <dumbbell-default>
fn dumbbell_default() -> impl IntoView {
    let rows = Row::categories(&["North America", "Europe", "Asia Pacific", "Latin America", "Middle East"], &[
        ("before", &[62.0, 58.0, 44.0, 39.0, 31.0]),
        ("after", &[71.0, 66.0, 61.0, 42.0, 47.0]),
    ]);
    view! {
        <Card class="w-full max-w-2xl">
            <CardHeader>
                <CardTitle>"Dumbbell Chart"</CardTitle>
                <CardDescription>"Satisfaction before and after the redesign"</CardDescription>
            </CardHeader>
            <CardContent>
                <DumbbellChart data=rows aria_label="Satisfaction by region before and after the redesign">
                    <Grid vertical=true />
                    <Dumbbell from="before" from_label="Before" to="after" to_label="After" />
                    <BarXAxis />
                    <BarYAxis width=112.0 />
                    <ChartTooltip />
                </DumbbellChart>
            </CardContent>
        </Card>
    }
}
// </dumbbell-default>

// <dumbbell-legend>
fn dumbbell_legend() -> impl IntoView {
    let rows = Row::categories(&["North America", "Europe", "Asia Pacific", "Latin America", "Middle East"], &[
        ("before", &[62.0, 58.0, 44.0, 39.0, 31.0]),
        ("after", &[71.0, 66.0, 61.0, 42.0, 47.0]),
    ]);
    view! {
        <Card class="w-full max-w-2xl">
            <CardHeader>
                <CardTitle>"Satisfaction"</CardTitle>
                <CardDescription>"Hover a legend row"</CardDescription>
            </CardHeader>
            <CardContent>
                <ChartLegendHoverProvider>
                    <DumbbellChart data=rows aria_label="Satisfaction by region before and after the redesign">
                        <Grid vertical=true />
                        <Dumbbell from="before" from_label="Before" to="after" to_label="After" show_values=true show_change=true />
                        <BarYAxis width=112.0 />
                        <ChartTooltip />
                    </DumbbellChart>
                    <ChartLegend class="mt-3" items=vec![("Before".to_string(), "var(--muted-foreground)".to_string()), ("After".to_string(), "var(--chart-1)".to_string())] />
                </ChartLegendHoverProvider>
            </CardContent>
        </Card>
    }
}
// </dumbbell-legend>

// <dumbbell-vertical>
fn dumbbell_vertical() -> impl IntoView {
    let rows = Row::categories(&["Design", "Web", "Mobile", "Data", "Infra", "Support"], &[
        ("budget", &[180.0, 320.0, 260.0, 210.0, 400.0, 150.0]),
        ("actual", &[164.0, 356.0, 248.0, 262.0, 371.0, 158.0]),
    ]);
    view! {
        <Card class="w-full max-w-2xl">
            <CardHeader>
                <CardTitle>"Budget and actual"</CardTitle>
                <CardDescription>"By team, in $k"</CardDescription>
            </CardHeader>
            <CardContent>
                <DumbbellChart data=rows orientation=Orientation::Vertical aria_label="Budget and actual spend by team">
                    <Grid horizontal=true />
                    <Dumbbell from="budget" from_label="Budget" to="actual" to_label="Actual" to_color="var(--chart-4)" />
                    <BarXAxis />
                    <BarYAxis />
                    <ChartTooltip />
                </DumbbellChart>
            </CardContent>
        </Card>
    }
}
// </dumbbell-vertical>

// <dumbbell-loading>
fn dumbbell_loading() -> impl IntoView {
    let status = RwSignal::new(Status::Loading);
    let rows = Row::categories(&["North America", "Europe", "Asia Pacific", "Latin America", "Middle East"], &[
        ("before", &[62.0, 58.0, 44.0, 39.0, 31.0]),
        ("after", &[71.0, 66.0, 61.0, 42.0, 47.0]),
    ]);
    view! {
        <Card class="w-full max-w-2xl">
            <CardHeader>
                <CardTitle>"Satisfaction"</CardTitle>
                <CardDescription>"Toggle the status"</CardDescription>
                <CardAction>
                    <Button variant=Variant::Outline size=Size::Sm on:click=move |_| status.update(|now| *now = if *now == Status::Loading { Status::Ready } else { Status::Loading })>
                        {move || if status.get() == Status::Loading { "Show data" } else { "Show loading" }}
                    </Button>
                </CardAction>
            </CardHeader>
            <CardContent>
                <DumbbellChart data=rows status=status loading_label="Loading" aria_label="Satisfaction by region">
                    <Grid vertical=true />
                    <Dumbbell from="before" from_label="Before" to="after" to_label="After" />
                    <BarXAxis />
                    <BarYAxis width=112.0 />
                    <ChartTooltip />
                </DumbbellChart>
            </CardContent>
        </Card>
    }
}
// </dumbbell-loading>
