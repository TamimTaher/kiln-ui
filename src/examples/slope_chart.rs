//! Examples of Slope Chart: one function each, between its markers.

use crate::site::Gallery;
use crate::ui::button::{Button, Size, Variant};
use crate::ui::card::{Card, CardAction, CardContent, CardDescription, CardHeader, CardTitle};
use crate::ui::charts::{ChartTooltip, Row, Status};
use crate::ui::slope_chart::{Slope, SlopeChart};
use leptos::prelude::*;

pub const GALLERY: Gallery = Gallery {
    slug: "slope-chart",
    title: "Slope Chart",
    summary: "Before and after per category as one line between two columns: rises and falls colored apart, lower-is-better, and a loading state.",
    examples: &[
        ("slope-default", "Slope Chart", "Slope chart", "A score per country in two years, each line colored by whether it rose or fell."),
        ("slope-response-time", "Slope Chart Where Lower Is Better", "Slope chart", "Response times before and after: a drop takes the accent color, a rise is muted."),
        ("slope-loading", "Slope Chart Loading State", "Slope chart", "A skeleton until the two columns load."),
    ],
    source: include_str!("slope_chart.rs"),
    render,
};

fn render(slug: &str) -> AnyView {
    match slug {
        "slope-default" => slope_default().into_any(),
        "slope-response-time" => slope_response_time().into_any(),
        "slope-loading" => slope_loading().into_any(),
        _ => ().into_any(),
    }
}

// <slope-default>
fn slope_default() -> impl IntoView {
    let rows = Row::categories(&["Norway", "Germany", "Japan", "Brazil", "India", "Kenya"], &[
        ("y2025", &[88.0, 54.0, 38.0, 46.0, 29.0, 21.0]),
        ("y2026", &[91.0, 61.0, 36.0, 55.0, 41.0, 20.0]),
    ]);
    view! {
        <Card class="w-full max-w-2xl">
            <CardHeader>
                <CardTitle>"Slope Chart"</CardTitle>
                <CardDescription>"Electric share of new cars, in percent"</CardDescription>
            </CardHeader>
            <CardContent>
                <SlopeChart data=rows aspect_ratio="16 / 10" aria_label="Electric share of new cars by country, 2025 and 2026">
                    <Slope from="y2025" from_label="2025" to="y2026" to_label="2026" format_value=|value| format!("{value:.0}%") />
                    <ChartTooltip />
                </SlopeChart>
            </CardContent>
        </Card>
    }
}
// </slope-default>

// <slope-response-time>
fn slope_response_time() -> impl IntoView {
    let rows = Row::categories(&["Checkout", "Search", "Home", "Product", "Account"], &[
        ("before", &[4.2, 3.1, 2.4, 2.9, 1.6]),
        ("after", &[2.1, 1.4, 2.6, 1.7, 1.5]),
    ]);
    view! {
        <Card class="w-full max-w-2xl">
            <CardHeader>
                <CardTitle>"Page load time"</CardTitle>
                <CardDescription>"Before and after the rewrite, in seconds"</CardDescription>
            </CardHeader>
            <CardContent>
                <SlopeChart data=rows aspect_ratio="16 / 10" aria_label="Page load time by page before and after the rewrite">
                    <Slope from="before" from_label="Before" to="after" to_label="After" increase_color="var(--muted-foreground)" decrease_color="var(--chart-1)" format_value=|value| format!("{value:.1}s") />
                    <ChartTooltip />
                </SlopeChart>
            </CardContent>
        </Card>
    }
}
// </slope-response-time>

// <slope-loading>
fn slope_loading() -> impl IntoView {
    let status = RwSignal::new(Status::Loading);
    let rows = Row::categories(&["Norway", "Germany", "Japan", "Brazil", "India", "Kenya"], &[
        ("y2025", &[88.0, 54.0, 38.0, 46.0, 29.0, 21.0]),
        ("y2026", &[91.0, 61.0, 36.0, 55.0, 41.0, 20.0]),
    ]);
    view! {
        <Card class="w-full max-w-2xl">
            <CardHeader>
                <CardTitle>"Electric share"</CardTitle>
                <CardDescription>"Toggle the status"</CardDescription>
                <CardAction>
                    <Button variant=Variant::Outline size=Size::Sm on:click=move |_| status.update(|now| *now = if *now == Status::Loading { Status::Ready } else { Status::Loading })>
                        {move || if status.get() == Status::Loading { "Show data" } else { "Show loading" }}
                    </Button>
                </CardAction>
            </CardHeader>
            <CardContent>
                <SlopeChart data=rows status=status loading_label="Loading" aspect_ratio="16 / 10" aria_label="Electric share of new cars">
                    <Slope from="y2025" from_label="2025" to="y2026" to_label="2026" />
                    <ChartTooltip />
                </SlopeChart>
            </CardContent>
        </Card>
    }
}
// </slope-loading>
