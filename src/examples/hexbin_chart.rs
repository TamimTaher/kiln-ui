//! Examples of Hexbin Chart: one function each, between its markers.

use crate::site::Gallery;
use crate::ui::button::{Button, Size, Variant};
use crate::ui::card::{Card, CardAction, CardContent, CardDescription, CardHeader, CardTitle};
use crate::ui::charts::{Row, Status};
use crate::ui::hexbin_chart::{HexbinCells, HexbinChart, HexbinGrid, HexbinLegend, HexbinTooltip, HexbinXAxis, HexbinYAxis, Reduce};
use leptos::prelude::*;

pub const GALLERY: Gallery = Gallery {
    slug: "hexbin-chart",
    title: "Hexbin Chart",
    summary: "Dense x/y data counted into hexagons: by count, by sum or mean of a field, with a tooltip of your own and a loading state.",
    examples: &[
        ("hexbin-default", "Hexbin Chart", "Hexbin chart", "Sessions binned by two measures and shaded by how many fall in each hexagon, with a legend."),
        ("hexbin-average", "Hexbin Chart with Averages", "Hexbin chart", "Each hexagon shaded by the sum or the mean of a field rather than its count."),
        ("hexbin-custom-tooltip", "Hexbin Chart with a Custom Tooltip", "Hexbin chart", "A tooltip that says what a bin holds in your own words."),
        ("hexbin-loading", "Hexbin Chart Loading State", "Hexbin chart", "Skeleton hexagons until the data arrives."),
    ],
    source: include_str!("hexbin_chart.rs"),
    render,
};

fn render(slug: &str) -> AnyView {
    match slug {
        "hexbin-default" => hexbin_default().into_any(),
        "hexbin-average" => hexbin_average().into_any(),
        "hexbin-custom-tooltip" => hexbin_custom_tooltip().into_any(),
        "hexbin-loading" => hexbin_loading().into_any(),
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

// <hexbin-default>
fn hexbin_default() -> impl IntoView {
    // bell(seed, count, middle, spread) is this page's sample data: bell-shaped values, the same every time.
    let rows: Vec<Row> = bell(61, 900, 14.0, 6.0)
        .into_iter()
        .zip(bell(62, 900, 0.0, 2.2))
        .map(|(minutes, wobble)| Row::named("", &[("minutes", minutes.max(0.5)), ("pages", (2.0 + minutes.max(0.5) * 0.45 + wobble).max(1.0)), ("spend", (minutes.max(0.5) * 1.8 + wobble * 6.0).max(0.0))]))
        .collect();
    view! {
        <Card class="w-full max-w-2xl">
            <CardHeader>
                <CardTitle>"Hexbin Chart"</CardTitle>
                <CardDescription>"900 sessions: minutes against pages viewed"</CardDescription>
            </CardHeader>
            <CardContent>
                <HexbinChart data=rows x_data_key="minutes" y_data_key="pages" aria_label="Session length against pages viewed, for 900 sessions">
                    <HexbinGrid horizontal=true />
                    <HexbinCells />
                    <HexbinXAxis label="Minutes" />
                    <HexbinYAxis label="Pages" />
                    <HexbinTooltip value_label="Sessions" />
                    <HexbinLegend title="Sessions" />
                </HexbinChart>
            </CardContent>
        </Card>
    }
}
// </hexbin-default>

// <hexbin-average>
fn hexbin_average() -> impl IntoView {
    // bell(seed, count, middle, spread) is this page's sample data: bell-shaped values, the same every time.
    let rows: Vec<Row> = bell(61, 900, 14.0, 6.0)
        .into_iter()
        .zip(bell(62, 900, 0.0, 2.2))
        .map(|(minutes, wobble)| Row::named("", &[("minutes", minutes.max(0.5)), ("pages", (2.0 + minutes.max(0.5) * 0.45 + wobble).max(1.0)), ("spend", (minutes.max(0.5) * 1.8 + wobble * 6.0).max(0.0))]))
        .collect();
    view! {
        <Card class="w-full max-w-2xl">
            <CardHeader>
                <CardTitle>"Average spend"</CardTitle>
                <CardDescription>"Dollars per session, by where the session falls"</CardDescription>
            </CardHeader>
            <CardContent>
                <HexbinChart data=rows x_data_key="minutes" y_data_key="pages" aria_label="Average spend per session by session length and pages viewed">
                    <HexbinGrid horizontal=true />
                    <HexbinCells value_data_key="spend" reduce=Reduce::Mean />
                    <HexbinXAxis label="Minutes" />
                    <HexbinYAxis label="Pages" />
                    <HexbinTooltip value_label="Average spend" format_value=|value| format!("${value:.0}") />
                    <HexbinLegend title="Average spend" />
                </HexbinChart>
            </CardContent>
        </Card>
    }
}
// </hexbin-average>

// <hexbin-custom-tooltip>
fn hexbin_custom_tooltip() -> impl IntoView {
    // bell(seed, count, middle, spread) is this page's sample data: bell-shaped values, the same every time.
    let rows: Vec<Row> = bell(61, 900, 14.0, 6.0)
        .into_iter()
        .zip(bell(62, 900, 0.0, 2.2))
        .map(|(minutes, wobble)| Row::named("", &[("minutes", minutes.max(0.5)), ("pages", (2.0 + minutes.max(0.5) * 0.45 + wobble).max(1.0)), ("spend", (minutes.max(0.5) * 1.8 + wobble * 6.0).max(0.0))]))
        .collect();
    view! {
        <Card class="w-full max-w-2xl">
            <CardHeader>
                <CardTitle>"Sessions"</CardTitle>
                <CardDescription>"Three warm steps, and a renamed row"</CardDescription>
            </CardHeader>
            <CardContent>
                <HexbinChart data=rows x_data_key="minutes" y_data_key="pages" aria_label="Session length against pages viewed, in three steps">
                    <HexbinCells colors=vec!["oklch(0.9 0.08 85)", "oklch(0.78 0.16 60)", "oklch(0.62 0.21 30)"] gap=3.0 />
                    <HexbinXAxis />
                    <HexbinYAxis />
                    <HexbinTooltip value_label="Visits in this bin" />
                    <HexbinLegend title="Visits" />
                </HexbinChart>
            </CardContent>
        </Card>
    }
}
// </hexbin-custom-tooltip>

// <hexbin-loading>
fn hexbin_loading() -> impl IntoView {
    let status = RwSignal::new(Status::Loading);
    // bell(seed, count, middle, spread) is this page's sample data: bell-shaped values, the same every time.
    let rows: Vec<Row> = bell(61, 900, 14.0, 6.0)
        .into_iter()
        .zip(bell(62, 900, 0.0, 2.2))
        .map(|(minutes, wobble)| Row::named("", &[("minutes", minutes.max(0.5)), ("pages", (2.0 + minutes.max(0.5) * 0.45 + wobble).max(1.0)), ("spend", (minutes.max(0.5) * 1.8 + wobble * 6.0).max(0.0))]))
        .collect();
    view! {
        <Card class="w-full max-w-2xl">
            <CardHeader>
                <CardTitle>"Sessions"</CardTitle>
                <CardDescription>"Toggle the status"</CardDescription>
                <CardAction>
                    <Button variant=Variant::Outline size=Size::Sm on:click=move |_| status.update(|now| *now = if *now == Status::Loading { Status::Ready } else { Status::Loading })>
                        {move || if status.get() == Status::Loading { "Show data" } else { "Show loading" }}
                    </Button>
                </CardAction>
            </CardHeader>
            <CardContent>
                <HexbinChart data=rows x_data_key="minutes" y_data_key="pages" status=status loading_label="Loading" aria_label="Session length against pages viewed">
                    <HexbinCells />
                    <HexbinXAxis />
                    <HexbinYAxis />
                </HexbinChart>
            </CardContent>
        </Card>
    }
}
// </hexbin-loading>
