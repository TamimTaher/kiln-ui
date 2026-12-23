//! Examples of Composed Chart: one function each, between its markers.

use crate::site::Gallery;
use crate::ui::area_chart::Area;
use crate::ui::candlestick_chart::Candlestick;
use crate::ui::card::{Card, CardContent, CardDescription, CardHeader, CardTitle};
use crate::ui::chart_layers::{Band, Deadline, FillType, LinearGradient, TrendLine, Weekends};
use crate::ui::charts::{ChartTooltip, Curve, DAY, Grid, Row, XAxis, YAxis, YDomain, compact, date};
use crate::ui::composed_chart::{ComposedChart, ProfitLossLine, SeriesBar};
use crate::ui::line_chart::Line;
use crate::ui::scatter_chart::Scatter;
use leptos::prelude::*;

pub const GALLERY: Gallery = Gallery {
    slug: "composed-chart",
    title: "Composed Chart",
    summary: "Bars, lines, areas, dots and candles on one date axis: targets, stacked and grouped bars, expected ranges, trend lines, separate scales and price over volume.",
    examples: &[
        ("composed-default", "Composed Chart", "Composed chart", "Units as bars, revenue as a line on its own scale and the run rate as a soft area behind them."),
        ("composed-target", "Composed Chart with a Target Line", "Composed chart", "Weekly revenue bars against a target that rises every week, with a four-week average as an area behind."),
        ("composed-grouped", "Composed Chart with Grouped Bars", "Composed chart", "Sign-ups and activations side by side each week, under a goal line."),
        ("composed-stacked", "Composed Chart with Stacked Bars", "Composed chart", "Two channels stacked into one column per day with a small gap, and their total as a line."),
        ("composed-band", "Composed Chart with an Expected Range", "Composed chart", "Revenue inside its forecast's low-to-high band, over faint bars of units."),
        ("composed-date-highlights", "Composed Chart with Date Highlights", "Composed chart", "Weekends shaded behind the bars, and a labeled line where the quarter closes."),
        ("composed-trend", "Composed Chart with Trend Lines", "Composed chart", "A trend line per series: faded at the ends for revenue, dotted for units."),
        ("composed-y-domains", "Composed Chart with Separate Scales", "Composed chart", "The bars are kept to the bottom third and the line runs above them: each scale is given its own range."),
        ("composed-price-volume", "Composed Chart with Price and Volume", "Composed chart", "Candles on the price scale and volume as quiet bars along the bottom."),
        ("composed-signal", "Composed Chart with a Moving Average", "Composed chart", "Each day as a faint dot and the seven-day average drawn through them."),
        ("composed-profit-loss", "Composed Chart with Profit and Loss", "Composed chart", "A running total that is green above zero and red below, over the number of trades each day."),
    ],
    source: include_str!("composed_chart.rs"),
    render,
};

fn render(slug: &str) -> AnyView {
    match slug {
        "composed-default" => composed_default().into_any(),
        "composed-target" => composed_target().into_any(),
        "composed-grouped" => composed_grouped().into_any(),
        "composed-stacked" => composed_stacked().into_any(),
        "composed-band" => composed_band().into_any(),
        "composed-date-highlights" => composed_date_highlights().into_any(),
        "composed-trend" => composed_trend().into_any(),
        "composed-y-domains" => composed_y_domains().into_any(),
        "composed-price-volume" => composed_price_volume().into_any(),
        "composed-signal" => composed_signal().into_any(),
        "composed-profit-loss" => composed_profit_loss().into_any(),
        _ => ().into_any(),
    }
}

// <composed-default>
fn composed_default() -> impl IntoView {
    let rows = Row::daily((2026, 10, 1), &[
        ("run_rate", &[354.0, 397.0, 425.0, 416.0, 420.0, 395.0, 370.0, 393.0, 412.0, 432.0, 475.0, 493.0, 509.0, 493.0, 474.0, 451.0]),
        ("units", &[429.0, 528.0, 499.0, 426.0, 354.0, 342.0, 464.0, 587.0, 611.0, 517.0, 443.0, 423.0, 527.0, 649.0, 598.0, 578.0]),
        ("revenue", &[32441.0, 34834.0, 38018.0, 34522.0, 29901.0, 28049.0, 30925.0, 36513.0, 40039.0, 43978.0, 38788.0, 34985.0, 31571.0, 33472.0, 40949.0, 45038.0]),
    ]);
    view! {
        <Card class="w-full max-w-2xl">
            <CardHeader>
                <CardTitle>"Composed Chart"</CardTitle>
                <CardDescription>"Units sold, the run rate and revenue"</CardDescription>
            </CardHeader>
            <CardContent>
                <ComposedChart data=rows aria_label="Units sold, the run rate and revenue per day">
                    <Grid horizontal=true />
                    <Area data_key="run_rate" label="Run rate" fill="var(--chart-4)" fill_opacity=0.25 />
                    <SeriesBar data_key="units" label="Units" fill="var(--chart-3)" />
                    <Line data_key="revenue" label="Revenue" y_axis_id="revenue" />
                    <XAxis />
                    <YAxis />
                    <ChartTooltip />
                </ComposedChart>
            </CardContent>
        </Card>
    }
}
// </composed-default>

// <composed-target>
fn composed_target() -> impl IntoView {
    let revenue = &[43931.0, 48455.0, 48858.0, 39868.0, 40487.0, 46794.0, 51418.0, 52406.0, 44937.0, 45004.0, 50627.0, 57551.0, 54789.0, 48302.0];
    let rows: Vec<Row> = revenue
        .iter()
        .enumerate()
        .map(|(i, value)| {
            let month = &revenue[i.saturating_sub(3)..=i];
            Row::at(date(2026, 7, 6) + i as f64 * 7.0 * DAY, &[("revenue", *value), ("target", 40000.0 + 1100.0 * i as f64), ("average", month.iter().sum::<f64>() / month.len() as f64)])
        })
        .collect();
    view! {
        <Card class="w-full max-w-2xl">
            <CardHeader>
                <CardTitle>"Revenue against target"</CardTitle>
                <CardDescription>"Bars, a rising target and a four-week average"</CardDescription>
            </CardHeader>
            <CardContent>
                <ComposedChart data=rows aria_label="Weekly revenue against a rising target">
                    <Grid horizontal=true />
                    <Area data_key="average" label="4-week average" fill="var(--chart-4)" fill_opacity=0.2 show_line=false />
                    <SeriesBar data_key="revenue" label="Revenue" fill="var(--chart-2)" />
                    <Line data_key="target" label="Target" stroke="var(--foreground)" stroke_width=1.5 curve=Curve::Linear />
                    <XAxis />
                    <YAxis format_value=|value| format!("${}", compact(value)) />
                    <ChartTooltip />
                </ComposedChart>
            </CardContent>
        </Card>
    }
}
// </composed-target>

// <composed-grouped>
fn composed_grouped() -> impl IntoView {
    let rows = Row::every(date(2026, 7, 6), 7.0 * DAY, &[
        ("signups", &[409.0, 496.0, 423.0, 379.0, 494.0, 516.0, 504.0, 442.0, 508.0, 572.0]),
        ("activations", &[259.0, 326.0, 317.0, 236.0, 272.0, 282.0, 381.0, 375.0, 285.0, 303.0]),
        ("goal", &[400.0, 400.0, 400.0, 450.0, 450.0, 450.0, 500.0, 500.0, 500.0, 550.0]),
    ]);
    view! {
        <Card class="w-full max-w-2xl">
            <CardHeader>
                <CardTitle>"Sign-ups and activations"</CardTitle>
                <CardDescription>"Side by side, under the weekly goal"</CardDescription>
            </CardHeader>
            <CardContent>
                <ComposedChart data=rows aria_label="Weekly sign-ups and activations under a goal">
                    <Grid horizontal=true />
                    <SeriesBar data_key="signups" label="Sign-ups" />
                    <SeriesBar data_key="activations" label="Activations" fill="var(--chart-3)" />
                    <Line data_key="goal" label="Goal" stroke="var(--foreground)" stroke_width=1.5 curve=Curve::Step />
                    <XAxis />
                    <YAxis />
                    <ChartTooltip />
                </ComposedChart>
            </CardContent>
        </Card>
    }
}
// </composed-grouped>

// <composed-stacked>
fn composed_stacked() -> impl IntoView {
    let (web, app): (&[f64], &[f64]) = (&[319.0, 372.0, 358.0, 276.0, 293.0, 374.0, 414.0, 378.0, 309.0, 287.0, 393.0, 426.0], &[224.0, 278.0, 235.0, 168.0, 247.0, 286.0, 272.0, 208.0, 289.0, 330.0, 323.0, 277.0]);
    let rows: Vec<Row> = Row::daily((2026, 10, 1), &[("web", web), ("app", app)]).into_iter().map(|row| {
        let total = row.get("web").unwrap_or(0.0) + row.get("app").unwrap_or(0.0);
        row.with("total", total)
    }).collect();
    view! {
        <Card class="w-full max-w-2xl">
            <CardHeader>
                <CardTitle>"Orders by channel"</CardTitle>
                <CardDescription>"Stacked bars under the total's line"</CardDescription>
            </CardHeader>
            <CardContent>
                <ComposedChart data=rows stacked=true stack_gap=2.0 max_bar_size=28.0 aria_label="Orders by channel, stacked, with the total">
                    <Grid horizontal=true />
                    <SeriesBar data_key="web" label="Web" fill="var(--chart-2)" />
                    <SeriesBar data_key="app" label="App" fill="var(--chart-4)" />
                    <Line data_key="total" label="Total" stroke="var(--foreground)" stroke_width=1.5 />
                    <XAxis />
                    <YAxis />
                    <ChartTooltip />
                </ComposedChart>
            </CardContent>
        </Card>
    }
}
// </composed-stacked>

// <composed-band>
fn composed_band() -> impl IntoView {
    let rows: Vec<Row> = (0..16)
        .map(|i| {
            let t = i as f64;
            let middle = 41000.0 + 950.0 * t;
            Row::at(date(2026, 7, 6) + t * 7.0 * DAY, &[("revenue", middle + 2800.0 * (t / 2.1).sin()), ("low", middle - 5200.0), ("high", middle + 5200.0), ("units", 300.0 + 40.0 * (t / 1.7).cos() + 5.0 * t)])
        })
        .collect();
    view! {
        <Card class="w-full max-w-2xl">
            <CardHeader>
                <CardTitle>"Revenue in its expected range"</CardTitle>
                <CardDescription>"A band, a dashed line and faint unit bars"</CardDescription>
            </CardHeader>
            <CardContent>
                <ComposedChart data=rows y_domains=vec![("units", YDomain::From(|(_, max)| (0.0, max * 3.0)))] aria_label="Weekly revenue inside its expected range, over units sold">
                    <LinearGradient id="composed-band-ramp" stops=vec![(0.0, "var(--chart-1)", 0.35), (1.0, "var(--chart-1)", 0.05)] />
                    <Grid horizontal=true />
                    <SeriesBar data_key="units" label="Units" fill="var(--muted-foreground)" y_axis_id="units" faded_opacity=0.6 />
                    <Band lower_key="low" upper_key="high" fill="url(#composed-band-ramp)" fill_opacity=1.0 />
                    <Line data_key="revenue" label="Revenue" from_zero=false dash_from_index=0 />
                    <XAxis />
                    <YAxis format_value=|value| format!("${}", compact(value)) />
                    <ChartTooltip />
                </ComposedChart>
            </CardContent>
        </Card>
    }
}
// </composed-band>

// <composed-date-highlights>
fn composed_date_highlights() -> impl IntoView {
    let orders: Vec<f64> = (0..28).map(|i| { let t = i as f64; 180.0 + 4.0 * t + 50.0 * (t * 0.9).sin() + 26.0 * (t * 2.3).cos() }).collect();
    let rows: Vec<Row> = orders
        .iter()
        .enumerate()
        .map(|(i, value)| {
            let week = &orders[i.saturating_sub(6)..=i];
            Row::at(date(2026, 9, 8) + i as f64 * DAY, &[("orders", *value), ("average", week.iter().sum::<f64>() / week.len() as f64)])
        })
        .collect();
    view! {
        <Card class="w-full max-w-2xl">
            <CardHeader>
                <CardTitle>"Orders into quarter close"</CardTitle>
                <CardDescription>"Weekends shaded, the close marked"</CardDescription>
            </CardHeader>
            <CardContent>
                <ComposedChart data=rows max_bar_size=14.0 aria_label="Daily orders around the end of the quarter">
                    <Grid horizontal=true />
                    <Weekends />
                    <SeriesBar data_key="orders" label="Orders" fill="var(--chart-2)" />
                    <Line data_key="average" label="7-day average" stroke="var(--foreground)" stroke_width=1.5 />
                    <Deadline date=date(2026, 9, 30) fill_type=FillType::Solid label="Quarter close" />
                    <XAxis />
                    <YAxis />
                    <ChartTooltip />
                </ComposedChart>
            </CardContent>
        </Card>
    }
}
// </composed-date-highlights>

// <composed-trend>
fn composed_trend() -> impl IntoView {
    let rows = Row::every(date(2026, 7, 6), 7.0 * DAY, &[
        ("revenue", &[43931.0, 48455.0, 48858.0, 39868.0, 40487.0, 46794.0, 51418.0, 52406.0, 44937.0, 45004.0, 50627.0, 57551.0, 54789.0, 48302.0]),
        ("units", &[302.0, 363.0, 343.0, 294.0, 322.0, 412.0, 365.0, 283.0, 355.0, 396.0, 379.0, 327.0, 363.0, 473.0]),
    ]);
    view! {
        <Card class="w-full max-w-2xl">
            <CardHeader>
                <CardTitle>"Revenue and units"</CardTitle>
                <CardDescription>"Each with its own trend"</CardDescription>
            </CardHeader>
            <CardContent>
                <ComposedChart data=rows y_domains=vec![("units", YDomain::From(|(_, max)| (0.0, max * 2.5)))] aria_label="Weekly revenue and units, each with a trend line">
                    <Grid horizontal=true />
                    <SeriesBar data_key="units" label="Units" fill="var(--chart-3)" y_axis_id="units" />
                    <Line data_key="revenue" label="Revenue" from_zero=false />
                    <TrendLine data_key="units" y_axis_id="units" stroke_dasharray="1 5" stroke="var(--chart-3)" />
                    <TrendLine data_key="revenue" stroke="var(--chart-1)" stroke_dasharray="" fade_edges=true />
                    <XAxis />
                    <YAxis format_value=|value| format!("${}", compact(value)) />
                    <ChartTooltip />
                </ComposedChart>
            </CardContent>
        </Card>
    }
}
// </composed-trend>

// <composed-y-domains>
fn composed_y_domains() -> impl IntoView {
    let rows = Row::daily((2026, 10, 1), &[
        ("run_rate", &[354.0, 397.0, 425.0, 416.0, 420.0, 395.0, 370.0, 393.0, 412.0, 432.0, 475.0, 493.0, 509.0, 493.0, 474.0, 451.0]),
        ("units", &[429.0, 528.0, 499.0, 426.0, 354.0, 342.0, 464.0, 587.0, 611.0, 517.0, 443.0, 423.0, 527.0, 649.0, 598.0, 578.0]),
        ("revenue", &[32441.0, 34834.0, 38018.0, 34522.0, 29901.0, 28049.0, 30925.0, 36513.0, 40039.0, 43978.0, 38788.0, 34985.0, 31571.0, 33472.0, 40949.0, 45038.0]),
    ]);
    view! {
        <Card class="w-full max-w-2xl">
            <CardHeader>
                <CardTitle>"Units and revenue"</CardTitle>
                <CardDescription>"Bars in the bottom third, the line above"</CardDescription>
            </CardHeader>
            <CardContent>
                <ComposedChart data=rows y_domains=vec![("left", YDomain::From(|(_, max)| (0.0, max * 3.0)))] aria_label="Units in the bottom third and revenue above">
                    <Grid horizontal=true />
                    <SeriesBar data_key="units" label="Units" fill="var(--chart-3)" />
                    <Line data_key="revenue" label="Revenue" y_axis_id="revenue" from_zero=false />
                    <XAxis />
                    <ChartTooltip />
                </ComposedChart>
            </CardContent>
        </Card>
    }
}
// </composed-y-domains>

// <composed-price-volume>
fn composed_price_volume() -> impl IntoView {
    let mut price = 96.0;
    let rows: Vec<Row> = (0..36)
        .map(|i| {
            let t = i as f64;
            let open = price;
            let close = open + 1.3 * (t / 4.0).sin() + 0.9 * (t * 1.7).cos() + 0.1;
            price = close;
            Row::at(date(2026, 9, 1) + t * DAY, &[("open", open), ("high", open.max(close) + 0.8), ("low", open.min(close) - 0.7), ("close", close), ("volume", 1.1e6 + 6.0e5 * (t / 2.6).sin().abs())])
        })
        .collect();
    view! {
        <Card class="w-full max-w-2xl">
            <CardHeader>
                <CardTitle>"Price and volume"</CardTitle>
                <CardDescription>"Two scales, one axis"</CardDescription>
            </CardHeader>
            <CardContent>
                <ComposedChart data=rows y_domains=vec![("volume", YDomain::From(|(_, max)| (0.0, max * 3.5)))] aria_label="Daily price over volume">
                    <Grid horizontal=true />
                    <SeriesBar data_key="volume" label="Volume" fill="var(--muted-foreground)" y_axis_id="volume" radius=1.0 faded_opacity=0.6 />
                    <Candlestick width_ratio=0.6 />
                    <XAxis />
                    <YAxis />
                    <ChartTooltip />
                </ComposedChart>
            </CardContent>
        </Card>
    }
}
// </composed-price-volume>

// <composed-signal>
fn composed_signal() -> impl IntoView {
    let daily: Vec<f64> = (0..45).map(|i| { let t = i as f64; 210.0 + 2.2 * t + 46.0 * (t * 2.1).sin() + 30.0 * (t * 0.83).cos() }).collect();
    let rows: Vec<Row> = daily
        .iter()
        .enumerate()
        .map(|(i, value)| {
            let week = &daily[i.saturating_sub(6)..=i];
            Row::at(date(2026, 9, 1) + i as f64 * DAY, &[("signups", *value), ("average", week.iter().sum::<f64>() / week.len() as f64)])
        })
        .collect();
    view! {
        <Card class="w-full max-w-2xl">
            <CardHeader>
                <CardTitle>"Daily sign-ups"</CardTitle>
                <CardDescription>"Each day, and the seven-day average"</CardDescription>
            </CardHeader>
            <CardContent>
                <ComposedChart data=rows aria_label="Daily sign-ups with their seven-day average">
                    <Grid horizontal=true />
                    <Scatter data_key="signups" label="Sign-ups" fill="var(--muted-foreground)" radius=3.0 fade_on_hover=false />
                    <Line data_key="average" label="7-day average" stroke_width=2.5 from_zero=false />
                    <XAxis />
                    <YAxis />
                    <ChartTooltip />
                </ComposedChart>
            </CardContent>
        </Card>
    }
}
// </composed-signal>

// <composed-profit-loss>
fn composed_profit_loss() -> impl IntoView {
    let mut total = 0.0;
    let rows: Vec<Row> = (0..30)
        .map(|i| {
            let t = i as f64;
            total += 900.0 * (t / 4.2).cos() + 380.0 * (t * 1.3).sin() - 60.0;
            Row::at(date(2026, 10, 1) + t * DAY, &[("total", total), ("trades", 12.0 + 7.0 * (t * 0.8).sin().abs() + 3.0 * (t * 2.1).cos().abs())])
        })
        .collect();
    view! {
        <Card class="w-full max-w-2xl">
            <CardHeader>
                <CardTitle>"Running result"</CardTitle>
                <CardDescription>"Over each day's trade count"</CardDescription>
            </CardHeader>
            <CardContent>
                <ComposedChart data=rows y_domains=vec![("trades", YDomain::From(|(_, max)| (0.0, max * 3.5)))] aria_label="Running profit or loss over daily trade counts">
                    <Grid horizontal=true highlight_row_values=vec![0.0] />
                    <SeriesBar data_key="trades" label="Trades" fill="var(--muted-foreground)" y_axis_id="trades" faded_opacity=0.6 />
                    <ProfitLossLine data_key="total" label="Running total" stroke_width=2.5 />
                    <XAxis />
                    <YAxis format_value=|value| format!("${}", compact(value)) />
                    <ChartTooltip />
                </ComposedChart>
            </CardContent>
        </Card>
    }
}
// </composed-profit-loss>
