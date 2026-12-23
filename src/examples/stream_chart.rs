//! Examples of Stream Chart: one function each, between its markers.

use crate::site::Gallery;
use crate::ui::button::{Button, Size, Variant};
use crate::ui::card::{Card, CardAction, CardContent, CardDescription, CardHeader, CardTitle};
use crate::ui::charts::{ChartTooltip, Curve, DAY, Grid, Row, Status, XAxis, YAxis, date};
use crate::ui::stream_chart::{Stream, StreamChart, StreamLabels, StreamOffset, StreamOrder};
use leptos::prelude::*;

pub const GALLERY: Gallery = Gallery {
    slug: "stream-chart",
    title: "Stream Chart",
    summary: "How a mix shifts over time: layers around a moving baseline or as shares of 100%, and a loading state.",
    examples: &[
        ("stream-default", "Stream Chart", "Stream chart", "Genres over time around a moving baseline, each named where its layer is thickest."),
        ("stream-expand", "Normalized Stream Chart", "Stream chart", "The same layers on other baselines, including one where every week fills to 100%."),
        ("stream-loading", "Stream Chart Loading State", "Stream chart", "Muted bands hold the space while loading."),
    ],
    source: include_str!("stream_chart.rs"),
    render,
};

fn render(slug: &str) -> AnyView {
    match slug {
        "stream-default" => stream_default().into_any(),
        "stream-expand" => stream_expand().into_any(),
        "stream-loading" => stream_loading().into_any(),
        _ => ().into_any(),
    }
}

// <stream-default>
fn stream_default() -> impl IntoView {
    let rows: Vec<Row> = (0..36)
        .map(|week| {
            let t = week as f64;
            let wave = |phase: f64, size: f64, pace: f64| (size * (1.0 + (t / pace + phase).sin()) + 4.0).round();
            Row::at(date(2026, 1, 5) + t * 7.0 * DAY, &[("pop", wave(0.0, 22.0, 5.0)), ("hip_hop", wave(1.4, 18.0, 4.0)), ("rock", wave(2.6, 12.0, 6.5)), ("electronic", wave(4.0, 15.0, 3.6)), ("jazz", wave(5.1, 6.0, 7.0))])
        })
        .collect();
    view! {
        <Card class="w-full max-w-2xl">
            <CardHeader>
                <CardTitle>"Stream Chart"</CardTitle>
                <CardDescription>"Hours listened by genre, week by week"</CardDescription>
            </CardHeader>
            <CardContent>
                <StreamChart data=rows aria_label="Hours listened by genre, week by week">
                    <Grid vertical=true />
                    <Stream data_key="pop" label="Pop" />
                    <Stream data_key="hip_hop" label="Hip-hop" />
                    <Stream data_key="rock" label="Rock" />
                    <Stream data_key="electronic" label="Electronic" />
                    <Stream data_key="jazz" label="Jazz" />
                    <StreamLabels />
                    <XAxis />
                    <ChartTooltip />
                </StreamChart>
            </CardContent>
        </Card>
    }
}
// </stream-default>

// <stream-expand>
fn stream_expand() -> impl IntoView {
    let rows = Signal::stored((0..36)
        .map(|week| {
            let t = week as f64;
            let wave = |phase: f64, size: f64, pace: f64| (size * (1.0 + (t / pace + phase).sin()) + 4.0).round();
            Row::at(date(2026, 1, 5) + t * 7.0 * DAY, &[("pop", wave(0.0, 22.0, 5.0)), ("hip_hop", wave(1.4, 18.0, 4.0)), ("rock", wave(2.6, 12.0, 6.5)), ("electronic", wave(4.0, 15.0, 3.6)), ("jazz", wave(5.1, 6.0, 7.0))])
        })
        .collect::<Vec<Row>>());
    view! {
        <div class="grid w-full max-w-3xl gap-4 sm:grid-cols-2">
            <div class="rounded-xl border border-border p-4">
                <p class="mb-2 text-sm font-medium">"Expand: shares of 100%"</p>
                <StreamChart data=rows offset=StreamOffset::Expand order=StreamOrder::None curve=Curve::Monotone aria_label="Share of listening by genre">
                    <Grid horizontal=true />
                    <Stream data_key="pop" label="Pop" />
                    <Stream data_key="hip_hop" label="Hip-hop" />
                    <Stream data_key="rock" label="Rock" />
                    <Stream data_key="electronic" label="Electronic" />
                    <Stream data_key="jazz" label="Jazz" />
                    <XAxis num_ticks=3 />
                    <YAxis format_value=|share| format!("{:.0}%", share * 100.0) />
                    <ChartTooltip />
                </StreamChart>
            </div>
            <div class="rounded-xl border border-border p-4">
                <p class="mb-2 text-sm font-medium">"Silhouette: centered on zero"</p>
                <StreamChart data=rows offset=StreamOffset::Silhouette aria_label="Hours listened by genre, centered">
                    <Stream data_key="pop" label="Pop" />
                    <Stream data_key="hip_hop" label="Hip-hop" />
                    <Stream data_key="rock" label="Rock" />
                    <Stream data_key="electronic" label="Electronic" />
                    <Stream data_key="jazz" label="Jazz" />
                    <XAxis num_ticks=3 />
                    <ChartTooltip />
                </StreamChart>
            </div>
        </div>
    }
}
// </stream-expand>

// <stream-loading>
fn stream_loading() -> impl IntoView {
    let status = RwSignal::new(Status::Loading);
    let rows: Vec<Row> = (0..36)
        .map(|week| {
            let t = week as f64;
            let wave = |phase: f64, size: f64, pace: f64| (size * (1.0 + (t / pace + phase).sin()) + 4.0).round();
            Row::at(date(2026, 1, 5) + t * 7.0 * DAY, &[("pop", wave(0.0, 22.0, 5.0)), ("hip_hop", wave(1.4, 18.0, 4.0)), ("rock", wave(2.6, 12.0, 6.5)), ("electronic", wave(4.0, 15.0, 3.6)), ("jazz", wave(5.1, 6.0, 7.0))])
        })
        .collect();
    view! {
        <Card class="w-full max-w-2xl">
            <CardHeader>
                <CardTitle>"Hours listened"</CardTitle>
                <CardDescription>"Toggle the status"</CardDescription>
                <CardAction>
                    <Button variant=Variant::Outline size=Size::Sm on:click=move |_| status.update(|now| *now = if *now == Status::Loading { Status::Ready } else { Status::Loading })>
                        {move || if status.get() == Status::Loading { "Show data" } else { "Show loading" }}
                    </Button>
                </CardAction>
            </CardHeader>
            <CardContent>
                <StreamChart data=rows status=status loading_label="Loading" aria_label="Hours listened by genre">
                    <Stream data_key="pop" label="Pop" />
                    <Stream data_key="hip_hop" label="Hip-hop" />
                    <Stream data_key="rock" label="Rock" />
                    <Stream data_key="electronic" label="Electronic" />
                    <Stream data_key="jazz" label="Jazz" />
                    <XAxis />
                </StreamChart>
            </CardContent>
        </Card>
    }
}
// </stream-loading>
