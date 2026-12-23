//! Examples of Diverging Bar Chart: one function each, between its markers.

use crate::site::Gallery;
use crate::ui::button::{Button, Size, Variant};
use crate::ui::card::{Card, CardAction, CardContent, CardDescription, CardHeader, CardTitle};
use crate::ui::chart_frame::{ChartLegend, ChartLegendHoverProvider};
use crate::ui::charts::{ChartTooltip, Grid, Row, Status, XAxis, YAxis};
use crate::ui::diverging_chart::{DivergingBarChart, DivergingLabels, DivergingSegment};
use leptos::prelude::*;

pub const GALLERY: Gallery = Gallery {
    slug: "diverging-chart",
    title: "Diverging Bar Chart",
    summary: "Survey answers either side of a center line: with a neutral split across it, with a legend, and a loading state.",
    examples: &[
        ("diverging-default", "Diverging Bar Chart", "Diverging bar chart", "Five-point answers per statement, the neutral answer split across the center line."),
        ("diverging-legend", "Diverging Bars with a Legend", "Diverging bar chart", "A legend that names the answers and lights the hovered one in every row."),
        ("diverging-loading", "Diverging Bar Chart Loading State", "Diverging bar chart", "Muted bars either side of the center line while loading."),
    ],
    source: include_str!("diverging_chart.rs"),
    render,
};

fn render(slug: &str) -> AnyView {
    match slug {
        "diverging-default" => diverging_default().into_any(),
        "diverging-legend" => diverging_legend().into_any(),
        "diverging-loading" => diverging_loading().into_any(),
        _ => ().into_any(),
    }
}

// <diverging-default>
fn diverging_default() -> impl IntoView {
    let rows = Row::categories(&["Easy to set up", "Good documentation", "Fast enough", "Fair pricing", "Would recommend"], &[
        ("strongly_disagree", &[14.0, 22.0, 9.0, 41.0, 12.0]),
        ("disagree", &[31.0, 48.0, 27.0, 66.0, 24.0]),
        ("neutral", &[52.0, 61.0, 44.0, 58.0, 39.0]),
        ("agree", &[128.0, 104.0, 141.0, 88.0, 133.0]),
        ("strongly_agree", &[75.0, 65.0, 79.0, 47.0, 92.0]),
    ]);
    view! {
        <Card class="w-full max-w-2xl">
            <CardHeader>
                <CardTitle>"Diverging Bar Chart"</CardTitle>
                <CardDescription>"300 customers, five statements"</CardDescription>
            </CardHeader>
            <CardContent>
                <DivergingBarChart data=rows center="neutral" aria_label="Survey answers by statement, from strongly disagree to strongly agree">
                    <Grid vertical=true />
                    <DivergingSegment data_key="strongly_disagree" label="Strongly disagree" fill="oklch(0.58 0.2 25)" />
                    <DivergingSegment data_key="disagree" label="Disagree" fill="oklch(0.74 0.12 30)" />
                    <DivergingSegment data_key="neutral" label="Neutral" fill="var(--muted-foreground)" />
                    <DivergingSegment data_key="agree" label="Agree" fill="var(--chart-1)" />
                    <DivergingSegment data_key="strongly_agree" label="Strongly agree" fill="var(--chart-3)" />
                    <DivergingLabels />
                    <XAxis format_value=|value| format!("{:.0}%", value.abs()) />
                    <YAxis width=132.0 />
                    <ChartTooltip />
                </DivergingBarChart>
            </CardContent>
        </Card>
    }
}
// </diverging-default>

// <diverging-legend>
fn diverging_legend() -> impl IntoView {
    let rows = Row::categories(&["Easy to set up", "Good documentation", "Fast enough", "Fair pricing", "Would recommend"], &[
        ("strongly_disagree", &[14.0, 22.0, 9.0, 41.0, 12.0]),
        ("disagree", &[31.0, 48.0, 27.0, 66.0, 24.0]),
        ("neutral", &[52.0, 61.0, 44.0, 58.0, 39.0]),
        ("agree", &[128.0, 104.0, 141.0, 88.0, 133.0]),
        ("strongly_agree", &[75.0, 65.0, 79.0, 47.0, 92.0]),
    ]);
    view! {
        <ChartLegendHoverProvider>
            <div class="w-full max-w-2xl rounded-xl border border-border p-4">
                <DivergingBarChart data=rows center="neutral" aria_label="Survey answers by statement">
                    <Grid vertical=true />
                <DivergingSegment data_key="strongly_disagree" label="Strongly disagree" fill="oklch(0.58 0.2 25)" />
                <DivergingSegment data_key="disagree" label="Disagree" fill="oklch(0.74 0.12 30)" />
                <DivergingSegment data_key="neutral" label="Neutral" fill="var(--muted-foreground)" />
                <DivergingSegment data_key="agree" label="Agree" fill="var(--chart-1)" />
                <DivergingSegment data_key="strongly_agree" label="Strongly agree" fill="var(--chart-3)" />
                    <XAxis format_value=|value| format!("{:.0}%", value.abs()) />
                    <YAxis width=132.0 />
                    <ChartTooltip />
                </DivergingBarChart>
                <ChartLegend class="mt-3" items=vec![
            ("Strongly disagree".to_string(), "oklch(0.58 0.2 25)".to_string()),
            ("Disagree".to_string(), "oklch(0.74 0.12 30)".to_string()),
            ("Neutral".to_string(), "var(--muted-foreground)".to_string()),
            ("Agree".to_string(), "var(--chart-1)".to_string()),
            ("Strongly agree".to_string(), "var(--chart-3)".to_string()),
        ] />
            </div>
        </ChartLegendHoverProvider>
    }
}
// </diverging-legend>

// <diverging-loading>
fn diverging_loading() -> impl IntoView {
    let status = RwSignal::new(Status::Loading);
    let rows = Row::categories(&["Easy to set up", "Good documentation", "Fast enough", "Fair pricing", "Would recommend"], &[
        ("strongly_disagree", &[14.0, 22.0, 9.0, 41.0, 12.0]),
        ("disagree", &[31.0, 48.0, 27.0, 66.0, 24.0]),
        ("neutral", &[52.0, 61.0, 44.0, 58.0, 39.0]),
        ("agree", &[128.0, 104.0, 141.0, 88.0, 133.0]),
        ("strongly_agree", &[75.0, 65.0, 79.0, 47.0, 92.0]),
    ]);
    view! {
        <Card class="w-full max-w-2xl">
            <CardHeader>
                <CardTitle>"Survey"</CardTitle>
                <CardDescription>"Toggle the status"</CardDescription>
                <CardAction>
                    <Button variant=Variant::Outline size=Size::Sm on:click=move |_| status.update(|now| *now = if *now == Status::Loading { Status::Ready } else { Status::Loading })>
                        {move || if status.get() == Status::Loading { "Show data" } else { "Show loading" }}
                    </Button>
                </CardAction>
            </CardHeader>
            <CardContent>
                <DivergingBarChart data=rows center="neutral" status=status loading_label="Loading" aria_label="Survey answers by statement">
                    <Grid vertical=true />
                    <DivergingSegment data_key="strongly_disagree" label="Strongly disagree" fill="oklch(0.58 0.2 25)" />
                    <DivergingSegment data_key="disagree" label="Disagree" fill="oklch(0.74 0.12 30)" />
                    <DivergingSegment data_key="neutral" label="Neutral" fill="var(--muted-foreground)" />
                    <DivergingSegment data_key="agree" label="Agree" fill="var(--chart-1)" />
                    <DivergingSegment data_key="strongly_agree" label="Strongly agree" fill="var(--chart-3)" />
                    <XAxis format_value=|value| format!("{:.0}%", value.abs()) />
                    <YAxis width=132.0 />
                </DivergingBarChart>
            </CardContent>
        </Card>
    }
}
// </diverging-loading>
