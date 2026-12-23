//! Examples of Live Line Chart: one function each, between its markers.

use crate::site::Gallery;
use crate::ui::button::{Button, Size, Variant};
use crate::ui::card::{Card, CardAction, CardContent, CardDescription, CardHeader, CardTitle};
use crate::ui::chart_layers::{Background, PatternPreset, ReferenceArea};
use crate::ui::charts::{AxisSide, ChartTooltip, Grid, Margin, Status};
use crate::ui::live_line_chart::{LiveLine, LiveLineChart, LiveXAxis, LiveYAxis, Momentum, MomentumColors, detect_momentum, now_seconds};
use leptos::prelude::*;

pub const GALLERY: Gallery = Gallery {
    slug: "live-line-chart",
    title: "Live Line Chart",
    summary: "Streaming values on a plot that scrolls with the clock: momentum colors, pause, a right axis, patterned backgrounds, target bands and a loading state.",
    examples: &[
        ("live-line-default", "Live Line Chart", "Live line chart", "A value that ticks every second, with a pulsing dot on the newest sample and its value in a badge."),
        ("live-line-momentum", "Live Line Chart with Momentum Colors", "Live line chart", "The line, its fill and its dot change color as the value turns up, down or flat."),
        ("live-line-paused", "Live Line Chart with Pause", "Live line chart", "Pause the scroll to look closer while samples keep arriving. The window is twenty seconds, with room at the edge."),
        ("live-line-right-axis", "Live Line Chart with a Right Axis", "Live line chart", "A tight range that makes small moves visible, with the labels on the right."),
        ("live-line-background", "Live Line Chart with Patterned Background", "Live line chart", "Fading diagonal lines in place of the grid, behind the stream."),
        ("live-line-dots", "Live Line Chart with Dot Grid", "Live line chart", "A grid of dots that fades toward the plot's edges, in place of grid lines."),
        ("live-line-reference-band", "Live Line Chart with a Target Band", "Live line chart", "The price against a target band, marked with small triangles at its edges."),
        ("live-line-pattern-band", "Live Line Chart with a Hatched Band", "Live line chart", "Hatching fills the target band instead of a flat shade, behind the stream."),
        ("live-line-loading", "Live Line Chart Loading State", "Live line chart", "A skeleton holds the space until the stream connects, then the live chart takes over."),
    ],
    source: include_str!("live_line_chart.rs"),
    render,
};

fn render(slug: &str) -> AnyView {
    match slug {
        "live-line-default" => live_line_default().into_any(),
        "live-line-momentum" => live_line_momentum().into_any(),
        "live-line-paused" => live_line_paused().into_any(),
        "live-line-right-axis" => live_line_right_axis().into_any(),
        "live-line-background" => live_line_background().into_any(),
        "live-line-dots" => live_line_dots().into_any(),
        "live-line-reference-band" => live_line_reference_band().into_any(),
        "live-line-pattern-band" => live_line_pattern_band().into_any(),
        "live-line-loading" => live_line_loading().into_any(),
        _ => ().into_any(),
    }
}

/// The page's sample feed: a value that wanders around `base`, with forty
/// seconds of history and a new sample every second.
#[allow(dead_code)]
fn feed(base: f64, swing: f64) -> RwSignal<Vec<(f64, f64)>> {
    let value = move |time: f64| base + swing * ((time / 7.0).sin() + 0.5 * (time / 2.3).sin() + 0.25 * (time * 1.7).cos());
    let now = now_seconds().floor();
    let points = RwSignal::new((0..40).rev().map(|ago| (now - ago as f64, value(now - ago as f64))).collect::<Vec<_>>());
    let handle = set_interval_with_handle(
        move || {
            let time = now_seconds();
            points.try_update(|all| {
                all.push((time, value(time)));
                // Keep ten minutes at most.
                if all.len() > 600 {
                    all.remove(0);
                }
            });
        },
        std::time::Duration::from_secs(1),
    )
    .ok();
    on_cleanup(move || {
        if let Some(handle) = handle {
            handle.clear();
        }
    });
    points
}

// <live-line-default>
fn live_line_default() -> impl IntoView {
    // feed(base, swing) is this page's sample data: a signal that gets a new (time, value) every second.
    let points = feed(142.0, 6.0);
    view! {
        <Card class="w-full max-w-2xl">
            <CardHeader>
                <CardTitle>"Live Line Chart"</CardTitle>
                <CardDescription>"Latency in milliseconds, right now"</CardDescription>
            </CardHeader>
            <CardContent>
                <LiveLineChart data=points aria_label="Request latency, live">
                    <Grid horizontal=true />
                    <LiveLine label="Latency" />
                    <ChartTooltip show_date_pill=false />
                    <LiveXAxis />
                    <LiveYAxis />
                </LiveLineChart>
            </CardContent>
        </Card>
    }
}
// </live-line-default>

// <live-line-momentum>
fn live_line_momentum() -> impl IntoView {
    // feed(base, swing) is this page's sample data: a signal that gets a new (time, value) every second.
    let points = feed(96.4, 0.9);
    view! {
        <Card class="w-full max-w-2xl">
            <CardHeader>
                <CardTitle>"ACME"</CardTitle>
                <CardDescription>"Last price"</CardDescription>
                <CardAction>
                    <span class="text-sm text-muted-foreground">
                        {move || match detect_momentum(&points.get().iter().map(|point| point.1).collect::<Vec<f64>>()) {
                            Momentum::Up => "Rising",
                            Momentum::Down => "Falling",
                            Momentum::Flat => "Steady",
                        }}
                    </span>
                </CardAction>
            </CardHeader>
            <CardContent>
                <LiveLineChart data=points exaggerate=true aria_label="ACME price, live, colored by its trend">
                    <Grid horizontal=true />
                    <LiveLine label="Price" momentum_colors={MomentumColors { up: "oklch(0.72 0.19 150)", down: "oklch(0.64 0.21 25)", flat: "var(--muted-foreground)" }} format_value=|value| format!("${value:.2}") />
                    <ChartTooltip show_date_pill=false />
                    <LiveXAxis />
                    <LiveYAxis />
                </LiveLineChart>
            </CardContent>
        </Card>
    }
}
// </live-line-momentum>

// <live-line-paused>
fn live_line_paused() -> impl IntoView {
    // feed(base, swing) is this page's sample data: a signal that gets a new (time, value) every second.
    let points = feed(1840.0, 120.0);
    let paused = RwSignal::new(false);
    view! {
        <Card class="w-full max-w-2xl">
            <CardHeader>
                <CardTitle>"Viewers"</CardTitle>
                <CardDescription>"A twenty-second window"</CardDescription>
                <CardAction>
                    <Button variant=Variant::Outline size=Size::Sm on:click=move |_| paused.update(|paused| *paused = !*paused)>
                        {move || if paused.get() { "Resume" } else { "Pause" }}
                    </Button>
                </CardAction>
            </CardHeader>
            <CardContent>
                <LiveLineChart data=points window=20.0 now_offset_units=1.5 paused=paused aria_label="Viewers, live, over twenty seconds">
                    <Grid horizontal=true />
                    <LiveLine label="Viewers" />
                    <ChartTooltip show_date_pill=false />
                    <LiveXAxis />
                    <LiveYAxis />
                </LiveLineChart>
            </CardContent>
        </Card>
    }
}
// </live-line-paused>

// <live-line-right-axis>
fn live_line_right_axis() -> impl IntoView {
    // feed(base, swing) is this page's sample data: a signal that gets a new (time, value) every second.
    let points = feed(42.0, 1.4);
    view! {
        <Card class="w-full max-w-2xl">
            <CardHeader>
                <CardTitle>"CPU"</CardTitle>
                <CardDescription>"Percent of one core"</CardDescription>
            </CardHeader>
            <CardContent>
                <LiveLineChart data=points exaggerate=true margin=Margin::new(12.0, 96.0, 30.0, 12.0) aria_label="CPU use, live, on a tight scale">
                    <Grid horizontal=true />
                    <LiveLine label="CPU" format_value=|value| format!("{value:.1}%") />
                    <ChartTooltip show_date_pill=false />
                    <LiveXAxis />
                    <LiveYAxis orientation=AxisSide::Right format_value=|value| format!("{value:.0}%") />
                </LiveLineChart>
            </CardContent>
        </Card>
    }
}
// </live-line-right-axis>

// <live-line-background>
fn live_line_background() -> impl IntoView {
    // feed(base, swing) is this gallery's sample data: a signal that gets a new (time, value) every second.
    let points = feed(880.0, 70.0);
    view! {
        <Card class="w-full max-w-2xl">
            <CardHeader>
                <CardTitle>"Requests a second"</CardTitle>
                <CardDescription>"Diagonal lines where the grid would be"</CardDescription>
            </CardHeader>
            <CardContent>
                <LiveLineChart data=points aria_label="Requests a second, live, over a diagonal pattern">
                    <Background pattern=PatternPreset::Diagonal opacity=0.25 />
                    <LiveLine label="Requests" />
                    <ChartTooltip show_date_pill=false />
                    <LiveXAxis />
                    <LiveYAxis />
                </LiveLineChart>
            </CardContent>
        </Card>
    }
}
// </live-line-background>

// <live-line-dots>
fn live_line_dots() -> impl IntoView {
    // feed(base, swing) is this page's sample data: a signal that gets a new (time, value) every second.
    let points = feed(880.0, 70.0);
    view! {
        <Card class="w-full max-w-2xl">
            <CardHeader>
                <CardTitle>"Throughput"</CardTitle>
                <CardDescription>"Requests a second"</CardDescription>
            </CardHeader>
            <CardContent>
                <LiveLineChart data=points aria_label="Requests a second, live">
                    <Background />
                    <LiveLine label="Requests" stroke="var(--chart-3)" />
                    <ChartTooltip show_date_pill=false />
                    <LiveXAxis />
                    <LiveYAxis />
                </LiveLineChart>
            </CardContent>
        </Card>
    }
}
// </live-line-dots>

// <live-line-reference-band>
fn live_line_reference_band() -> impl IntoView {
    // feed(base, swing) is this gallery's sample data: a signal that gets a new (time, value) every second.
    let points = feed(142.0, 4.0);
    view! {
        <Card class="w-full max-w-2xl">
            <CardHeader>
                <CardTitle>"Price"</CardTitle>
                <CardDescription>"Against a $141 to $144 band"</CardDescription>
            </CardHeader>
            <CardContent>
                <LiveLineChart data=points aria_label="Price, live, against its target band">
                    <Grid horizontal=true />
                    <ReferenceArea y1=141.0 y2=144.0 show_markers=true label="Target" />
                    <LiveLine label="Price" format_value=|value| format!("${value:.2}") />
                    <ChartTooltip show_date_pill=false />
                    <LiveXAxis />
                    <LiveYAxis />
                </LiveLineChart>
            </CardContent>
        </Card>
    }
}
// </live-line-reference-band>

// <live-line-pattern-band>
fn live_line_pattern_band() -> impl IntoView {
    // feed(base, swing) is this page's sample data: a signal that gets a new (time, value) every second.
    let points = feed(142.0, 6.0);
    view! {
        <Card class="w-full max-w-2xl">
            <CardHeader>
                <CardTitle>"Latency"</CardTitle>
                <CardDescription>"The target range stays put"</CardDescription>
            </CardHeader>
            <CardContent>
                <LiveLineChart data=points aria_label="Request latency, live, against its target range">
                    <Grid horizontal=true />
                    <ReferenceArea y1=139.0 y2=145.0 show_markers=true pattern=true />
                    <LiveLine label="Latency" />
                    <ChartTooltip show_date_pill=false />
                    <LiveXAxis />
                    <LiveYAxis />
                </LiveLineChart>
            </CardContent>
        </Card>
    }
}
// </live-line-pattern-band>

// <live-line-loading>
fn live_line_loading() -> impl IntoView {
    // feed(base, swing) is this page's sample data: a signal that gets a new (time, value) every second.
    let points = feed(142.0, 6.0);
    let status = RwSignal::new(Status::Loading);
    view! {
        <Card class="w-full max-w-2xl">
            <CardHeader>
                <CardTitle>"Latency"</CardTitle>
                <CardDescription>"Toggle the status"</CardDescription>
                <CardAction>
                    <Button variant=Variant::Outline size=Size::Sm on:click=move |_| status.update(|now| *now = if *now == Status::Loading { Status::Ready } else { Status::Loading })>
                        {move || if status.get() == Status::Loading { "Show data" } else { "Show loading" }}
                    </Button>
                </CardAction>
            </CardHeader>
            <CardContent>
                <LiveLineChart data=points status=status loading_label="Connecting" aria_label="Request latency, live">
                    <Grid horizontal=true />
                    <LiveLine label="Latency" />
                    <LiveXAxis />
                    <LiveYAxis />
                </LiveLineChart>
            </CardContent>
        </Card>
    }
}
// </live-line-loading>
