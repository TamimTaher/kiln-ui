//! Examples of Ring Chart: one function each, between its markers.

use crate::site::Gallery;
use crate::ui::card::{Card, CardContent, CardDescription, CardHeader, CardTitle};
use crate::ui::chart_frame::{ChartLegend, ChartLegendHoverProvider, Datum, palette};
use crate::ui::charts::{ChartTooltip, compact};
use crate::ui::ring_chart::{LineCap, Ring, RingCenter, RingChart, RingGrid, RingLabels};
use leptos::prelude::*;
use std::f64::consts::{FRAC_PI_2, PI};

pub const GALLERY: Gallery = Gallery {
    slug: "ring-chart",
    title: "Ring Chart",
    summary: "Concentric progress rings: one goal or a target per ring, a center readout, arcs and half rings, a progress grid and a legend.",
    examples: &[
        ("ring-default", "Ring Chart", "Ring chart", "Three goals as rings, each filling against its own target."),
        ("ring-center-custom", "Ring Chart with Custom Center", "Ring chart", "Each ring has its own target, and the center reads out the hovered ring."),
        ("ring-arc", "Three-Quarter Ring Chart", "Ring chart", "A 270 degree sweep, with square ends on the outer ring."),
        ("ring-legend", "Ring Chart with Legend", "Ring chart", "A legend with each ring's value that highlights along with the rings."),
        ("ring-grid", "Ring Chart with Progress Grid", "Ring chart", "Spokes at each quarter of the goal, and each ring named in its own color in the gap."),
        ("ring-semicircle", "Half Ring Chart", "Ring chart", "Rings across the top half, with spokes at 0, 50 and 100 percent."),
    ],
    source: include_str!("ring_chart.rs"),
    render,
};

fn render(slug: &str) -> AnyView {
    match slug {
        "ring-default" => ring_default().into_any(),
        "ring-center-custom" => ring_center_custom().into_any(),
        "ring-arc" => ring_arc().into_any(),
        "ring-legend" => ring_legend().into_any(),
        "ring-grid" => ring_grid().into_any(),
        "ring-semicircle" => ring_semicircle().into_any(),
        _ => ().into_any(),
    }
}

// <ring-default>
fn ring_default() -> impl IntoView {
    let data = vec![
        Datum::new("Move", 420.0).max(600.0),
        Datum::new("Exercise", 24.0).max(30.0),
        Datum::new("Stand", 9.0).max(12.0),
    ];
    view! {
        <Card class="w-full max-w-sm">
            <CardHeader>
                <CardTitle>"Ring Chart"</CardTitle>
                <CardDescription>"Activity goals today"</CardDescription>
            </CardHeader>
            <CardContent>
                <RingChart data=data class="mx-auto max-w-60" aria_label="Activity goals today: move, exercise and stand">
                    <ChartTooltip />
                </RingChart>
            </CardContent>
        </Card>
    }
}
// </ring-default>

// <ring-center-custom>
fn ring_center_custom() -> impl IntoView {
    let data = vec![Datum::new("Spring appeal", 18400.0).max(25000.0), Datum::new("Gala", 61200.0).max(60000.0), Datum::new("Matching gifts", 9300.0).max(40000.0)];
    view! {
        <Card class="w-full max-w-sm">
            <CardHeader>
                <CardTitle>"Fundraising"</CardTitle>
                <CardDescription>"Three campaigns, three goals"</CardDescription>
            </CardHeader>
            <CardContent>
                <RingChart data=data class="mx-auto max-w-60" aria_label="Money raised by three campaigns against their own goals">
                    <RingCenter default_label="Raised" prefix="$" format_value=compact />
                    <ChartTooltip />
                </RingChart>
            </CardContent>
        </Card>
    }
}
// </ring-center-custom>

// <ring-arc>
fn ring_arc() -> impl IntoView {
    let data = vec![
        Datum::new("Move", 420.0).max(600.0),
        Datum::new("Exercise", 24.0).max(30.0),
        Datum::new("Stand", 9.0).max(12.0),
    ];
    view! {
        <Card class="w-full max-w-sm">
            <CardHeader>
                <CardTitle>"Activity goals"</CardTitle>
                <CardDescription>"A three-quarter arc, the inner ring square-ended"</CardDescription>
            </CardHeader>
            <CardContent>
                <RingChart data=data start_angle={-0.75 * PI} end_angle={0.75 * PI} class="mx-auto max-w-60" aria_label="Activity goals on a three-quarter arc">
                    <Ring index=0 line_cap=LineCap::Butt />
                    <RingCenter default_label="Today" />
                </RingChart>
            </CardContent>
        </Card>
    }
}
// </ring-arc>

// <ring-legend>
fn ring_legend() -> impl IntoView {
    let data = vec![
        Datum::new("Move", 420.0).max(600.0),
        Datum::new("Exercise", 24.0).max(30.0),
        Datum::new("Stand", 9.0).max(12.0),
    ];
    view! {
        <ChartLegendHoverProvider>
            <div class="flex w-full max-w-md items-center gap-6 rounded-xl border border-border p-5">
                <RingChart data=data class="w-40 shrink-0" aria_label="Activity goals today">
                    <RingCenter default_label="Today" />
                </RingChart>
                <ChartLegend
                    vertical=true
                    class="flex-1"
                    items=["Move", "Exercise", "Stand"].into_iter().enumerate().map(|(i, name)| (name.to_string(), palette(i))).collect()
                    values=vec!["420 / 600 kcal".to_string(), "24 / 30 min".to_string(), "9 / 12 h".to_string()]
                />
            </div>
        </ChartLegendHoverProvider>
    }
}
// </ring-legend>

// <ring-grid>
fn ring_grid() -> impl IntoView {
    let data = vec![Datum::new("Support", 61.0).max(100.0), Datum::new("Sales", 84.0).max(100.0), Datum::new("Product", 47.0).max(100.0)];
    view! {
        <Card class="w-full max-w-sm">
            <CardHeader>
                <CardTitle>"Quarterly targets"</CardTitle>
                <CardDescription>"How far along each team is"</CardDescription>
            </CardHeader>
            <CardContent>
                <RingChart data=data start_angle=0.0 end_angle={1.5 * PI} padding=30.0 stroke_width=12.0 class="mx-auto max-w-72" aria_label="Progress of three teams toward their quarterly targets">
                    <RingGrid />
                    <RingLabels color_by_ring=true />
                </RingChart>
            </CardContent>
        </Card>
    }
}
// </ring-grid>

// <ring-semicircle>
fn ring_semicircle() -> impl IntoView {
    let data = vec![Datum::new("Support", 61.0).max(100.0), Datum::new("Sales", 84.0).max(100.0), Datum::new("Product", 47.0).max(100.0)];
    view! {
        <RingChart data=data start_angle={-FRAC_PI_2} end_angle=FRAC_PI_2 padding=26.0 aspect_ratio="2 / 1" class="mx-auto max-w-80" aria_label="Progress of three teams toward their targets, on a half circle">
            <RingGrid ticks=vec![0.0, 0.5, 1.0] />
            <RingLabels color_by_ring=true />
        </RingChart>
    }
}
// </ring-semicircle>
