//! Examples of Chart Tooltip: one function each, between its markers.

use crate::site::Gallery;
use crate::ui::charts::TooltipIndicator;
use crate::ui::icon::Icon;
use crate::ui::bar_chart::{Bar, BarChart, BarXAxis, BarYAxis};
use crate::ui::candlestick_chart::{Candlestick, CandlestickChart};
use crate::ui::card::{Card, CardContent, CardDescription, CardHeader, CardTitle};
use crate::ui::charts::{AxisSide, DAY, DotVariant, Grid, Row, TooltipRow, XAxis, YAxis, date, format_date_long, format_number, use_chart};
use crate::ui::line_chart::{Line, LineChart};
use crate::ui::tooltip_chart::{ChartCrosshair, ChartTooltip, TooltipDetail, TooltipHeader};
use leptos::prelude::*;

pub const GALLERY: Gallery = Gallery {
    slug: "tooltip-chart",
    title: "Chart Tooltip",
    summary: "The hover of the cartesian charts: the default, crosshair and dot styles, custom rows and panels, pinning, a price crosshair, and an indicator of your own.",
    examples: &[
        ("tooltip-standard", "Chart Tooltip", "Tooltip", "The panel opens on the second day with a dot, series name, and value on each row."),
        ("tooltip-crosshair", "Tooltip with a Dashed Crosshair", "Tooltip", "The dots and the date pill switched off, leaving the panel and a dashed crosshair in another color."),
        ("tooltip-indicator", "Tooltip with a Styled Indicator", "Tooltip", "Ring dots on a dashed crosshair that stops at the highest dot."),
        ("tooltip-motion", "Tooltip with Panel Motion", "Tooltip", "A panel that jumps from row to row beside one that glides slowly."),
        ("tooltip-rows", "Tooltip with Custom Rows", "Tooltip", "The panel's rows from a callback: both series, and a ratio that no line draws."),
        ("tooltip-content", "Tooltip with Custom Content", "Tooltip", "The panel's body replaced with markup of your own."),
        ("tooltip-pinned", "Pinned Tooltip", "Tooltip", "Click to pin the panel on a day; the next click lets it go."),
        ("tooltip-ring", "Bar Chart Tooltip with Rings", "Tooltip", "On a bar chart the crosshair is a band behind the hovered bars, and the others dim."),
        ("tooltip-horizontal-crosshair", "Tooltip with a Horizontal Crosshair", "Tooltip", "A line across the plot follows the pointer, with its price in a pill on the y axis."),
        ("tooltip-header", "Tooltip with a Header", "Tooltip", "A header over a rule, then the close and the day's change."),
        ("tooltip-custom-indicator", "Tooltip with a Custom Indicator", "Tooltip", "The crosshair and the dots switched off, and a bar under the hovered month drawn by a component of your own."),
        ("tooltip-line-swatch", "Tooltip with Line Indicators", "Tooltip", "Lines inside the panel identify the series."),
        ("tooltip-no-swatch", "Tooltip without Indicators", "Tooltip", "The panel shows the date, series names, and values."),
        ("tooltip-custom-title", "Tooltip with a Custom Title", "Tooltip", "The panel uses a group name as its title."),
        ("tooltip-formatted-title", "Tooltip with a Formatted Date", "Tooltip", "The date in the panel is formatted as a session heading."),
        ("tooltip-no-title", "Tooltip without a Title", "Tooltip", "The panel shows only the series and their values."),
        ("tooltip-formatted-value", "Tooltip with Formatted Values", "Tooltip", "Each value includes its unit."),
        ("tooltip-series-icons", "Tooltip with Series Icons", "Tooltip", "A running icon and a wave identify the series inside the panel."),
        ("tooltip-formatted-total", "Tooltip with Formatted Values and a Total", "Tooltip", "A custom panel lists both activities and their combined calories."),
    ],
    source: include_str!("tooltip_chart.rs"),
    render,
};

fn render(slug: &str) -> AnyView {
    match slug {
        "tooltip-standard" => tooltip_standard().into_any(),
        "tooltip-crosshair" => tooltip_crosshair().into_any(),
        "tooltip-indicator" => tooltip_indicator().into_any(),
        "tooltip-motion" => tooltip_motion().into_any(),
        "tooltip-rows" => tooltip_rows().into_any(),
        "tooltip-content" => tooltip_content().into_any(),
        "tooltip-pinned" => tooltip_pinned().into_any(),
        "tooltip-ring" => tooltip_ring().into_any(),
        "tooltip-horizontal-crosshair" => tooltip_horizontal_crosshair().into_any(),
        "tooltip-header" => tooltip_header().into_any(),
        "tooltip-custom-indicator" => tooltip_custom_indicator().into_any(),
        "tooltip-line-swatch" => tooltip_line_swatch().into_any(),
        "tooltip-no-swatch" => tooltip_no_swatch().into_any(),
        "tooltip-custom-title" => tooltip_custom_title().into_any(),
        "tooltip-formatted-title" => tooltip_formatted_title().into_any(),
        "tooltip-no-title" => tooltip_no_title().into_any(),
        "tooltip-formatted-value" => tooltip_formatted_value().into_any(),
        "tooltip-series-icons" => tooltip_series_icons().into_any(),
        "tooltip-formatted-total" => tooltip_formatted_total().into_any(),
        _ => ().into_any(),
    }
}

// <tooltip-line-swatch>
fn tooltip_line_swatch() -> impl IntoView {
    let data = Row::daily((2026, 6, 1), &[("running", &[210.0, 300.0, 180.0, 270.0]), ("swimming", &[115.0, 160.0, 225.0, 170.0])]);
    view! {
        <BarChart data=data stacked=true stack_gap=2.0 class="max-w-lg" aria_label="Running and swimming calories by day">
            <Grid horizontal=true />
            <Bar data_key="running" label="Running" />
            <Bar data_key="swimming" label="Swimming" fill="var(--chart-3)" />
            <BarXAxis />
            <ChartTooltip default_index=1 show_date_pill=false show_crosshair=false panel_indicator=TooltipIndicator::Line />
        </BarChart>
    }
}
// </tooltip-line-swatch>

// <tooltip-no-swatch>
fn tooltip_no_swatch() -> impl IntoView {
    let data = Row::daily((2026, 6, 1), &[("running", &[210.0, 300.0, 180.0, 270.0]), ("swimming", &[115.0, 160.0, 225.0, 170.0])]);
    view! {
        <BarChart data=data stacked=true stack_gap=2.0 class="max-w-lg" aria_label="Running and swimming calories by day">
            <Grid horizontal=true />
            <Bar data_key="running" label="Running" />
            <Bar data_key="swimming" label="Swimming" fill="var(--chart-3)" />
            <BarXAxis />
            <ChartTooltip default_index=1 show_date_pill=false show_crosshair=false panel_indicator=TooltipIndicator::None />
        </BarChart>
    }
}
// </tooltip-no-swatch>

// <tooltip-custom-title>
fn tooltip_custom_title() -> impl IntoView {
    let data = Row::daily((2026, 6, 1), &[("running", &[210.0, 300.0, 180.0, 270.0]), ("swimming", &[115.0, 160.0, 225.0, 170.0])]);
    view! {
        <BarChart data=data stacked=true stack_gap=2.0 class="max-w-lg" aria_label="Running and swimming calories by day">
            <Grid horizontal=true />
            <Bar data_key="running" label="Running" />
            <Bar data_key="swimming" label="Swimming" fill="var(--chart-3)" />
            <BarXAxis />
            <ChartTooltip default_index=1 show_date_pill=false show_crosshair=false format_label=Callback::new(|_: Row| "Activities".to_string()) panel_indicator=TooltipIndicator::Line />
        </BarChart>
    }
}
// </tooltip-custom-title>

// <tooltip-formatted-title>
fn tooltip_formatted_title() -> impl IntoView {
    let data = Row::daily((2026, 6, 1), &[("running", &[210.0, 300.0, 180.0, 270.0]), ("swimming", &[115.0, 160.0, 225.0, 170.0])]);
    view! {
        <BarChart data=data stacked=true stack_gap=2.0 class="max-w-lg" aria_label="Running and swimming calories by day">
            <Grid horizontal=true />
            <Bar data_key="running" label="Running" />
            <Bar data_key="swimming" label="Swimming" fill="var(--chart-3)" />
            <BarXAxis />
            <ChartTooltip default_index=1 show_date_pill=false show_crosshair=false format_label=Callback::new(|row: Row| format!("Session on {}", format_date_long(row.x))) />
        </BarChart>
    }
}
// </tooltip-formatted-title>

// <tooltip-no-title>
fn tooltip_no_title() -> impl IntoView {
    let data = Row::daily((2026, 6, 1), &[("running", &[210.0, 300.0, 180.0, 270.0]), ("swimming", &[115.0, 160.0, 225.0, 170.0])]);
    view! {
        <BarChart data=data stacked=true stack_gap=2.0 class="max-w-lg" aria_label="Running and swimming calories by day">
            <Grid horizontal=true />
            <Bar data_key="running" label="Running" />
            <Bar data_key="swimming" label="Swimming" fill="var(--chart-3)" />
            <BarXAxis />
            <ChartTooltip default_index=1 show_date_pill=false show_crosshair=false show_label=false panel_indicator=TooltipIndicator::None />
        </BarChart>
    }
}
// </tooltip-no-title>

// <tooltip-formatted-value>
fn tooltip_formatted_value() -> impl IntoView {
    let data = Row::daily((2026, 6, 1), &[("running", &[210.0, 300.0, 180.0, 270.0]), ("swimming", &[115.0, 160.0, 225.0, 170.0])]);
    view! {
        <BarChart data=data stacked=true stack_gap=2.0 class="max-w-lg" aria_label="Running and swimming calories by day">
            <Grid horizontal=true />
            <Bar data_key="running" label="Running" />
            <Bar data_key="swimming" label="Swimming" fill="var(--chart-3)" />
            <BarXAxis />
            <ChartTooltip default_index=1 show_date_pill=false show_crosshair=false show_label=false panel_indicator=TooltipIndicator::None format_value=|value| format!("{} kcal", format_number(value)) />
        </BarChart>
    }
}
// </tooltip-formatted-value>

// <tooltip-series-icons>
fn tooltip_series_icons() -> impl IntoView {
    let data = Row::daily((2026, 6, 1), &[("running", &[210.0, 300.0, 180.0, 270.0]), ("swimming", &[115.0, 160.0, 225.0, 170.0])]);
    view! {
        <BarChart data=data stacked=true stack_gap=2.0 class="max-w-lg" aria_label="Running and swimming calories by day">
            <Grid horizontal=true />
            <Bar data_key="running" label="Running" />
            <Bar data_key="swimming" label="Swimming" fill="var(--chart-3)" />
            <BarXAxis />
            <ChartTooltip default_index=1 show_date_pill=false show_crosshair=false show_label=false row_icon=Callback::new(|row: TooltipRow| {
                let path = if row.label == "Running" { "M18 4h.01M6 17l4-5 4 2 2 5M9 21l3-5m0-7 3-3 3 4 3 1M3 12l4-3 4 1" } else { "M2 8c2 0 2-2 4-2s2 2 4 2 2-2 4-2 2 2 4 2 2-2 4-2M2 14c2 0 2-2 4-2s2 2 4 2 2-2 4-2 2 2 4 2 2-2 4-2M2 20c2 0 2-2 4-2s2 2 4 2 2-2 4-2 2 2 4 2 2-2 4-2" };
                view! { <Icon d=path /> }.into_any()
            }) />
        </BarChart>
    }
}
// </tooltip-series-icons>

// <tooltip-formatted-total>
fn tooltip_formatted_total() -> impl IntoView {
    let data = Row::daily((2026, 6, 1), &[("running", &[210.0, 300.0, 180.0, 270.0]), ("swimming", &[115.0, 160.0, 225.0, 170.0])]);
    view! {
        <BarChart data=data stacked=true stack_gap=2.0 class="max-w-lg" aria_label="Running and swimming calories by day">
            <Grid horizontal=true />
            <Bar data_key="running" label="Running" />
            <Bar data_key="swimming" label="Swimming" fill="var(--chart-3)" />
            <BarXAxis />
            <ChartTooltip default_index=1 show_date_pill=false show_crosshair=false content=Callback::new(|(row, _): (Row, usize)| {
                let running = row.get("running").unwrap_or_default();
                let swimming = row.get("swimming").unwrap_or_default();
                let unit = |value| format!("{} kcal", format_number(value));
                view! {
                    <div class="grid min-w-36 gap-1">
                        <TooltipDetail label="Running" value=unit(running) color="var(--chart-1)" />
                        <TooltipDetail label="Swimming" value=unit(swimming) color="var(--chart-3)" />
                        <div class="mt-1 border-t border-border pt-1">
                            <TooltipDetail label="Total" value=unit(running + swimming) />
                        </div>
                    </div>
                }.into_any()
            }) />
        </BarChart>
    }
}
// </tooltip-formatted-total>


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

// <tooltip-standard>
fn tooltip_standard() -> impl IntoView {
    let data = Row::daily((2026, 6, 1), &[("running", &[210.0, 300.0, 180.0, 270.0]), ("swimming", &[115.0, 160.0, 225.0, 170.0])]);
    view! {
        <BarChart data=data stacked=true stack_gap=2.0 class="max-w-lg" aria_label="Running and swimming calories by day">
            <Grid horizontal=true />
            <Bar data_key="running" label="Running" />
            <Bar data_key="swimming" label="Swimming" fill="var(--chart-3)" />
            <BarXAxis />
            <ChartTooltip default_index=1 show_date_pill=false show_crosshair=false />
        </BarChart>
    }
}
// </tooltip-standard>

// <tooltip-crosshair>
fn tooltip_crosshair() -> impl IntoView {
    let rows = Row::daily((2026, 10, 1), &[
        ("users", &[1470.0, 1547.0, 1703.0, 1588.0, 1542.0, 1335.0, 1225.0, 1409.0, 1618.0, 1705.0, 1752.0, 1821.0, 1653.0, 1500.0, 1441.0, 1430.0, 1599.0, 1804.0, 1863.0, 1914.0, 1640.0]),
        ("pageviews", &[3753.0, 4133.0, 4386.0, 4161.0, 3891.0, 3821.0, 3612.0, 3908.0, 4230.0, 4577.0, 4801.0, 4576.0, 4433.0, 3870.0, 3570.0, 3821.0, 4619.0, 4865.0, 4823.0, 4823.0, 4428.0]),
    ]);
    view! {
        <Card class="w-full max-w-2xl">
            <CardHeader>
                <CardTitle>"Users and pageviews"</CardTitle>
                <CardDescription>"A dashed crosshair and nothing else"</CardDescription>
            </CardHeader>
            <CardContent>
                <LineChart data=rows aria_label="Users and pageviews">
                    <Grid horizontal=true />
                    <Line data_key="users" label="Users" />
                    <Line data_key="pageviews" label="Pageviews" stroke="var(--chart-3)" />
                    <XAxis />
                    <YAxis />
                    <ChartTooltip show_dots=false show_date_pill=false indicator_color="var(--chart-2)" indicator_dasharray="4 4" />
                </LineChart>
            </CardContent>
        </Card>
    }
}
// </tooltip-crosshair>

// <tooltip-indicator>
fn tooltip_indicator() -> impl IntoView {
    let rows = Row::daily((2026, 10, 1), &[
        ("users", &[1470.0, 1547.0, 1703.0, 1588.0, 1542.0, 1335.0, 1225.0, 1409.0, 1618.0, 1705.0, 1752.0, 1821.0, 1653.0, 1500.0, 1441.0, 1430.0, 1599.0, 1804.0, 1863.0, 1914.0, 1640.0]),
        ("pageviews", &[3753.0, 4133.0, 4386.0, 4161.0, 3891.0, 3821.0, 3612.0, 3908.0, 4230.0, 4577.0, 4801.0, 4576.0, 4433.0, 3870.0, 3570.0, 3821.0, 4619.0, 4865.0, 4823.0, 4823.0, 4428.0]),
    ]);
    view! {
        <Card class="w-full max-w-2xl">
            <CardHeader>
                <CardTitle>"Users and pageviews"</CardTitle>
                <CardDescription>"Ring dots on a dashed line that stops at the top dot"</CardDescription>
            </CardHeader>
            <CardContent>
                <LineChart data=rows aria_label="Users and pageviews in October 2026">
                    <Grid horizontal=true />
                    <Line data_key="users" label="Users" />
                    <Line data_key="pageviews" label="Pageviews" stroke="var(--chart-3)" />
                    <XAxis />
                    <YAxis />
                    <ChartTooltip dot_variant=DotVariant::Ring dot_size=5.0 indicator_dasharray="4 4" indicator_to_point=true show_date_pill=false />
                </LineChart>
            </CardContent>
        </Card>
    }
}
// </tooltip-indicator>

// <tooltip-motion>
fn tooltip_motion() -> impl IntoView {
    let rows = Signal::stored(Row::daily((2026, 10, 1), &[
        ("users", &[1470.0, 1547.0, 1703.0, 1588.0, 1542.0, 1335.0, 1225.0, 1409.0, 1618.0, 1705.0, 1752.0, 1821.0, 1653.0, 1500.0, 1441.0, 1430.0, 1599.0, 1804.0, 1863.0, 1914.0, 1640.0]),
        ("pageviews", &[3753.0, 4133.0, 4386.0, 4161.0, 3891.0, 3821.0, 3612.0, 3908.0, 4230.0, 4577.0, 4801.0, 4576.0, 4433.0, 3870.0, 3570.0, 3821.0, 4619.0, 4865.0, 4823.0, 4823.0, 4428.0]),
    ]));
    view! {
        <div class="grid w-full max-w-3xl gap-6 sm:grid-cols-2">
            <div class="grid gap-2">
                <p class="text-xs text-muted-foreground">"No glide: animation_duration=0.0"</p>
                <LineChart data=rows aspect_ratio="16 / 10" aria_label="Users per day">
                    <Grid horizontal=true />
                    <Line data_key="users" label="Users" stroke="var(--chart-1)" />
                    <XAxis num_ticks=3 />
                    <YAxis />
                    <ChartTooltip animation_duration=0.0 />
                </LineChart>
            </div>
            <div class="grid gap-2">
                <p class="text-xs text-muted-foreground">"A slow glide: animation_duration=320.0"</p>
                <LineChart data=rows aspect_ratio="16 / 10" aria_label="Users per day">
                    <Grid horizontal=true />
                    <Line data_key="users" label="Users" stroke="var(--chart-1)" />
                    <XAxis num_ticks=3 />
                    <YAxis />
                    <ChartTooltip animation_duration=320.0 />
                </LineChart>
            </div>
        </div>
    }
}
// </tooltip-motion>

// <tooltip-rows>
fn tooltip_rows() -> impl IntoView {
    let rows = Row::daily((2026, 10, 1), &[
        ("users", &[1470.0, 1547.0, 1703.0, 1588.0, 1542.0, 1335.0, 1225.0, 1409.0, 1618.0, 1705.0, 1752.0, 1821.0, 1653.0, 1500.0, 1441.0, 1430.0, 1599.0, 1804.0, 1863.0, 1914.0, 1640.0]),
        ("pageviews", &[3753.0, 4133.0, 4386.0, 4161.0, 3891.0, 3821.0, 3612.0, 3908.0, 4230.0, 4577.0, 4801.0, 4576.0, 4433.0, 3870.0, 3570.0, 3821.0, 4619.0, 4865.0, 4823.0, 4823.0, 4428.0]),
    ]);
    let lines = Callback::new(|row: Row| {
        let (users, views) = (row.get("users").unwrap_or(0.0), row.get("pageviews").unwrap_or(0.0));
        vec![
            TooltipRow { color: "var(--chart-1)".to_string(), label: "Users".to_string(), value: format_number(users) },
            TooltipRow { color: "var(--chart-3)".to_string(), label: "Pageviews".to_string(), value: format_number(views) },
            TooltipRow { color: "transparent".to_string(), label: "Views per user".to_string(), value: format!("{:.1}", views / users.max(1.0)) },
        ]
    });
    view! {
        <Card class="w-full max-w-2xl">
            <CardHeader>
                <CardTitle>"Users and pageviews"</CardTitle>
                <CardDescription>"With a ratio worked out per day"</CardDescription>
            </CardHeader>
            <CardContent>
                <LineChart data=rows aria_label="Users and pageviews in October 2026">
                    <Grid horizontal=true />
                    <Line data_key="users" label="Users" />
                    <Line data_key="pageviews" label="Pageviews" stroke="var(--chart-3)" />
                    <XAxis />
                    <YAxis />
                    <ChartTooltip rows=lines />
                </LineChart>
            </CardContent>
        </Card>
    }
}
// </tooltip-rows>

// <tooltip-content>
fn tooltip_content() -> impl IntoView {
    let rows = Row::daily((2026, 10, 1), &[
        ("users", &[1470.0, 1547.0, 1703.0, 1588.0, 1542.0, 1335.0, 1225.0, 1409.0, 1618.0, 1705.0, 1752.0, 1821.0, 1653.0, 1500.0, 1441.0, 1430.0, 1599.0, 1804.0, 1863.0, 1914.0, 1640.0]),
        ("pageviews", &[3753.0, 4133.0, 4386.0, 4161.0, 3891.0, 3821.0, 3612.0, 3908.0, 4230.0, 4577.0, 4801.0, 4576.0, 4433.0, 3870.0, 3570.0, 3821.0, 4619.0, 4865.0, 4823.0, 4823.0, 4428.0]),
    ]);
    let panel = Callback::new(|(row, index): (Row, usize)| {
        let users = row.get("users").unwrap_or(0.0);
        view! {
            <TooltipHeader>{format!("Day {}: {}", index + 1, row.name())}</TooltipHeader>
            <TooltipDetail label="Users" value=format_number(users) color="var(--chart-1)" />
            <TooltipDetail label="Goal" value="1,500" />
            <p class="mt-1.5 border-t border-border pt-1.5 text-muted-foreground">{if users >= 1500.0 { "Goal met" } else { "Below goal" }}</p>
        }
        .into_any()
    });
    view! {
        <Card class="w-full max-w-2xl">
            <CardHeader>
                <CardTitle>"Users against a goal"</CardTitle>
                <CardDescription>"A panel that says whether the day met its goal"</CardDescription>
            </CardHeader>
            <CardContent>
                <LineChart data=rows aria_label="Users and pageviews in October 2026">
                    <Grid horizontal=true />
                    <Line data_key="users" label="Users" />
                    <Line data_key="pageviews" label="Pageviews" stroke="var(--chart-3)" />
                    <XAxis />
                    <YAxis />
                    <ChartTooltip content=panel class="min-w-44" />
                </LineChart>
            </CardContent>
        </Card>
    }
}
// </tooltip-content>

// <tooltip-pinned>
fn tooltip_pinned() -> impl IntoView {
    let rows = Row::daily((2026, 10, 1), &[
        ("users", &[1470.0, 1547.0, 1703.0, 1588.0, 1542.0, 1335.0, 1225.0, 1409.0, 1618.0, 1705.0, 1752.0, 1821.0, 1653.0, 1500.0, 1441.0, 1430.0, 1599.0, 1804.0, 1863.0, 1914.0, 1640.0]),
        ("pageviews", &[3753.0, 4133.0, 4386.0, 4161.0, 3891.0, 3821.0, 3612.0, 3908.0, 4230.0, 4577.0, 4801.0, 4576.0, 4433.0, 3870.0, 3570.0, 3821.0, 4619.0, 4865.0, 4823.0, 4823.0, 4428.0]),
    ]);
    view! {
        <Card class="w-full max-w-2xl">
            <CardHeader>
                <CardTitle>"Users and pageviews"</CardTitle>
                <CardDescription>"Click a day to pin it, click again to release"</CardDescription>
            </CardHeader>
            <CardContent>
                <LineChart data=rows aria_label="Users and pageviews in October 2026">
                    <Grid horizontal=true />
                    <Line data_key="users" label="Users" />
                    <Line data_key="pageviews" label="Pageviews" stroke="var(--chart-3)" />
                    <XAxis />
                    <YAxis />
                    <ChartTooltip pinnable=true />
                </LineChart>
            </CardContent>
        </Card>
    }
}
// </tooltip-pinned>

// <tooltip-ring>
fn tooltip_ring() -> impl IntoView {
    let rows = Row::categories(&["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug"], &[("desktop", &[327.0, 431.0, 370.0, 255.0, 235.0, 361.0, 439.0, 398.0]), ("mobile", &[168.0, 259.0, 222.0, 136.0, 251.0, 320.0, 262.0, 189.0])]);
    view! {
        <Card class="w-full max-w-2xl">
            <CardHeader>
                <CardTitle>"Orders by month"</CardTitle>
                <CardDescription>"Hover a month"</CardDescription>
            </CardHeader>
            <CardContent>
                <BarChart data=rows aria_label="Desktop and mobile orders by month">
                    <Grid horizontal=true />
                    <Bar data_key="desktop" label="Desktop" />
                    <Bar data_key="mobile" label="Mobile" fill="var(--chart-3)" />
                    <BarXAxis />
                    <BarYAxis />
                    <ChartTooltip dot_variant=DotVariant::Ring />
                </BarChart>
            </CardContent>
        </Card>
    }
}
// </tooltip-ring>

// <tooltip-horizontal-crosshair>
fn tooltip_horizontal_crosshair() -> impl IntoView {
    // candles(n) is this page's sample data: n days of open, high, low, close and volume.
    let rows = candles(44);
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
// </tooltip-horizontal-crosshair>

// <tooltip-header>
fn tooltip_header() -> impl IntoView {
    // candles(n) is this gallery's sample data: n days of open, high, low, close and volume.
    let rows = candles(40);
    let panel = Callback::new(|(row, _): (Row, usize)| {
        let (open, close) = (row.get("open").unwrap_or(0.0), row.get("close").unwrap_or(0.0));
        let change = (close - open) / open * 100.0;
        view! {
            <TooltipHeader>{format_date_long(row.x)}</TooltipHeader>
            <div class="mb-1.5 border-t border-border"></div>
            <TooltipDetail label="Close" value=format!("${close:.2}") />
            <TooltipDetail label="Change" value=format!("{change:+.2}%") color={if change >= 0.0 { "oklch(0.72 0.19 150)" } else { "var(--destructive)" }} />
        }
        .into_any()
    });
    view! {
        <Card class="w-full max-w-2xl">
            <CardHeader>
                <CardTitle>"Daily price"</CardTitle>
                <CardDescription>"A panel with its own header"</CardDescription>
            </CardHeader>
            <CardContent>
                <CandlestickChart data=rows aria_label="Daily price with a custom tooltip">
                    <Grid horizontal=true />
                    <Candlestick />
                    <XAxis />
                    <YAxis />
                    <ChartTooltip content=panel class="min-w-40" />
                </CandlestickChart>
            </CardContent>
        </Card>
    }
}
// </tooltip-header>

// <tooltip-custom-indicator>
fn tooltip_custom_indicator() -> impl IntoView {
    /// A short bar on the axis under the hovered row, read from the chart's context.
    #[component]
    fn Underline() -> impl IntoView {
        let chart = use_chart();
        view! {
            <g class="pointer-events-none">
                {move || {
                    let index = chart.active.get()?;
                    let x = chart.rows().get(index).map(|row| chart.x(row.x))?;
                    let (_, height) = chart.plot();
                    Some(view! { <rect x={x - 14.0} y={height - 1.5} width="28" height="3" rx="1.5" fill="var(--chart-1)" /> })
                }}
            </g>
        }
    }
    let rows = Row::categories(&["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug"], &[("desktop", &[327.0, 431.0, 370.0, 255.0, 235.0, 361.0, 439.0, 398.0]), ("mobile", &[168.0, 259.0, 222.0, 136.0, 251.0, 320.0, 262.0, 189.0])]);
    view! {
        <Card class="w-full max-w-2xl">
            <CardHeader>
                <CardTitle>"Orders by month"</CardTitle>
                <CardDescription>"A bar under the hovered month"</CardDescription>
            </CardHeader>
            <CardContent>
                <LineChart data=rows aria_label="Desktop orders by month, with a custom hover indicator">
                    <Grid horizontal=true />
                    <Line data_key="desktop" label="Desktop" show_markers=true />
                    <Underline />
                    <XAxis />
                    <YAxis />
                    <ChartTooltip show_crosshair=false show_dots=false show_date_pill=false />
                </LineChart>
            </CardContent>
        </Card>
    }
}
// </tooltip-custom-indicator>
