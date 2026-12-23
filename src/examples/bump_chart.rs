//! Examples of Bump Chart: one function each, between its markers.

use crate::site::Gallery;
use crate::ui::bar_chart::BarXAxis;
use crate::ui::bump_chart::{Bump, BumpChart, BumpYAxis, RankBy};
use crate::ui::button::{Button, Size, Variant};
use crate::ui::card::{Card, CardAction, CardContent, CardDescription, CardHeader, CardTitle};
use crate::ui::charts::{ChartTooltip, Grid, Row, Status};
use leptos::prelude::*;

pub const GALLERY: Gallery = Gallery {
    slug: "bump-chart",
    title: "Bump Chart",
    summary: "Rankings over time: names at the line ends or a legend, ranked largest or smallest first, and a loading state.",
    examples: &[
        ("bump-default", "Bump Chart", "Bump chart", "Five series ranked each year, with their names at the ends of the lines."),
        ("bump-ascending", "Bump Chart Ranked Lowest First", "Bump chart", "Here the smallest value ranks first: for times, costs and error rates."),
        ("bump-loading", "Bump Chart Loading State", "Bump chart", "A label over skeleton lines until the rankings draw in."),
    ],
    source: include_str!("bump_chart.rs"),
    render,
};

fn render(slug: &str) -> AnyView {
    match slug {
        "bump-default" => bump_default().into_any(),
        "bump-ascending" => bump_ascending().into_any(),
        "bump-loading" => bump_loading().into_any(),
        _ => ().into_any(),
    }
}

// <bump-default>
fn bump_default() -> impl IntoView {
    let rows = Row::categories(&["2021", "2022", "2023", "2024", "2025", "2026"], &[
        ("python", &[28.0, 29.5, 31.0, 30.2, 33.0, 34.5]),
        ("typescript", &[18.0, 21.0, 24.5, 29.0, 31.5, 36.0]),
        ("java", &[30.0, 28.0, 26.0, 24.0, 22.5, 21.0]),
        ("go", &[9.0, 11.0, 12.5, 14.0, 17.0, 18.5]),
        ("rust", &[4.0, 6.0, 9.0, 13.0, 17.5, 22.0]),
    ]);
    view! {
        <Card class="w-full max-w-2xl">
            <CardHeader>
                <CardTitle>"Bump Chart"</CardTitle>
                <CardDescription>"Languages ranked by share of new repositories"</CardDescription>
            </CardHeader>
            <CardContent>
                <BumpChart data=rows aria_label="Languages ranked by share of new repositories, 2021 to 2026">
                    <Grid vertical=true />
                    <Bump data_key="python" label="Python" />
                    <Bump data_key="typescript" label="TypeScript" />
                    <Bump data_key="java" label="Java" />
                    <Bump data_key="go" label="Go" />
                    <Bump data_key="rust" label="Rust" />
                    <BarXAxis />
                    <BumpYAxis />
                    <ChartTooltip format_value=|value| format!("{value:.1}%") />
                </BumpChart>
            </CardContent>
        </Card>
    }
}
// </bump-default>

// <bump-ascending>
fn bump_ascending() -> impl IntoView {
    let rows = Row::categories(&["Jul", "Aug", "Sep", "Oct", "Nov"], &[
        ("north", &[182.0, 176.0, 168.0, 171.0, 150.0]),
        ("acme", &[164.0, 170.0, 174.0, 158.0, 161.0]),
        ("globex", &[210.0, 188.0, 162.0, 166.0, 172.0]),
        ("initech", &[195.0, 199.0, 190.0, 204.0, 187.0]),
    ]);
    view! {
        <Card class="w-full max-w-2xl">
            <CardHeader>
                <CardTitle>"Fastest API"</CardTitle>
                <CardDescription>"Median response time, lower is better"</CardDescription>
            </CardHeader>
            <CardContent>
                <BumpChart data=rows rank_by=RankBy::Ascending aria_label="Providers ranked by median response time, fastest first">
                    <Grid vertical=true />
                    <Bump data_key="north" label="Northwind" />
                    <Bump data_key="acme" label="Acme" />
                    <Bump data_key="globex" label="Globex" />
                    <Bump data_key="initech" label="Initech" />
                    <BarXAxis />
                    <BumpYAxis />
                    <ChartTooltip format_value=|value| format!("{value:.0} ms") />
                </BumpChart>
            </CardContent>
        </Card>
    }
}
// </bump-ascending>

// <bump-loading>
fn bump_loading() -> impl IntoView {
    let status = RwSignal::new(Status::Loading);
    let rows = Row::categories(&["2021", "2022", "2023", "2024", "2025", "2026"], &[
        ("python", &[28.0, 29.5, 31.0, 30.2, 33.0, 34.5]),
        ("typescript", &[18.0, 21.0, 24.5, 29.0, 31.5, 36.0]),
        ("java", &[30.0, 28.0, 26.0, 24.0, 22.5, 21.0]),
        ("go", &[9.0, 11.0, 12.5, 14.0, 17.0, 18.5]),
        ("rust", &[4.0, 6.0, 9.0, 13.0, 17.5, 22.0]),
    ]);
    view! {
        <Card class="w-full max-w-2xl">
            <CardHeader>
                <CardTitle>"Language rankings"</CardTitle>
                <CardDescription>"Toggle the status"</CardDescription>
                <CardAction>
                    <Button variant=Variant::Outline size=Size::Sm on:click=move |_| status.update(|now| *now = if *now == Status::Loading { Status::Ready } else { Status::Loading })>
                        {move || if status.get() == Status::Loading { "Show data" } else { "Show loading" }}
                    </Button>
                </CardAction>
            </CardHeader>
            <CardContent>
                <BumpChart data=rows status=status loading_label="Loading" aria_label="Language rankings by year">
                    <Grid vertical=true />
                    <Bump data_key="python" label="Python" />
                    <Bump data_key="typescript" label="TypeScript" />
                    <Bump data_key="java" label="Java" />
                    <Bump data_key="go" label="Go" />
                    <Bump data_key="rust" label="Rust" />
                    <BarXAxis />
                    <BumpYAxis />
                </BumpChart>
            </CardContent>
        </Card>
    }
}
// </bump-loading>
