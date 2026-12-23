//! Examples of Candlestick Chart: one function each, between its markers.

use crate::site::Gallery;
use crate::ui::button::{Button, Size, Variant};
use crate::ui::candlestick_chart::{Candlestick, CandlestickChart};
use crate::ui::card::{Card, CardAction, CardContent, CardDescription, CardHeader, CardTitle};
use crate::ui::chart_layers::PatternLines;
use crate::ui::charts::{AxisSide, DAY, Grid, Row, XAxis, YAxis, date};
use crate::ui::tooltip_chart::{ChartCrosshair, ChartTooltip};
use leptos::prelude::*;

pub const GALLERY: Gallery = Gallery {
    slug: "candlestick-chart",
    title: "Candlestick Chart",
    summary: "Candlestick charts for prices: default and custom colors, a range selector, a price crosshair, striped bodies and a version with no chrome.",
    examples: &[
        ("candlestick-default", "Candlestick Chart", "Candlestick chart", "Six weeks of daily candles. The others fade while one is hovered, and the tooltip reads its four prices."),
        ("candlestick-minimal", "Minimal Candlestick Chart", "Candlestick chart", "Only the candles and a date axis: no grid and no price labels."),
        ("candlestick-colors", "Candlestick Chart with Custom Colors", "Candlestick chart", "Two theme colors in place of green and red, on wider candles."),
        ("candlestick-range", "Candlestick Chart with a Range Selector", "Candlestick chart", "Buttons narrow three months of candles to the last month or two weeks."),
        ("candlestick-crosshair", "Candlestick Chart with a Matching Crosshair", "Candlestick chart", "A crosshair across the plot that prints the price under the pointer on the axis."),
        ("candlestick-pattern", "Candlestick Chart with Striped Bodies", "Candlestick chart", "Diagonal stripes over each body, framed in the candle's own color."),
    ],
    source: include_str!("candlestick_chart.rs"),
    render,
};

fn render(slug: &str) -> AnyView {
    match slug {
        "candlestick-default" => candlestick_default().into_any(),
        "candlestick-minimal" => candlestick_minimal().into_any(),
        "candlestick-colors" => candlestick_colors().into_any(),
        "candlestick-range" => candlestick_range().into_any(),
        "candlestick-crosshair" => candlestick_crosshair().into_any(),
        "candlestick-pattern" => candlestick_pattern().into_any(),
        _ => ().into_any(),
    }
}

/// The page's sample data: a row per day with its open, high, low and close, and a volume.
#[allow(dead_code)]
fn candles(days: usize) -> Vec<Row> {
    let mut price = 182.0;
    (0..days)
        .map(|i| {
            let t = i as f64;
            let open = price;
            let close = open + 2.4 * (t / 5.0).sin() + 1.6 * (t * 1.3).cos() + 0.25;
            let high = open.max(close) + 1.1 + (t * 0.7).sin().abs() * 1.8;
            let low = open.min(close) - 0.9 - (t * 1.1).cos().abs() * 1.6;
            price = close;
            Row::at(date(2026, 7, 1) + t * DAY, &[("open", open), ("high", high), ("low", low), ("close", close), ("volume", 3.2e6 + 1.4e6 * (t / 3.0).sin().abs() + (close - open).abs() * 4.0e5)])
        })
        .collect()
}

// <candlestick-default>
fn candlestick_default() -> impl IntoView {
    // candles(n) is this page's sample data: n days of open, high, low, close and volume.
    let rows = candles(44);
    view! {
        <Card class="w-full max-w-2xl">
            <CardHeader>
                <CardTitle>"Candlestick Chart"</CardTitle>
                <CardDescription>"Daily price, July to August 2026"</CardDescription>
            </CardHeader>
            <CardContent>
                <CandlestickChart data=rows aria_label="Daily price from July to August 2026">
                    <Grid horizontal=true />
                    <Candlestick />
                    <XAxis />
                    <YAxis />
                    <ChartTooltip format_value=|value| format!("${value:.2}") />
                </CandlestickChart>
            </CardContent>
        </Card>
    }
}
// </candlestick-default>

// <candlestick-minimal>
fn candlestick_minimal() -> impl IntoView {
    // candles(n) is this page's sample data: n days of open, high, low, close and volume.
    let rows = candles(32);
    view! {
        <div class="w-full max-w-md rounded-xl border border-border p-4">
            <div class="mb-2 flex items-baseline justify-between">
                <p class="text-sm font-medium">"ACME"</p>
                <p class="text-sm tabular-nums text-muted-foreground">"$196.40"</p>
            </div>
            <CandlestickChart data=rows style="height:180px" aria_label="ACME daily price">
                <Candlestick />
                <XAxis num_ticks=3 />
                <ChartTooltip format_value=|value| format!("${value:.2}") />
            </CandlestickChart>
        </div>
    }
}
// </candlestick-minimal>

// <candlestick-colors>
fn candlestick_colors() -> impl IntoView {
    // candles(n) is this page's sample data: n days of open, high, low, close and volume.
    let rows = candles(30);
    view! {
        <Card class="w-full max-w-2xl">
            <CardHeader>
                <CardTitle>"Daily price"</CardTitle>
                <CardDescription>"The theme's blues, at a fixed width"</CardDescription>
            </CardHeader>
            <CardContent>
                <CandlestickChart data=rows candle_width=14.0 aria_label="Daily price in the theme's colors">
                    <Grid horizontal=true />
                    <Candlestick positive_fill="var(--chart-2)" negative_fill="var(--chart-5)" />
                    <XAxis />
                    <YAxis />
                    <ChartTooltip format_value=|value| format!("${value:.2}") />
                </CandlestickChart>
            </CardContent>
        </Card>
    }
}
// </candlestick-colors>

// <candlestick-range>
fn candlestick_range() -> impl IntoView {
    // candles(n) is this page's sample data: n days of open, high, low, close and volume.
    let rows = candles(90);
    let span = RwSignal::new(30.0);
    let last = date(2026, 7, 1) + 89.0 * DAY;
    let range = Signal::derive(move || Some((last - (span.get() - 1.0) * DAY, last)));
    view! {
        <Card class="w-full max-w-2xl">
            <CardHeader>
                <CardTitle>"Daily price"</CardTitle>
                <CardDescription>"Pick a range"</CardDescription>
                <CardAction>
                    <div class="flex gap-1">
                        {[("2W", 14.0), ("1M", 30.0), ("3M", 90.0)]
                            .into_iter()
                            .map(|(name, days)| {
                                view! {
                                    <Button variant=Variant::Outline size=Size::Sm attr:aria-pressed=move || (span.get() == days).to_string() on:click=move |_| span.set(days)>
                                        {name}
                                    </Button>
                                }
                            })
                            .collect_view()}
                    </div>
                </CardAction>
            </CardHeader>
            <CardContent>
                <CandlestickChart data=rows x_domain=range aria_label="Daily price, zoomed to the picked range">
                    <Grid horizontal=true />
                    <Candlestick animate=false />
                    <XAxis />
                    <YAxis />
                    <ChartTooltip format_value=|value| format!("${value:.2}") />
                </CandlestickChart>
            </CardContent>
        </Card>
    }
}
// </candlestick-range>

// <candlestick-crosshair>
fn candlestick_crosshair() -> impl IntoView {
    let rows = candles(40);
    view! {
        <Card class="w-full max-w-2xl">
            <CardHeader>
                <CardTitle>"Daily price"</CardTitle>
                <CardDescription>"The price under the pointer, on the axis"</CardDescription>
            </CardHeader>
            <CardContent>
                <CandlestickChart data=rows aria_label="Daily price with a price crosshair">
                    <Grid horizontal=true />
                    <Candlestick />
                    <XAxis />
                    <YAxis orientation=AxisSide::Right width=54.0 format_value=|value| format!("${value:.0}") />
                    <ChartCrosshair prefix="$" format_value=|value| format!("{value:.2}") />
                    <ChartTooltip format_value=|value| format!("${value:.2}") />
                </CandlestickChart>
            </CardContent>
        </Card>
    }
}
// </candlestick-crosshair>

// <candlestick-pattern>
fn candlestick_pattern() -> impl IntoView {
    // candles(n) is this page's sample data: n days of open, high, low, close and volume.
    let rows = candles(26);
    view! {
        <Card class="w-full max-w-2xl">
            <CardHeader>
                <CardTitle>"Daily price"</CardTitle>
                <CardDescription>"Hatched falling candles"</CardDescription>
            </CardHeader>
            <CardContent>
                <CandlestickChart data=rows candle_gap=0.3 aria_label="Daily price with hatched falling candles">
                    <Grid horizontal=true />
                    <PatternLines id="candle-hatch".to_string() color="var(--background)" size=5.0 />
                    <Candlestick body_pattern_negative="url(#candle-hatch)" inside_stroke_width=1.5 />
                    <XAxis />
                    <YAxis />
                    <ChartTooltip format_value=|value| format!("${value:.2}") />
                </CandlestickChart>
            </CardContent>
        </Card>
    }
}
// </candlestick-pattern>
