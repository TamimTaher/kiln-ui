//! Examples of Funnel Chart: one function each, between its markers.

use crate::site::Gallery;
use crate::ui::card::{Card, CardContent, CardDescription, CardHeader, CardTitle};
use crate::ui::chart_frame::{ChartLegend, ChartLegendHoverProvider, Datum};
use crate::ui::chart_layers::ChartPattern;
use crate::ui::funnel_chart::{Edges, FunnelChart, FunnelLabelAlign, FunnelOrientation, LabelLayout};
use leptos::prelude::*;

pub const GALLERY: Gallery = Gallery {
    slug: "funnel-chart",
    title: "Funnel Chart",
    summary: "Where a pipeline loses people, stage by stage: horizontal and vertical, curved and straight, with colors, gradients, patterns, a grid, a legend and a hover readout.",
    examples: &[
        ("funnel-default", "Funnel Chart", "Funnel chart", "A five-stage pipeline with halo rings and short values such as 12.4k."),
        ("funnel-vertical", "Vertical Funnel Chart", "Funnel chart", "A funnel from top to bottom with straight edges."),
        ("funnel-colors", "Funnel Chart with Custom Colors", "Funnel chart", "A color of its own on the last stage and a gradient on the first."),
        ("funnel-pattern", "Funnel Chart with a Pattern", "Funnel chart", "Each stage hatched in a theme color, from patterns defined inside the chart."),
        ("funnel-interactive", "Interactive Funnel Chart", "Funnel chart", "The hovered stage is read out below the chart, with its drop-off from the stage before."),
        ("funnel-legend", "Funnel Chart with Legend", "Funnel chart", "A legend of the stages and their values that highlights along with the funnel."),
        ("funnel-straight", "Funnel Chart with Straight Edges", "Funnel chart", "A trial-to-paid funnel joined by straight lines instead of curves."),
        ("funnel-gradient", "Funnel Chart with Gradients", "Funnel chart", "Every stage filled with a gradient from one theme color to the next."),
        ("funnel-grouped", "Funnel Chart with Grouped Labels", "Funnel chart", "Value, percentage and stage name together at the start of each segment."),
        ("funnel-grid", "Funnel Chart with Grid", "Funnel chart", "Alternating bands and a line at each gap, so every stage sits in its own column."),
        ("funnel-vertical-curved", "Vertical Curved Funnel Chart", "Funnel chart", "A newsletter funnel from top to bottom, with curved edges and its labels spread across each row."),
    ],
    source: include_str!("funnel_chart.rs"),
    render,
};

fn render(slug: &str) -> AnyView {
    match slug {
        "funnel-default" => funnel_default().into_any(),
        "funnel-vertical" => funnel_vertical().into_any(),
        "funnel-colors" => funnel_colors().into_any(),
        "funnel-pattern" => funnel_pattern().into_any(),
        "funnel-interactive" => funnel_interactive().into_any(),
        "funnel-legend" => funnel_legend().into_any(),
        "funnel-straight" => funnel_straight().into_any(),
        "funnel-gradient" => funnel_gradient().into_any(),
        "funnel-grouped" => funnel_grouped().into_any(),
        "funnel-grid" => funnel_grid().into_any(),
        "funnel-vertical-curved" => funnel_vertical_curved().into_any(),
        _ => ().into_any(),
    }
}

// <funnel-default>
fn funnel_default() -> impl IntoView {
    let data = vec![
        Datum::new("Visited", 12400.0).display("12.4k"),
        Datum::new("Signed up", 5300.0).display("5.3k"),
        Datum::new("Activated", 3100.0).display("3.1k"),
        Datum::new("Subscribed", 1240.0).display("1.2k"),
        Datum::new("Renewed", 870.0).display("870"),
    ];
    view! {
        <Card class="w-full max-w-2xl">
            <CardHeader>
                <CardTitle>"Funnel Chart"</CardTitle>
                <CardDescription>"From a visit to a renewal"</CardDescription>
            </CardHeader>
            <CardContent>
                <FunnelChart data=data aria_label="Funnel from visit to renewal" />
            </CardContent>
        </Card>
    }
}
// </funnel-default>

// <funnel-vertical>
fn funnel_vertical() -> impl IntoView {
    let data = vec![Datum::new("Applied", 840.0), Datum::new("Screened", 310.0), Datum::new("Interviewed", 96.0), Datum::new("Offered", 22.0), Datum::new("Hired", 17.0)];
    view! {
        <Card class="w-full max-w-md">
            <CardHeader>
                <CardTitle>"Hiring pipeline"</CardTitle>
                <CardDescription>"Top to bottom, straight edges"</CardDescription>
            </CardHeader>
            <CardContent>
                <FunnelChart data=data orientation=FunnelOrientation::Vertical edges=Edges::Straight color="var(--chart-2)" layers=2 aspect_ratio="4 / 5" class="mx-auto max-w-xs" aria_label="Hiring pipeline from applicants to hires" />
            </CardContent>
        </Card>
    }
}
// </funnel-vertical>

// <funnel-colors>
fn funnel_colors() -> impl IntoView {
    let data = vec![
        Datum::new("Visited", 12400.0).display("12.4k"),
        Datum::new("Signed up", 5300.0).display("5.3k"),
        Datum::new("Activated", 3100.0).display("3.1k"),
        Datum::new("Subscribed", 1240.0).display("1.2k"),
        Datum::new("Renewed", 870.0).display("870").color("var(--chart-5)"),
    ];
    view! {
        <Card class="w-full max-w-2xl">
            <CardHeader>
                <CardTitle>"Sign-up funnel"</CardTitle>
                <CardDescription>"A gradient on the first stage, a color of its own on the last"</CardDescription>
            </CardHeader>
            <CardContent>
                <FunnelChart data=data color="var(--chart-2)" gradients=vec![(0, vec!["var(--chart-4)", "var(--chart-2)"])] aria_label="Sign-up funnel with a gradient first stage" />
            </CardContent>
        </Card>
    }
}
// </funnel-colors>

// <funnel-pattern>
fn funnel_pattern() -> impl IntoView {
    let data = vec![Datum::new("Trial started", 2800.0).color("url(#funnel-pattern-1)"), Datum::new("Added a teammate", 1650.0).color("url(#funnel-pattern-2)"), Datum::new("Connected data", 1100.0).color("url(#funnel-pattern-3)"), Datum::new("Paid", 640.0).color("url(#funnel-pattern-4)")];
    view! {
        <FunnelChart data=data layers=1 aria_label="Trial to paid funnel, each stage hatched">
            <ChartPattern id="funnel-pattern-1".to_string() color="var(--chart-1)" background="color-mix(in oklab, var(--chart-1) 22%, transparent)".to_string() size=7.0 stroke_width=2.0 />
            <ChartPattern id="funnel-pattern-2".to_string() color="var(--chart-2)" background="color-mix(in oklab, var(--chart-2) 22%, transparent)".to_string() size=7.0 stroke_width=2.0 />
            <ChartPattern id="funnel-pattern-3".to_string() color="var(--chart-3)" background="color-mix(in oklab, var(--chart-3) 22%, transparent)".to_string() size=7.0 stroke_width=2.0 />
            <ChartPattern id="funnel-pattern-4".to_string() color="var(--chart-4)" background="color-mix(in oklab, var(--chart-4) 22%, transparent)".to_string() size=7.0 stroke_width=2.0 />
        </FunnelChart>
    }
}
// </funnel-pattern>

// <funnel-interactive>
fn funnel_interactive() -> impl IntoView {
    let data = vec![
        Datum::new("Visited", 12400.0).display("12.4k"),
        Datum::new("Signed up", 5300.0).display("5.3k"),
        Datum::new("Activated", 3100.0).display("3.1k"),
        Datum::new("Subscribed", 1240.0).display("1.2k"),
        Datum::new("Renewed", 870.0).display("870"),
    ];
    let hovered = RwSignal::new(None::<usize>);
    view! {
        <div class="w-full max-w-2xl rounded-xl border border-border p-5">
            <FunnelChart data=data.clone() hovered_index=hovered aria_label="Sign-up funnel; hover a stage for its drop-off" />
            <p class="mt-3 text-center text-sm text-muted-foreground">
                {move || match hovered.get() {
                    Some(i) if i > 0 => format!("{} lost {:.0}% of {}", data[i].label, (1.0 - data[i].value / data[i - 1].value) * 100.0, data[i - 1].label),
                    Some(_) => "Everyone starts here".to_string(),
                    None => "Hover a stage".to_string(),
                }}
            </p>
        </div>
    }
}
// </funnel-interactive>

// <funnel-legend>
fn funnel_legend() -> impl IntoView {
    let data = vec![
        Datum::new("Visited", 12400.0).display("12.4k"),
        Datum::new("Signed up", 5300.0).display("5.3k"),
        Datum::new("Activated", 3100.0).display("3.1k"),
        Datum::new("Subscribed", 1240.0).display("1.2k"),
        Datum::new("Renewed", 870.0).display("870"),
    ];
    view! {
        <ChartLegendHoverProvider>
            // The legend sits beside the funnel only where the box itself is wide enough.
            <div class="@container w-full max-w-3xl rounded-xl border border-border p-5">
                <div class="grid items-center gap-6 @xl:grid-cols-[1fr_12rem]">
                    <FunnelChart data=data.clone() show_labels=false aria_label="Sign-up funnel from visit to renewal" />
                    <ChartLegend vertical=true items=data.iter().enumerate().map(|(i, stage)| (stage.label.clone(), stage.paint(i))).collect() values=data.iter().map(|stage| format!("{:.0}%", stage.value / data[0].value * 100.0)).collect() />
                </div>
            </div>
        </ChartLegendHoverProvider>
    }
}
// </funnel-legend>

// <funnel-straight>
fn funnel_straight() -> impl IntoView {
    let data = vec![Datum::new("Trial started", 2800.0), Datum::new("Added a teammate", 1650.0), Datum::new("Connected data", 1100.0), Datum::new("Paid", 640.0)];
    view! {
        <FunnelChart data=data edges=Edges::Straight color="var(--chart-3)" layers=2 aria_label="Trial to paid funnel with straight edges" />
    }
}
// </funnel-straight>

// <funnel-gradient>
fn funnel_gradient() -> impl IntoView {
    let data = vec![Datum::new("Trial started", 2800.0), Datum::new("Added a teammate", 1650.0), Datum::new("Connected data", 1100.0), Datum::new("Paid", 640.0)];
    view! {
        <FunnelChart data=data layers=1 gradients=vec![
            (0, vec!["var(--chart-1)", "var(--chart-2)"]),
            (1, vec!["var(--chart-2)", "var(--chart-3)"]),
            (2, vec!["var(--chart-3)", "var(--chart-4)"]),
            (3, vec!["var(--chart-4)", "var(--chart-5)"]),
        ] aria_label="Trial to paid funnel, each stage a gradient" />
    }
}
// </funnel-gradient>

// <funnel-grouped>
fn funnel_grouped() -> impl IntoView {
    let data = vec![Datum::new("Cart", 4200.0), Datum::new("Shipping", 3400.0), Datum::new("Payment", 2900.0), Datum::new("Paid", 2500.0)];
    view! {
        <Card class="w-full max-w-2xl">
            <CardHeader>
                <CardTitle>"Checkout"</CardTitle>
                <CardDescription>"Everything inside the stages"</CardDescription>
            </CardHeader>
            <CardContent>
                <FunnelChart data=data label_layout=LabelLayout::Grouped label_align=FunnelLabelAlign::Start layers=1 format_percentage=|share| format!("{share:.1}%") aria_label="Checkout funnel with grouped labels" />
            </CardContent>
        </Card>
    }
}
// </funnel-grouped>

// <funnel-grid>
fn funnel_grid() -> impl IntoView {
    let data = vec![
        Datum::new("Visited", 12400.0).display("12.4k"),
        Datum::new("Signed up", 5300.0).display("5.3k"),
        Datum::new("Activated", 3100.0).display("3.1k"),
        Datum::new("Subscribed", 1240.0).display("1.2k"),
        Datum::new("Renewed", 870.0).display("870"),
    ];
    view! {
        <Card class="w-full max-w-2xl">
            <CardHeader>
                <CardTitle>"Sign-up funnel"</CardTitle>
                <CardDescription>"Bands and lines behind the stages"</CardDescription>
            </CardHeader>
            <CardContent>
                <FunnelChart data=data grid=true layers=2 aria_label="Sign-up funnel over a banded grid" />
            </CardContent>
        </Card>
    }
}
// </funnel-grid>

// <funnel-vertical-curved>
fn funnel_vertical_curved() -> impl IntoView {
    let data = vec![Datum::new("Delivered", 48000.0).display("48k"), Datum::new("Opened", 21600.0).display("21.6k"), Datum::new("Clicked", 6200.0).display("6.2k"), Datum::new("Subscribed", 940.0)];
    view! {
        <FunnelChart data=data orientation=FunnelOrientation::Vertical label_layout=LabelLayout::Spread color="var(--chart-4)" aspect_ratio="4 / 5" class="mx-auto max-w-xs" aria_label="Newsletter funnel from delivered to subscribed" />
    }
}
// </funnel-vertical-curved>
