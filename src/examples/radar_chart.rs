//! Examples of Radar Chart: one function each, between its markers.

use crate::site::Gallery;
use crate::ui::radar_chart::RadarGridShape;
use crate::ui::card::{Card, CardContent, CardDescription, CardHeader, CardTitle};
use crate::ui::chart_frame::{ChartLegend, ChartLegendHoverProvider, palette};
use crate::ui::charts::ChartTooltip;
use crate::ui::radar_chart::{RadarArea, RadarAxis, RadarChart, RadarGrid, RadarLabels, RadarSeries};
use leptos::prelude::*;

pub const GALLERY: Gallery = Gallery {
    slug: "radar-chart",
    title: "Radar Chart",
    summary: "Profiles compared on the same measures: with a legend, a controlled hover, fills only, fewer grid rings, no spokes, and shapes of three to six sides.",
    examples: &[
        ("radar-default", "Radar Chart", "Radar chart", "Two campaigns on six measures, one polygon each, over the grid, the spokes and the labels."),
        ("radar-hover", "Radar Chart with Controlled Hover", "Radar chart", "The hovered shape is named under the chart, and the measure under the pointer brightens."),
        ("radar-minimal", "Minimal Radar Chart", "Radar chart", "One series and its labels, with no grid, spokes or dots."),
        ("radar-hover-legend", "Radar Chart with Legend", "Radar chart", "A legend with each series' average that highlights along with the shapes."),
        ("radar-triangle", "Triangle Radar Chart", "Radar chart", "Two hosting plans scored on three measures, so each profile is a triangle."),
        ("radar-fill-only", "Radar Chart with Fills Only", "Radar chart", "Two series as flat fills over six measures: no outlines, dots, spokes or ring values."),
        ("radar-single", "Single Series Radar Chart", "Radar chart", "One lopsided profile without dots at its corners, over the full grid and spokes."),
        ("radar-levels", "Radar Chart with Three Levels", "Radar chart", "Three plain grid rings instead of five, without spokes, ring values or dots."),
        ("radar-grid-only", "Radar Chart without Spokes", "Radar chart", "Two support tiers on three measures over the grid rings and their values, with no spokes."),
        ("radar-outline", "Radar Chart with Outlines Only", "Radar chart", "Two outlines compare profiles over a grid without spokes."),
        ("radar-custom-labels", "Radar Chart with Custom Labels", "Radar chart", "Two values appear directly above the corresponding metric name."),
        ("radar-single-ring", "Radar Chart with a Single Grid Ring", "Radar chart", "One polygon traces the outer boundary."),
        ("radar-circle-grid", "Radar Chart with a Circular Grid", "Radar chart", "Circular rings and spokes guide the eye from the center."),
        ("radar-circle-no-spokes", "Radar Chart with Circular Rings Only", "Radar chart", "Concentric circles replace the spokes."),
        ("radar-circle-filled", "Radar Chart with a Filled Circular Grid", "Radar chart", "A shaded disc sits behind the concentric rings and profile."),
        ("radar-polygon-filled", "Radar Chart with a Filled Polygon Grid", "Radar chart", "The polygon grid has a shaded background."),
    ],
    source: include_str!("radar_chart.rs"),
    render,
};

fn render(slug: &str) -> AnyView {
    match slug {
        "radar-default" => radar_default().into_any(),
        "radar-hover" => radar_hover().into_any(),
        "radar-minimal" => radar_minimal().into_any(),
        "radar-hover-legend" => radar_hover_legend().into_any(),
        "radar-triangle" => radar_triangle().into_any(),
        "radar-fill-only" => radar_fill_only().into_any(),
        "radar-single" => radar_single().into_any(),
        "radar-levels" => radar_levels().into_any(),
        "radar-grid-only" => radar_grid_only().into_any(),
        "radar-outline" => radar_outline().into_any(),
        "radar-custom-labels" => radar_custom_labels().into_any(),
        "radar-single-ring" => radar_single_ring().into_any(),
        "radar-circle-grid" => radar_circle_grid().into_any(),
        "radar-circle-no-spokes" => radar_circle_no_spokes().into_any(),
        "radar-circle-filled" => radar_circle_filled().into_any(),
        "radar-polygon-filled" => radar_polygon_filled().into_any(),
        _ => ().into_any(),
    }
}

// <radar-outline>
fn radar_outline() -> impl IntoView {
    let metrics = ["Pace", "Power", "Range", "Control", "Grip", "Comfort"];
    let first = metrics.into_iter().zip([76.0, 64.0, 82.0, 70.0, 58.0, 84.0]).collect::<Vec<_>>();
    let second = metrics.into_iter().zip([61.0, 85.0, 67.0, 75.0, 83.0, 68.0]).collect::<Vec<_>>();
    let profiles = vec![RadarSeries::new("Cedar", &first), RadarSeries::new("Quartz", &second)];
    view! {
        <RadarChart data=profiles metrics=metrics.to_vec() class="mx-auto max-w-md" aria_label="Cedar and Quartz shown as unfilled profiles" >
            <RadarGrid show_labels=false />
            <RadarLabels />
            <RadarArea index=0 show_points=false fill_opacity=0.0 />
            <RadarArea index=1 show_points=false fill_opacity=0.0 />
            <ChartTooltip />
        </RadarChart>
    }
}
// </radar-outline>

// <radar-custom-labels>
fn radar_custom_labels() -> impl IntoView {
    let metrics = ["Pace", "Power", "Range", "Control", "Grip", "Comfort"];
    let first = metrics.into_iter().zip([76.0, 64.0, 82.0, 70.0, 58.0, 84.0]).collect::<Vec<_>>();
    let second = metrics.into_iter().zip([61.0, 85.0, 67.0, 75.0, 83.0, 68.0]).collect::<Vec<_>>();
    let profiles = vec![RadarSeries::new("Cedar", &first), RadarSeries::new("Quartz", &second)];
    view! {
        <RadarChart data=profiles metrics=metrics.to_vec() class="mx-auto max-w-md" aria_label="Cedar and Quartz scores printed at each metric" margin=62.0>
            <RadarGrid show_labels=false />
            <RadarAxis />
            <RadarLabels show_series_values=true />
            <RadarArea index=0 />
            <RadarArea index=1 />
            <ChartTooltip />
        </RadarChart>
    }
}
// </radar-custom-labels>

// <radar-single-ring>
fn radar_single_ring() -> impl IntoView {
    let metrics = ["Pace", "Power", "Range", "Control", "Grip", "Comfort"];
    let first = metrics.into_iter().zip([76.0, 64.0, 82.0, 70.0, 58.0, 84.0]).collect::<Vec<_>>();
    let second = metrics.into_iter().zip([61.0, 85.0, 67.0, 75.0, 83.0, 68.0]).collect::<Vec<_>>();
    let profiles = vec![RadarSeries::new("Cedar", &first), RadarSeries::new("Quartz", &second)];
    view! {
        <RadarChart data=profiles metrics=metrics.to_vec() class="mx-auto max-w-md" aria_label="Cedar over a custom one-ring radar grid" levels=1>
            <RadarGrid show_labels=false />
            <RadarLabels />
            <RadarArea index=0 />
            <ChartTooltip />
        </RadarChart>
    }
}
// </radar-single-ring>

// <radar-circle-grid>
fn radar_circle_grid() -> impl IntoView {
    let metrics = ["Pace", "Power", "Range", "Control", "Grip", "Comfort"];
    let first = metrics.into_iter().zip([76.0, 64.0, 82.0, 70.0, 58.0, 84.0]).collect::<Vec<_>>();
    let second = metrics.into_iter().zip([61.0, 85.0, 67.0, 75.0, 83.0, 68.0]).collect::<Vec<_>>();
    let profiles = vec![RadarSeries::new("Cedar", &first), RadarSeries::new("Quartz", &second)];
    view! {
        <RadarChart data=profiles metrics=metrics.to_vec() class="mx-auto max-w-md" aria_label="Cedar over circular rings with spokes" >
            <RadarGrid shape=RadarGridShape::Circle show_labels=false />
            <RadarAxis />
            <RadarLabels />
            <RadarArea index=0 />
            <ChartTooltip />
        </RadarChart>
    }
}
// </radar-circle-grid>

// <radar-circle-no-spokes>
fn radar_circle_no_spokes() -> impl IntoView {
    let metrics = ["Pace", "Power", "Range", "Control", "Grip", "Comfort"];
    let first = metrics.into_iter().zip([76.0, 64.0, 82.0, 70.0, 58.0, 84.0]).collect::<Vec<_>>();
    let second = metrics.into_iter().zip([61.0, 85.0, 67.0, 75.0, 83.0, 68.0]).collect::<Vec<_>>();
    let profiles = vec![RadarSeries::new("Cedar", &first), RadarSeries::new("Quartz", &second)];
    view! {
        <RadarChart data=profiles metrics=metrics.to_vec() class="mx-auto max-w-md" aria_label="Cedar over circular rings without spokes" >
            <RadarGrid shape=RadarGridShape::Circle show_labels=false />
            <RadarLabels />
            <RadarArea index=0 />
            <ChartTooltip />
        </RadarChart>
    }
}
// </radar-circle-no-spokes>

// <radar-circle-filled>
fn radar_circle_filled() -> impl IntoView {
    let metrics = ["Pace", "Power", "Range", "Control", "Grip", "Comfort"];
    let first = metrics.into_iter().zip([76.0, 64.0, 82.0, 70.0, 58.0, 84.0]).collect::<Vec<_>>();
    let second = metrics.into_iter().zip([61.0, 85.0, 67.0, 75.0, 83.0, 68.0]).collect::<Vec<_>>();
    let profiles = vec![RadarSeries::new("Cedar", &first), RadarSeries::new("Quartz", &second)];
    view! {
        <RadarChart data=profiles metrics=metrics.to_vec() class="mx-auto max-w-md" aria_label="Cedar over a filled circular radar grid" >
            <RadarGrid shape=RadarGridShape::Circle show_labels=false fill="var(--chart-1)" fill_opacity=0.14 />
            <RadarLabels />
            <RadarArea index=0 show_points=false />
            <ChartTooltip />
        </RadarChart>
    }
}
// </radar-circle-filled>

// <radar-polygon-filled>
fn radar_polygon_filled() -> impl IntoView {
    let metrics = ["Pace", "Power", "Range", "Control", "Grip", "Comfort"];
    let first = metrics.into_iter().zip([76.0, 64.0, 82.0, 70.0, 58.0, 84.0]).collect::<Vec<_>>();
    let second = metrics.into_iter().zip([61.0, 85.0, 67.0, 75.0, 83.0, 68.0]).collect::<Vec<_>>();
    let profiles = vec![RadarSeries::new("Cedar", &first), RadarSeries::new("Quartz", &second)];
    view! {
        <RadarChart data=profiles metrics=metrics.to_vec() class="mx-auto max-w-md" aria_label="Cedar over a filled polygon grid" >
            <RadarGrid show_labels=false fill="var(--chart-1)" fill_opacity=0.14 />
            <RadarLabels />
            <RadarArea index=0 show_points=false />
            <ChartTooltip />
        </RadarChart>
    }
}
// </radar-polygon-filled>


// <radar-default>
fn radar_default() -> impl IntoView {
    let data = vec![
        RadarSeries::new("Spring launch", &[("Reach", 82.0), ("Clicks", 64.0), ("Sign-ups", 71.0), ("Retention", 48.0), ("Revenue", 59.0), ("Referrals", 36.0)]),
        RadarSeries::new("Summer sale", &[("Reach", 58.0), ("Clicks", 79.0), ("Sign-ups", 52.0), ("Retention", 67.0), ("Revenue", 84.0), ("Referrals", 61.0)]),
    ];
    view! {
        <Card class="w-full max-w-md">
            <CardHeader>
                <CardTitle>"Radar Chart"</CardTitle>
                <CardDescription>"Two campaigns, six measures"</CardDescription>
            </CardHeader>
            <CardContent>
                <RadarChart data=data metrics=vec!["Reach", "Clicks", "Sign-ups", "Retention", "Revenue", "Referrals"] class="mx-auto max-w-80" aria_label="Two campaigns compared on six measures">
                    <RadarGrid />
                    <RadarAxis />
                    <RadarLabels />
                    <RadarArea index=0 />
                    <RadarArea index=1 color="var(--chart-3)" />
                    <ChartTooltip />
                </RadarChart>
            </CardContent>
        </Card>
    }
}
// </radar-default>

// <radar-hover>
fn radar_hover() -> impl IntoView {
    let data = vec![
        RadarSeries::new("Spring launch", &[("Reach", 82.0), ("Clicks", 64.0), ("Sign-ups", 71.0), ("Retention", 48.0), ("Revenue", 59.0), ("Referrals", 36.0)]),
        RadarSeries::new("Summer sale", &[("Reach", 58.0), ("Clicks", 79.0), ("Sign-ups", 52.0), ("Retention", 67.0), ("Revenue", 84.0), ("Referrals", 61.0)]),
    ];
    let hovered = RwSignal::new(None::<usize>);
    view! {
        <div class="flex w-full max-w-md flex-col items-center gap-2 rounded-xl border border-border p-5">
            <RadarChart data=data metrics=vec!["Reach", "Clicks", "Sign-ups", "Retention", "Revenue", "Referrals"] hovered_index=hovered class="max-w-80" aria_label="Two campaigns compared on six measures">
                <RadarGrid show_labels=false />
                <RadarAxis />
                <RadarLabels interactive=true />
                <RadarArea index=0 show_glow=true />
                <RadarArea index=1 color="var(--chart-3)" show_glow=true />
            </RadarChart>
            <p class="text-sm text-muted-foreground">{move || match hovered.get() {
                Some(0) => "Spring launch",
                Some(_) => "Summer sale",
                None => "Hover a shape",
            }}</p>
        </div>
    }
}
// </radar-hover>

// <radar-minimal>
fn radar_minimal() -> impl IntoView {
    let data = vec![
        RadarSeries::new("Model S", &[("Speed", 82.0), ("Reliability", 74.0), ("Price", 46.0), ("Support", 68.0), ("Design", 90.0), ("Battery", 58.0)]),
    ];
    view! {
        <RadarChart data=data metrics=vec!["Speed", "Reliability", "Price", "Support", "Design", "Battery"] animation_duration=0.0 class="mx-auto max-w-80" aria_label="One product profile with no grid">
            <RadarLabels />
            <RadarArea index=0 show_points=false />
        </RadarChart>
    }
}
// </radar-minimal>

// <radar-hover-legend>
fn radar_hover_legend() -> impl IntoView {
    let data = vec![
        RadarSeries::new("Spring launch", &[("Reach", 82.0), ("Clicks", 64.0), ("Sign-ups", 71.0), ("Retention", 48.0), ("Revenue", 59.0), ("Referrals", 36.0)]),
        RadarSeries::new("Summer sale", &[("Reach", 58.0), ("Clicks", 79.0), ("Sign-ups", 52.0), ("Retention", 67.0), ("Revenue", 84.0), ("Referrals", 61.0)]),
    ];
    view! {
        <ChartLegendHoverProvider>
            <div class="flex w-full max-w-md flex-col items-center gap-3 rounded-xl border border-border p-5">
                <RadarChart data=data.clone() metrics=vec!["Reach", "Clicks", "Sign-ups", "Retention", "Revenue", "Referrals"] class="max-w-80" aria_label="Two campaigns compared on six measures">
                    <RadarGrid />
                    <RadarAxis />
                    <RadarLabels />
                    <RadarArea index=0 />
                    <RadarArea index=1 color="var(--chart-3)" />
                </RadarChart>
                <ChartLegend
                    items=data.iter().enumerate().map(|(i, series)| (series.label.clone(), if i == 0 { palette(0) } else { "var(--chart-3)".to_string() })).collect()
                    values=data.iter().map(|series| format!("avg {:.0}", series.values.iter().map(|value| value.1).sum::<f64>() / series.values.len() as f64)).collect()
                />
            </div>
        </ChartLegendHoverProvider>
    }
}
// </radar-hover-legend>

// <radar-triangle>
fn radar_triangle() -> impl IntoView {
    let data = vec![
        RadarSeries::new("Starter", &[("Uptime", 72.0), ("Speed", 58.0), ("Support", 44.0)]),
        RadarSeries::new("Business", &[("Uptime", 94.0), ("Speed", 81.0), ("Support", 88.0)]),
    ];
    view! {
        <RadarChart data=data metrics=vec!["Uptime", "Speed", "Support"] class="mx-auto max-w-80" aria_label="Two hosting plans on three measures">
            <RadarGrid />
            <RadarAxis />
            <RadarLabels />
            <RadarArea index=0 />
            <RadarArea index=1 color="var(--chart-3)" />
            <ChartTooltip />
        </RadarChart>
    }
}
// </radar-triangle>

// <radar-fill-only>
fn radar_fill_only() -> impl IntoView {
    let data = vec![
        RadarSeries::new("Model S", &[("Speed", 82.0), ("Reliability", 74.0), ("Price", 46.0), ("Support", 68.0), ("Design", 90.0), ("Battery", 58.0)]),
        RadarSeries::new("Model X", &[("Speed", 61.0), ("Reliability", 88.0), ("Price", 72.0), ("Support", 54.0), ("Design", 66.0), ("Battery", 84.0)]),
    ];
    view! {
        <RadarChart data=data metrics=vec!["Speed", "Reliability", "Price", "Support", "Design", "Battery"] class="mx-auto max-w-80" aria_label="Two products as filled shapes">
            <RadarGrid show_labels=false />
            <RadarLabels />
            <RadarArea index=0 show_points=false show_stroke=false />
            <RadarArea index=1 color="var(--chart-3)" show_points=false show_stroke=false />
        </RadarChart>
    }
}
// </radar-fill-only>

// <radar-single>
fn radar_single() -> impl IntoView {
    let data = vec![
        RadarSeries::new("Model S", &[("Speed", 95.0), ("Reliability", 42.0), ("Price", 30.0), ("Support", 76.0), ("Design", 88.0), ("Battery", 36.0)]),
    ];
    view! {
        <RadarChart data=data metrics=vec!["Speed", "Reliability", "Price", "Support", "Design", "Battery"] class="mx-auto max-w-80" aria_label="One lopsided product profile">
            <RadarGrid />
            <RadarAxis />
            <RadarLabels />
            <RadarArea index=0 show_points=false />
            <ChartTooltip />
        </RadarChart>
    }
}
// </radar-single>

// <radar-levels>
fn radar_levels() -> impl IntoView {
    let data = vec![
        RadarSeries::new("Model S", &[("Speed", 82.0), ("Reliability", 74.0), ("Price", 46.0), ("Support", 68.0), ("Design", 90.0), ("Battery", 58.0)]),
    ];
    view! {
        <RadarChart data=data metrics=vec!["Speed", "Reliability", "Price", "Support", "Design", "Battery"] levels=3 class="mx-auto max-w-80" aria_label="One product profile over three grid rings">
            <RadarGrid show_labels=false />
            <RadarLabels />
            <RadarArea index=0 show_points=false />
        </RadarChart>
    }
}
// </radar-levels>

// <radar-grid-only>
fn radar_grid_only() -> impl IntoView {
    let data = vec![
        RadarSeries::new("Standard", &[("Response", 62.0), ("Resolution", 71.0), ("Satisfaction", 68.0)]),
        RadarSeries::new("Priority", &[("Response", 91.0), ("Resolution", 84.0), ("Satisfaction", 93.0)]),
    ];
    view! {
        <RadarChart data=data metrics=vec!["Response", "Resolution", "Satisfaction"] class="mx-auto max-w-80" aria_label="Two support tiers on three measures, without spokes">
            <RadarGrid />
            <RadarLabels />
            <RadarArea index=0 />
            <RadarArea index=1 color="var(--chart-3)" />
            <ChartTooltip />
        </RadarChart>
    }
}
// </radar-grid-only>
