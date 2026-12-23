//! Examples of Line Chart: one function each, between its markers.

use crate::site::Gallery;
use crate::ui::chart_frame::palette;
use crate::ui::button::{Button, Size, Variant};
use crate::ui::card::{Card, CardAction, CardContent, CardDescription, CardHeader, CardTitle};
use crate::ui::chart_frame::{ChartLegend, ChartLegendHoverProvider};
use crate::ui::chart_layers::{Background, Band, ChartMarkers, ChartPattern, Deadline, FillType, LinearGradient, ProjectionLine, SegmentBackground, SegmentLineFrom, SegmentLineTo, TrendLine, Weekends};
use crate::ui::chart_tools::{ChartBrushLayout, ChartExportButton, ChartZoom, ExportFormat};
use crate::ui::charts::{AxisSide, ChartMarker, ChartTooltip, Curve, DAY, DotVariant, Grid, Row, Status, TooltipRow, XAxis, YAxis, YDomain, compact, date, format_date, format_number, use_chart, weekday};
use crate::ui::composed_chart::{ComposedChart, ProfitLossLine};
use crate::ui::line_chart::{Line, LineChart, LineChartLoading};
use crate::ui::table::{Table, TableBody, TableCaption, TableCell, TableHead, TableHeader, TableRow};
use leptos::prelude::*;

pub const GALLERY: Gallery = Gallery {
    slug: "line-chart",
    title: "Line Chart",
    summary: "Line charts for trends over time: two scales, bands and forecasts, markers, legends, brushes and zoom, linked charts, deadlines and loading states.",
    examples: &[
        ("line-default", "Line Chart", "Line chart", "Two series over three weeks, with the crosshair, the dots and the date pill of the default tooltip."),
        ("line-dual-axis", "Line Chart with Dual Axis", "Line chart", "Revenue in dollars on the left axis and a conversion rate in percent on the right, each line on its own scale."),
        ("line-grid", "Line Chart with Grid", "Line chart", "One series over a dotted grid of rows and columns."),
        ("line-points", "Line Chart with Points", "Line chart", "A marker on every day, and a ring on the hovered one."),
        ("line-dashed", "Dashed Line Chart", "Line chart", "The last days of the line are dashed: they are still being counted."),
        ("line-markers", "Line Chart with Markers", "Line chart", "Deploys and incidents pinned to their dates. Two on one day share a marker and are both named in the tooltip."),
        ("line-legend", "Line Chart with Legend", "Line chart", "Three channels and a legend. Pointing at a legend row dims the other two lines."),
        ("line-time-range", "Line Chart with Time Range", "Line chart", "Buttons for the last 7, 30 or 90 days. The line is redrawn in place and the scale follows."),
        ("line-segment", "Line Chart with Segment Selection", "Line chart", "Drag across the plot to select days. The stretch is shaded between two guide lines and its total is printed."),
        ("line-brush", "Line Chart with Brush", "Line chart", "A year in a strip under the chart. Drag its window or the window's edges to set the range above."),
        ("line-linked-brush", "Line Chart with Linked Brush", "Line chart", "One strip sets the range of two charts, and hovering either shows the same day on both."),
        ("line-zoom", "Line Chart with Zoom and Pan", "Line chart", "A year of days. Hold Ctrl or Cmd and scroll to zoom, then drag to pan; a button resets the view."),
        ("line-synced", "Line Chart with Synced Cursors", "Line chart", "Three charts of one service stacked on a shared cursor: hover one and all three show that day."),
        ("line-table", "Line Chart with Linked Table", "Line chart", "A chart and a table of the same weeks. Hover a row to focus its week on the chart; hover the chart to highlight the row."),
        ("line-projection", "Line Chart with Projection", "Line chart", "Two dotted lines leave the last real day: one to the goal, one along the current trend."),
        ("line-projection-manual", "Line Chart with Manual Projection", "Line chart", "A dashed forecast through points you set yourself: three checkpoints after the last real week."),
        ("line-threshold", "Line Chart with Threshold", "Line chart", "Median and p95 latency against a target row drawn heavier than the grid. The p95 line is the thick one."),
        ("line-profit-loss", "Profit and Loss Line Chart", "Line chart", "One line, one color above zero and another below, changing where it crosses the baseline."),
        ("line-profit-loss-legend", "Profit and Loss Line Chart with Legend", "Line chart", "The same line with a legend naming its two colors."),
        ("line-band", "Line Chart with Band", "Line chart", "Three weeks of sales, then a forecast with a shaded band that widens with the uncertainty."),
        ("line-band-range", "Line Chart with Range Area", "Line chart", "Each day's low and high as a shaded band on its own, with no line through it."),
        ("line-band-ranges", "Line Chart with Band Ranges", "Line chart", "Two regions' median response time, each line inside its own fastest-to-slowest band of the same color."),
        ("line-band-bollinger", "Line Chart with Bollinger Bands", "Line chart", "A share price inside its 10-day Bollinger bands. The band starts on day 10, once there are enough closes to average."),
        ("line-band-fill", "Line Chart with Band Fill Types", "Line chart", "Buttons switch one band between a flat color, a gradient that fades downward and diagonal stripes."),
        ("line-band-fade", "Line Chart with Faded Band", "Line chart", "A band that fades out over its first and last fifth, under the line."),
        ("line-band-edges", "Line Chart with Band Edges", "Line chart", "A gradient band with a dotted upper edge and no lower one: the edge is a line of its own."),
        ("line-weekends", "Line Chart with Weekends", "Line chart", "A project's scope, started and completed issues, with every weekend shaded behind the lines."),
        ("line-deadline", "Line Chart with Deadline", "Line chart", "The due date as a line, and the days after it striped."),
        ("line-deadline-fills", "Line Chart with Deadline Fills", "Line chart", "The three fills for the days after a deadline, side by side: stripes, a gradient and a flat color."),
        ("line-date-highlights-brush", "Line Chart with Date Highlights and Brush", "Line chart", "A brushed year with weekends shaded and a launch date pinned. Narrow the window and the weekend stripes become readable."),
        ("line-glow", "Line Chart with Glow", "Line chart", "A glowing line over a backdrop of dots."),
        ("line-trend", "Line Chart with Trend Line", "Line chart", "Weekly sign-ups with their least-squares trend, switched between dashed, solid and solid with faded ends."),
        ("line-bollinger", "Line Chart with Bollinger Bands on a Floating Axis", "Line chart", "A daily close with its 10-day average and bands, read off a price axis on the right."),
        ("line-crosshair-point", "Line Chart with Point Crosshair", "Line chart", "The crosshair stops at the hovered point instead of running to the top of the plot."),
        ("line-fixed-scale", "Line Chart with Fixed Scale", "Line chart", "CPU use on a scale fixed at 0 to 100 percent, so the headroom above the line can be read."),
        ("line-straight", "Straight Line Chart", "Line chart", "Two series joined point to point with straight segments."),
        ("line-export", "Line Chart with Export", "Line chart", "Two buttons in the card's header save the chart as a PNG or an SVG, in the colors it has on screen."),
        ("line-large-data", "Line Chart with Large Data", "Line chart", "30,000 readings. The line is thinned to what the chart's width can show, so hover stays quick."),
        ("line-loading", "Line Chart Loading State", "Line chart", "A pulsing skeleton over a shimmering grid that hands over to the data in the same box."),
        ("chart-data-table", "Chart Data Table", "Line chart", "A button swaps the chart for a table of the same numbers, for readers who want the values."),
        ("line-loading-placeholder", "Line Chart Loading Placeholder", "Line chart", "A ready-made placeholder for a chart that has no rows yet: a skeleton line over a shimmering grid."),
        ("line-series-selector", "Interactive Line Chart", "Line chart", "Switch between two daily series and see their totals."),
        ("line-step", "Step Line Chart", "Line chart", "Each value holds until the next horizontal step."),
        ("line-custom-markers", "Line Chart with Custom Markers", "Line chart", "A diamond marks each reading."),
        ("line-colored-markers", "Line Chart with Colored Markers", "Line chart", "Point colors vary with the category."),
        ("line-value-labels", "Line Chart with Value Labels", "Line chart", "Values appear beside the points."),
        ("line-category-labels", "Line Chart with Custom Labels", "Line chart", "Each point displays the row's category."),
    ],
    source: include_str!("line_chart.rs"),
    render,
};

fn render(slug: &str) -> AnyView {
    match slug {
        "line-default" => line_default().into_any(),
        "line-dual-axis" => line_dual_axis().into_any(),
        "line-grid" => line_grid().into_any(),
        "line-points" => line_points().into_any(),
        "line-dashed" => line_dashed().into_any(),
        "line-markers" => line_markers().into_any(),
        "line-legend" => line_legend().into_any(),
        "line-time-range" => line_time_range().into_any(),
        "line-segment" => line_segment().into_any(),
        "line-brush" => line_brush().into_any(),
        "line-linked-brush" => line_linked_brush().into_any(),
        "line-zoom" => line_zoom().into_any(),
        "line-synced" => line_synced().into_any(),
        "line-table" => line_table().into_any(),
        "line-projection" => line_projection().into_any(),
        "line-projection-manual" => line_projection_manual().into_any(),
        "line-threshold" => line_threshold().into_any(),
        "line-profit-loss" => line_profit_loss().into_any(),
        "line-profit-loss-legend" => line_profit_loss_legend().into_any(),
        "line-band" => line_band().into_any(),
        "line-band-range" => line_band_range().into_any(),
        "line-band-ranges" => line_band_ranges().into_any(),
        "line-band-bollinger" => line_band_bollinger().into_any(),
        "line-band-fill" => line_band_fill().into_any(),
        "line-band-fade" => line_band_fade().into_any(),
        "line-band-edges" => line_band_edges().into_any(),
        "line-weekends" => line_weekends().into_any(),
        "line-deadline" => line_deadline().into_any(),
        "line-deadline-fills" => line_deadline_fills().into_any(),
        "line-date-highlights-brush" => line_date_highlights_brush().into_any(),
        "line-glow" => line_glow().into_any(),
        "line-trend" => line_trend().into_any(),
        "line-bollinger" => line_bollinger().into_any(),
        "line-crosshair-point" => line_crosshair_point().into_any(),
        "line-fixed-scale" => line_fixed_scale().into_any(),
        "line-straight" => line_straight().into_any(),
        "line-export" => line_export().into_any(),
        "line-large-data" => line_large_data().into_any(),
        "line-loading" => line_loading().into_any(),
        "chart-data-table" => chart_data_table().into_any(),
        "line-loading-placeholder" => line_loading_placeholder().into_any(),
        "line-series-selector" => line_series_selector().into_any(),
        "line-step" => line_step().into_any(),
        "line-custom-markers" => line_custom_markers().into_any(),
        "line-colored-markers" => line_colored_markers().into_any(),
        "line-value-labels" => line_value_labels().into_any(),
        "line-category-labels" => line_category_labels().into_any(),
        _ => ().into_any(),
    }
}

// <line-series-selector>
fn line_series_selector() -> impl IntoView {
    let activity: [(&str, [f64; 8]); 2] = [
        ("Requests", [37.0, 42.0, 33.0, 48.0, 46.0, 52.0, 59.0, 51.0]),
        ("Responses", [34.0, 35.0, 40.0, 39.0, 51.0, 47.0, 53.0, 61.0]),
    ];
    let active = RwSignal::new(0_usize);
    let rows = Signal::derive(move || Row::daily((2026, 6, 1), &[("count", &activity[active.get()].1)]));
    view! {
        <div class="grid w-full max-w-2xl gap-4">
            <div class="flex flex-wrap gap-2" role="group" aria-label="Support activity">
                {activity.into_iter().enumerate().map(|(index, (name, values))| view! {
                    <button type="button" class="rounded-md border border-border px-3 py-2 text-sm aria-pressed:bg-muted" aria-pressed=move || (active.get() == index).to_string() on:click=move |_| active.set(index)>
                        {format!("{name} · {:.0}", values.iter().sum::<f64>())}
                    </button>
                }).collect_view()}
            </div>
            <LineChart data=rows aria_label="Daily support activity for the selected series">
                <Grid horizontal=true />
                <Line data_key="count" label="Count" />
                <XAxis />
                <ChartTooltip />
            </LineChart>
        </div>
    }
}
// </line-series-selector>

// <line-step>
fn line_step() -> impl IntoView {
    let rows = Row::categories(&["Jan", "Feb", "Mar", "Apr", "May", "Jun"], &[("tickets", &[38.0, 65.0, 49.0, 78.0, 61.0, 92.0])]);
    view! {
        <LineChart data=rows class="max-w-2xl" x_domain=Some((-0.2, 5.2)) aria_label="Monthly ticket counts as steps">
            <Grid horizontal=true />
            <Line data_key="tickets" label="Tickets" curve=Curve::Step />
            <XAxis />
            <ChartTooltip show_label=false />
        </LineChart>
    }
}
// </line-step>

// <line-custom-markers>
fn line_custom_markers() -> impl IntoView {
    let rows = Row::categories(&["Jan", "Feb", "Mar", "Apr", "May", "Jun"], &[("tickets", &[38.0, 65.0, 49.0, 78.0, 61.0, 92.0])]);
    view! {
        <LineChart data=rows class="max-w-2xl" x_domain=Some((-0.2, 5.2)) aria_label="Monthly ticket counts with diamond markers">
            <Grid horizontal=true />
            <Line data_key="tickets" label="Tickets" point_marker=Callback::new(|_: Row| view! {
                <path d="M0,-6L6,0L0,6L-6,0Z" fill="var(--background)" stroke="var(--chart-1)" stroke-width="2" />
            }.into_any()) />
            <XAxis />
            <ChartTooltip show_label=false />
        </LineChart>
    }
}
// </line-custom-markers>

// <line-colored-markers>
fn line_colored_markers() -> impl IntoView {
    let rows = Row::categories(&["Jan", "Feb", "Mar", "Apr", "May", "Jun"], &[("tickets", &[38.0, 65.0, 49.0, 78.0, 61.0, 92.0])]);
    view! {
        <LineChart data=rows class="max-w-2xl" x_domain=Some((-0.2, 5.2)) aria_label="Monthly ticket counts with per-category marker colors">
            <Grid horizontal=true />
            <Line data_key="tickets" label="Tickets" point_marker=Callback::new(|row: Row| view! {
                <circle r="5" fill=palette(row.x as usize) stroke="var(--background)" stroke-width="1.5" />
            }.into_any()) />
            <XAxis />
            <ChartTooltip show_label=false />
        </LineChart>
    }
}
// </line-colored-markers>

// <line-value-labels>
fn line_value_labels() -> impl IntoView {
    let rows = Row::categories(&["Jan", "Feb", "Mar", "Apr", "May", "Jun"], &[("tickets", &[38.0, 65.0, 49.0, 78.0, 61.0, 92.0])]);
    view! {
        <LineChart data=rows class="max-w-2xl" x_domain=Some((-0.2, 5.2)) aria_label="Monthly ticket counts with numeric point labels">
            <Grid horizontal=true />
            <Line data_key="tickets" label="Tickets" show_markers=true point_label=Callback::new(|row: Row| format_number(row.get("tickets").unwrap_or_default())) />
            <XAxis />
            <ChartTooltip show_label=false />
        </LineChart>
    }
}
// </line-value-labels>

// <line-category-labels>
fn line_category_labels() -> impl IntoView {
    let rows = Row::categories(&["Jan", "Feb", "Mar", "Apr", "May", "Jun"], &[("tickets", &[38.0, 65.0, 49.0, 78.0, 61.0, 92.0])]);
    view! {
        <LineChart data=rows class="max-w-2xl" x_domain=Some((-0.2, 5.2)) aria_label="Monthly ticket counts with category labels at each point">
            <Grid horizontal=true />
            <Line data_key="tickets" label="Tickets" show_markers=true point_label=Callback::new(|row: Row| row.label) />
            <XAxis />
            <ChartTooltip show_label=false />
        </LineChart>
    }
}
// </line-category-labels>


/// A year of daily visitors and sign-ups, the same every time.
#[allow(dead_code)]
fn year() -> Vec<Row> {
    (0..365)
        .map(|i| {
            let t = i as f64;
            let visitors = 1400.0 + 2.4 * t + 320.0 * (t / 58.0).sin() + 150.0 * (t * 0.9).sin() + 90.0 * (t * 2.3).cos();
            Row::at(date(2026, 1, 1) + t * DAY, &[("visitors", visitors), ("signups", visitors * (0.031 + 0.006 * (t / 40.0).cos()))])
        })
        .collect()
}

/// A moving average of the last `n` values and its bands, two standard
/// deviations either side. There is none until `n` values have been seen.
#[allow(dead_code)]
fn bollinger(values: &[f64], n: usize) -> Vec<Option<(f64, f64, f64)>> {
    (0..values.len())
        .map(|i| {
            (i + 1 >= n).then(|| {
                let window = &values[i + 1 - n..=i];
                let mean = window.iter().sum::<f64>() / n as f64;
                let spread = (window.iter().map(|value| (value - mean).powi(2)).sum::<f64>() / n as f64).sqrt();
                (mean, mean - 2.0 * spread, mean + 2.0 * spread)
            })
        })
        .collect()
}

/// Daily closes with their 10-day average and bands, where there are any yet.
#[allow(dead_code)]
fn with_bollinger(closes: &[f64]) -> Vec<Row> {
    closes
        .iter()
        .zip(bollinger(closes, 10))
        .enumerate()
        .map(|(i, (close, band))| {
            let row = Row::at(date(2026, 9, 1) + i as f64 * DAY, &[("close", *close)]);
            match band {
                Some((mean, low, high)) => row.with("average", mean).with("low", low).with("high", high),
                None => row,
            }
        })
        .collect()
}

// <line-default>
fn line_default() -> impl IntoView {
    let rows = Row::daily((2026, 10, 1), &[
        ("users", &[1470.0, 1547.0, 1703.0, 1588.0, 1542.0, 1335.0, 1225.0, 1409.0, 1618.0, 1705.0, 1752.0, 1821.0, 1653.0, 1500.0, 1441.0, 1430.0, 1599.0, 1804.0, 1863.0, 1914.0, 1640.0]),
        ("pageviews", &[3753.0, 4133.0, 4386.0, 4161.0, 3891.0, 3821.0, 3612.0, 3908.0, 4230.0, 4577.0, 4801.0, 4576.0, 4433.0, 3870.0, 3570.0, 3821.0, 4619.0, 4865.0, 4823.0, 4823.0, 4428.0]),
    ]);
    view! {
        <Card class="w-full max-w-2xl">
            <CardHeader>
                <CardTitle>"Line Chart"</CardTitle>
                <CardDescription>"Users and pageviews, October 2026"</CardDescription>
            </CardHeader>
            <CardContent>
                <LineChart data=rows aria_label="Users and pageviews in October 2026">
                    <Grid horizontal=true />
                    <Line data_key="users" label="Users" />
                    <Line data_key="pageviews" label="Pageviews" stroke="var(--chart-3)" />
                    <XAxis />
                    <YAxis />
                    <ChartTooltip />
                </LineChart>
            </CardContent>
        </Card>
    }
}
// </line-default>

// <line-dual-axis>
fn line_dual_axis() -> impl IntoView {
    let rows = Row::daily((2026, 10, 1), &[
        ("revenue", &[18074.0, 21093.0, 21824.0, 21774.0, 21451.0, 17763.0, 17211.0, 16610.0, 17932.0, 20274.0, 24090.0, 23961.0, 23942.0, 22565.0, 21460.0, 19265.0, 18342.0, 20652.0]),
        ("conversion", &[3.0, 3.5, 3.7, 3.3, 2.7, 2.8, 3.3, 3.6, 3.7, 3.1, 2.9, 3.0, 3.2, 4.0, 4.0, 3.3, 3.1, 3.0]),
    ]);
    view! {
        <Card class="w-full max-w-2xl">
            <CardHeader>
                <CardTitle>"Revenue and conversion"</CardTitle>
                <CardDescription>"Dollars on the left, percent on the right"</CardDescription>
            </CardHeader>
            <CardContent>
                <LineChart data=rows aria_label="Revenue and conversion rate">
                    <Grid horizontal=true />
                    <Line data_key="revenue" label="Revenue" />
                    <Line data_key="conversion" label="Conversion" stroke="var(--chart-4)" y_axis_id="right" />
                    <XAxis />
                    <YAxis format_value=|value| format!("${}", compact(value)) />
                    <YAxis y_axis_id="right" orientation=AxisSide::Right format_value=|value| format!("{value:.1}%") />
                    <ChartTooltip />
                </LineChart>
            </CardContent>
        </Card>
    }
}
// </line-dual-axis>

// <line-grid>
fn line_grid() -> impl IntoView {
    let rows = Row::daily((2026, 10, 1), &[
        ("visitors", &[1470.0, 1547.0, 1703.0, 1588.0, 1542.0, 1335.0, 1225.0, 1409.0, 1618.0, 1705.0, 1752.0, 1821.0, 1653.0, 1500.0, 1441.0, 1430.0, 1599.0, 1804.0, 1863.0, 1914.0, 1640.0]),
    ]);
    view! {
        <Card class="w-full max-w-2xl">
            <CardHeader>
                <CardTitle>"Visitors"</CardTitle>
                <CardDescription>"A dotted grid both ways"</CardDescription>
            </CardHeader>
            <CardContent>
                <LineChart data=rows aria_label="Daily visitors over a dotted grid">
                    <Grid horizontal=true vertical=true stroke_dasharray="1 4" />
                    <Line data_key="visitors" label="Visitors" />
                    <XAxis />
                    <YAxis />
                    <ChartTooltip />
                </LineChart>
            </CardContent>
        </Card>
    }
}
// </line-grid>

// <line-points>
fn line_points() -> impl IntoView {
    let rows = Row::daily((2026, 10, 1), &[
        ("orders", &[224.0, 297.0, 274.0, 242.0, 213.0, 259.0, 308.0, 285.0, 227.0, 248.0, 277.0, 341.0, 319.0, 266.0]),
    ]);
    view! {
        <Card class="w-full max-w-2xl">
            <CardHeader>
                <CardTitle>"Orders"</CardTitle>
                <CardDescription>"A point per day"</CardDescription>
            </CardHeader>
            <CardContent>
                <LineChart data=rows aria_label="Orders per day, a point on each">
                    <Grid horizontal=true />
                    <Line data_key="orders" label="Orders" show_markers=true />
                    <XAxis />
                    <YAxis />
                    <ChartTooltip dot_variant=DotVariant::Ring dot_size=6.0 />
                </LineChart>
            </CardContent>
        </Card>
    }
}
// </line-points>

// <line-dashed>
fn line_dashed() -> impl IntoView {
    let rows = Row::daily((2026, 10, 1), &[("signups", &[328.0, 355.0, 379.0, 323.0, 301.0, 283.0, 284.0, 341.0, 359.0, 380.0, 357.0, 330.0, 291.0, 292.0, 343.0, 396.0, 383.0])]);
    view! {
        <Card class="w-full max-w-2xl">
            <CardHeader>
                <CardTitle>"Sign-ups"</CardTitle>
                <CardDescription>"The last four days are still being counted"</CardDescription>
            </CardHeader>
            <CardContent>
                <LineChart data=rows aria_label="Daily sign-ups, the last four days provisional">
                    <Grid horizontal=true />
                    <Line data_key="signups" label="Sign-ups" dash_from_index=13 />
                    <XAxis />
                    <YAxis />
                    <ChartTooltip />
                </LineChart>
            </CardContent>
        </Card>
    }
}
// </line-dashed>

// <line-markers>
fn line_markers() -> impl IntoView {
    let rows = Row::daily((2026, 10, 1), &[("requests", &[8385.0, 9664.0, 9978.0, 8695.0, 8573.0, 6947.0, 8152.0, 9293.0, 9523.0, 10404.0, 9978.0, 8259.0, 7794.0, 8436.0, 9481.0, 10520.0, 11083.0, 9866.0, 9151.0, 8608.0, 8106.0])]);
    let events = vec![
        ChartMarker { x: date(2026, 10, 4), label: "v2.4 deployed".to_string(), icon: "D", color: "var(--chart-1)" },
        ChartMarker { x: date(2026, 10, 11), label: "Checkout outage".to_string(), icon: "!", color: "var(--destructive)" },
        ChartMarker { x: date(2026, 10, 11), label: "Hotfix deployed".to_string(), icon: "D", color: "var(--chart-1)" },
        ChartMarker { x: date(2026, 10, 17), label: "Pricing page launched".to_string(), icon: "L", color: "var(--chart-3)" },
    ];
    view! {
        <Card class="w-full max-w-2xl">
            <CardHeader>
                <CardTitle>"Deploys and incidents"</CardTitle>
                <CardDescription>"Requests per day, with what happened"</CardDescription>
            </CardHeader>
            <CardContent>
                <LineChart data=rows aria_label="Requests per day with deploys and incidents marked">
                    <Grid horizontal=true />
                    <ChartMarkers items=events />
                    <Line data_key="requests" label="Requests" />
                    <XAxis />
                    <YAxis />
                    <ChartTooltip />
                </LineChart>
            </CardContent>
        </Card>
    }
}
// </line-markers>

// <line-legend>
fn line_legend() -> impl IntoView {
    let rows = Row::daily((2026, 10, 1), &[
        ("organic", &[802.0, 920.0, 922.0, 903.0, 899.0, 741.0, 775.0, 795.0, 879.0, 960.0, 1073.0, 957.0, 889.0, 827.0, 862.0, 875.0, 927.0, 1066.0, 1117.0, 1063.0, 983.0]),
        ("paid", &[516.0, 595.0, 610.0, 519.0, 457.0, 505.0, 573.0, 674.0, 665.0, 583.0, 516.0, 502.0, 617.0, 661.0, 636.0, 573.0, 566.0, 545.0, 589.0, 692.0, 686.0]),
        ("referral", &[277.0, 284.0, 298.0, 289.0, 304.0, 234.0, 203.0, 191.0, 241.0, 297.0, 298.0, 315.0, 307.0, 286.0, 265.0, 223.0, 258.0, 230.0, 281.0, 319.0, 371.0]),
    ]);
    let hover = RwSignal::new(None::<usize>);
    // A line steps back while another one's legend row is hovered.
    let dim = move |index: usize| move || if hover.get().is_some_and(|hovered| hovered != index) { 0.2 } else { 1.0 };
    view! {
        <ChartLegendHoverProvider hover=hover>
            <Card class="w-full max-w-2xl">
                <CardHeader>
                    <CardTitle>"Visits by channel"</CardTitle>
                    <CardDescription>"Point at a channel in the legend"</CardDescription>
                </CardHeader>
                <CardContent>
                    <LineChart data=rows aria_label="Visits per day by channel">
                        <Grid horizontal=true />
                        <g opacity=dim(0) style="transition:opacity 150ms"><Line data_key="organic" label="Organic" /></g>
                        <g opacity=dim(1) style="transition:opacity 150ms"><Line data_key="paid" label="Paid" stroke="var(--chart-3)" /></g>
                        <g opacity=dim(2) style="transition:opacity 150ms"><Line data_key="referral" label="Referral" stroke="var(--chart-5)" /></g>
                        <XAxis />
                        <YAxis />
                        <ChartTooltip />
                    </LineChart>
                    <ChartLegend class="mt-3 justify-center" items=vec![("Organic".to_string(), "var(--chart-1)".to_string()), ("Paid".to_string(), "var(--chart-3)".to_string()), ("Referral".to_string(), "var(--chart-5)".to_string())] />
                </CardContent>
            </Card>
        </ChartLegendHoverProvider>
    }
}
// </line-legend>

// <line-time-range>
fn line_time_range() -> impl IntoView {
    let all = Signal::stored(Row::daily((2026, 7, 4), &[
        ("users", &[1298.0, 1466.0, 1561.0, 1484.0, 1585.0, 1320.0, 1334.0, 1236.0, 1051.0, 1167.0, 1296.0, 1328.0, 1492.0, 1640.0, 1660.0, 1604.0, 1537.0, 1316.0, 1264.0, 1230.0, 1125.0, 1277.0, 1470.0, 1540.0, 1596.0, 1647.0, 1575.0, 1599.0, 1423.0, 1341.0, 1280.0, 1239.0, 1323.0, 1523.0, 1634.0, 1707.0, 1828.0, 1760.0, 1590.0, 1437.0, 1431.0, 1350.0, 1288.0, 1400.0, 1606.0, 1703.0, 1805.0, 1865.0, 1844.0, 1621.0, 1476.0, 1346.0, 1390.0, 1349.0, 1418.0, 1645.0, 1720.0, 1783.0, 1947.0, 1774.0, 1790.0, 1629.0, 1563.0, 1430.0, 1394.0, 1592.0, 1644.0, 1788.0, 1910.0, 1930.0, 1945.0, 1735.0, 1726.0, 1485.0, 1555.0, 1458.0, 1546.0, 1809.0, 1938.0, 2049.0, 1970.0, 1928.0, 1910.0, 1727.0, 1692.0, 1585.0, 1664.0, 1631.0, 1898.0, 1888.0]),
    ]));
    let days = RwSignal::new(30usize);
    let rows = Signal::derive(move || all.with(|all| all[all.len() - days.get()..].to_vec()));
    view! {
        <Card class="w-full max-w-2xl">
            <CardHeader>
                <CardTitle>"Active users"</CardTitle>
                <CardDescription>"Pick a range"</CardDescription>
                <CardAction>
                    <div class="flex gap-1">
                        <Button variant=Variant::Outline size=Size::Sm on:click=move |_| days.set(7)>"7d"</Button>
                        <Button variant=Variant::Outline size=Size::Sm on:click=move |_| days.set(30)>"30d"</Button>
                        <Button variant=Variant::Outline size=Size::Sm on:click=move |_| days.set(90)>"90d"</Button>
                    </div>
                </CardAction>
            </CardHeader>
            <CardContent>
                <LineChart data=rows aria_label="Active users over the chosen range">
                    <Grid horizontal=true />
                    <Line data_key="users" label="Active users" animate=false />
                    <XAxis />
                    <YAxis />
                    <ChartTooltip />
                </LineChart>
            </CardContent>
        </Card>
    }
}
// </line-time-range>

// <line-segment>
fn line_segment() -> impl IntoView {
    /// Prints the selection's total in the plot's corner.
    #[component]
    fn Total() -> impl IntoView {
        let chart = use_chart();
        chart.overlay(move || {
            view! {
                <p class="absolute right-3 top-0 text-xs text-muted-foreground">
                    {move || {
                        let rows = chart.selected();
                        if rows.is_empty() {
                            "Nothing selected".to_string()
                        } else {
                            format!("{} days, {} visitors", rows.len(), format_number(rows.iter().filter_map(|row| row.get("visitors")).sum()))
                        }
                    }}
                </p>
            }
            .into_any()
        });
    }
    let rows = Row::daily((2026, 10, 1), &[("visitors", &[1405.0, 1770.0, 1770.0, 1753.0, 1442.0, 1300.0, 1371.0, 1524.0, 1690.0, 1955.0, 1712.0, 1603.0, 1414.0, 1460.0, 1598.0, 1945.0, 2027.0, 1879.0, 1664.0, 1489.0, 1508.0, 1710.0, 2046.0, 2096.0])]);
    view! {
        <Card class="w-full max-w-2xl">
            <CardHeader>
                <CardTitle>"Visitors"</CardTitle>
                <CardDescription>"Drag across the chart"</CardDescription>
            </CardHeader>
            <CardContent>
                <LineChart data=rows aria_label="Daily visitors; drag to total a range">
                    <Grid horizontal=true />
                    <SegmentBackground />
                    <SegmentLineFrom />
                    <SegmentLineTo />
                    <Line data_key="visitors" label="Visitors" />
                    <Total />
                    <XAxis />
                    <YAxis />
                    <ChartTooltip />
                </LineChart>
            </CardContent>
        </Card>
    }
}
// </line-segment>

// <line-brush>
fn line_brush() -> impl IntoView {
    let rows = Signal::stored(year());
    view! {
        <Card class="w-full max-w-2xl">
            <CardHeader>
                <CardTitle>"A year of visitors"</CardTitle>
                <CardDescription>"Drag the window in the strip, or its edges"</CardDescription>
            </CardHeader>
            <CardContent>
                <ChartBrushLayout data=rows data_key="visitors">
                    <LineChart data=rows aria_label="Daily visitors over a year, with a brush">
                        <Grid horizontal=true />
                        <Line data_key="visitors" label="Visitors" animate=false />
                        <XAxis />
                        <YAxis />
                        <ChartTooltip />
                    </LineChart>
                </ChartBrushLayout>
            </CardContent>
        </Card>
    }
}
// </line-brush>

// <line-linked-brush>
fn line_linked_brush() -> impl IntoView {
    let rows = Signal::stored(year());
    view! {
        <Card class="w-full max-w-2xl">
            <CardHeader>
                <CardTitle>"Visitors and sign-ups"</CardTitle>
                <CardDescription>"One brush, two charts, one cursor"</CardDescription>
            </CardHeader>
            <CardContent>
                <ChartBrushLayout data=rows data_key="visitors">
                    <div class="grid gap-4">
                        <LineChart data=rows sync_id="line-linked-brush" aspect_ratio="4 / 1" aria_label="Daily visitors">
                            <Grid horizontal=true />
                            <Line data_key="visitors" label="Visitors" animate=false />
                            <YAxis />
                            <ChartTooltip show_date_pill=false />
                        </LineChart>
                        <LineChart data=rows sync_id="line-linked-brush" aspect_ratio="4 / 1" aria_label="Daily sign-ups">
                            <Grid horizontal=true />
                            <Line data_key="signups" label="Sign-ups" stroke="var(--chart-3)" animate=false />
                            <XAxis />
                            <YAxis />
                            <ChartTooltip />
                        </LineChart>
                    </div>
                </ChartBrushLayout>
            </CardContent>
        </Card>
    }
}
// </line-linked-brush>

// <line-zoom>
fn line_zoom() -> impl IntoView {
    let rows = year();
    view! {
        <Card class="w-full max-w-2xl">
            <CardHeader>
                <CardTitle>"A year of visitors"</CardTitle>
                <CardDescription>"Ctrl or Cmd and the wheel zooms; drag to pan"</CardDescription>
            </CardHeader>
            <CardContent>
                <LineChart data=rows aria_label="Daily visitors over a year, zoomable">
                    <Grid horizontal=true />
                    <Line data_key="visitors" label="Visitors" animate=false />
                    <ChartZoom />
                    <XAxis />
                    <YAxis />
                    <ChartTooltip />
                </LineChart>
            </CardContent>
        </Card>
    }
}
// </line-zoom>

// <line-synced>
fn line_synced() -> impl IntoView {
    let rows = Signal::stored(Row::daily((2026, 10, 1), &[
        ("latency", &[183.0, 203.0, 215.0, 171.0, 151.0, 141.0, 166.0, 217.0, 223.0, 176.0, 136.0, 155.0, 185.0, 218.0, 217.0, 168.0, 134.0, 139.0, 171.0, 221.0, 201.0]),
        ("errors", &[13.0, 22.0, 16.0, 8.0, 13.0, 24.0, 16.0, 4.0, 14.0, 20.0, 15.0, 6.0, 12.0, 25.0, 16.0, 4.0, 16.0, 23.0, 13.0, 8.0, 11.0]),
        ("requests", &[5016.0, 5718.0, 6000.0, 5405.0, 4728.0, 4595.0, 4681.0, 5548.0, 6176.0, 6307.0, 5891.0, 5003.0, 4778.0, 4692.0, 5193.0, 6002.0, 6697.0, 6040.0, 4998.0, 4684.0, 4806.0]),
    ]));
    view! {
        <Card class="w-full max-w-2xl">
            <CardHeader>
                <CardTitle>"Checkout service"</CardTitle>
                <CardDescription>"Latency, errors and throughput on one cursor"</CardDescription>
            </CardHeader>
            <CardContent class="grid gap-3">
                {[("latency", "Latency (ms)", "var(--chart-1)"), ("errors", "Errors", "var(--destructive)"), ("requests", "Requests", "var(--chart-3)")]
                    .into_iter()
                    .enumerate()
                    .map(|(i, (key, name, color))| {
                        view! {
                            <LineChart data=rows sync_id="line-synced" aspect_ratio="5 / 1" aria_label=format!("{name} per day")>
                                <Grid horizontal=true num_ticks_rows=2 />
                                <Line data_key=key label=name stroke=color stroke_width=1.5 />
                                {(i == 2).then(|| view! { <XAxis /> })}
                                <YAxis num_ticks=2 />
                                <ChartTooltip show_date_pill={i == 2} />
                            </LineChart>
                        }
                    })
                    .collect_view()}
            </CardContent>
        </Card>
    }
}
// </line-synced>

// <line-table>
fn line_table() -> impl IntoView {
    let rows = Signal::stored(Row::every(date(2026, 9, 7), 7.0 * DAY, &[("signups", &[434.0, 506.0, 471.0, 372.0, 480.0, 574.0, 506.0, 479.0])]));
    let active = RwSignal::new(None::<usize>);
    view! {
        <Card class="@container w-full max-w-3xl">
            <CardHeader>
                <CardTitle>"Weekly sign-ups"</CardTitle>
                <CardDescription>"The chart and the table share one hovered week"</CardDescription>
            </CardHeader>
            <CardContent class="grid items-start gap-6 @xl:grid-cols-[1fr_13rem]">
                <LineChart data=rows active_index=active aria_label="Sign-ups per week">
                    <Grid horizontal=true />
                    <Line data_key="signups" label="Sign-ups" show_markers=true />
                    <XAxis />
                    <YAxis />
                    <ChartTooltip />
                </LineChart>
                <table class="w-full text-sm">
                    <tbody>
                        {rows
                            .get()
                            .into_iter()
                            .enumerate()
                            .map(|(i, row)| {
                                view! {
                                    <tr
                                        class={move || if active.get() == Some(i) { "bg-muted" } else { "" }}
                                        on:mouseenter=move |_| active.set(Some(i))
                                        on:mouseleave=move |_| active.set(None)
                                    >
                                        <td class="rounded-l-md px-2 py-1 text-muted-foreground">{row.name()}</td>
                                        <td class="rounded-r-md px-2 py-1 text-right font-medium tabular-nums">{format_number(row.get("signups").unwrap_or(0.0))}</td>
                                    </tr>
                                }
                            })
                            .collect_view()}
                    </tbody>
                </table>
            </CardContent>
        </Card>
    }
}
// </line-table>

// <line-projection>
fn line_projection() -> impl IntoView {
    let rows: Vec<Row> = (0..28)
        .map(|i| {
            let (day, t) = (date(2026, 10, 1) + i as f64 * DAY, i as f64);
            if i <= 20 {
                Row::at(day, &[("users", 2100.0 + 42.0 * t + 130.0 * (t / 2.6).sin())])
            } else {
                Row::at(day, &[("goal", 2990.0 + 115.0 * (t - 20.0)), ("trend", 2990.0 + 42.0 * (t - 20.0))])
            }
        })
        .collect();
    view! {
        <Card class="w-full max-w-2xl">
            <CardHeader>
                <CardTitle>"Active users"</CardTitle>
                <CardDescription>"Where the goal is, and where the trend leads"</CardDescription>
            </CardHeader>
            <CardContent>
                <LineChart data=rows aria_label="Active users with a goal and a trend projected a week ahead">
                    <Grid horizontal=true />
                    <Line data_key="users" label="Users" />
                    <ProjectionLine data_key="goal" from_key="users" stroke="var(--chart-3)" />
                    <ProjectionLine data_key="trend" from_key="users" />
                    <XAxis />
                    <YAxis />
                    <ChartTooltip />
                </LineChart>
            </CardContent>
        </Card>
    }
}
// </line-projection>

// <line-projection-manual>
fn line_projection_manual() -> impl IntoView {
    let mut rows = Row::every(date(2026, 8, 3), 7.0 * DAY, &[("deals", &[18.0, 22.0, 21.0, 27.0, 31.0, 30.0, 36.0])]);
    // The forecast is yours: a row per checkpoint, under its own key.
    for (week, plan) in [(8.0, 39.0), (10.0, 46.0), (13.0, 52.0)] {
        rows.push(Row::at(date(2026, 8, 3) + week * 7.0 * DAY, &[("plan", plan)]));
    }
    view! {
        <Card class="w-full max-w-2xl">
            <CardHeader>
                <CardTitle>"Pipeline"</CardTitle>
                <CardDescription>"Three checkpoints ahead, set by hand"</CardDescription>
            </CardHeader>
            <CardContent>
                <LineChart data=rows aria_label="Deals per week with a planned forecast">
                    <Grid horizontal=true />
                    <Line data_key="deals" label="Deals" show_markers=true />
                    <ProjectionLine data_key="plan" from_key="deals" dash_array="6 5" stroke_width=1.5 />
                    <XAxis />
                    <YAxis />
                    <ChartTooltip />
                </LineChart>
            </CardContent>
        </Card>
    }
}
// </line-projection-manual>

// <line-threshold>
fn line_threshold() -> impl IntoView {
    let rows = Row::daily((2026, 10, 1), &[
        ("median", &[136.0, 159.0, 154.0, 144.0, 139.0, 111.0, 127.0, 139.0, 155.0, 156.0, 158.0, 121.0, 111.0, 118.0, 147.0, 158.0, 154.0, 151.0, 134.0, 116.0, 119.0]),
        ("p95", &[269.0, 337.0, 315.0, 211.0, 239.0, 245.0, 348.0, 330.0, 215.0, 223.0, 292.0, 315.0, 302.0, 249.0, 225.0, 281.0, 351.0, 299.0, 247.0, 230.0, 245.0]),
    ]);
    view! {
        <Card class="w-full max-w-2xl">
            <CardHeader>
                <CardTitle>"Latency"</CardTitle>
                <CardDescription>"Against a 300 ms target"</CardDescription>
            </CardHeader>
            <CardContent>
                <LineChart data=rows y_domains=vec![("left", YDomain::Fixed(0.0, 400.0))] aria_label="Median and p95 latency against a 300 millisecond target">
                    <Grid horizontal=true row_tick_values=vec![0.0, 100.0, 200.0, 300.0, 400.0] highlight_row_values=vec![300.0] highlight_row_stroke="var(--destructive)" />
                    <Line data_key="median" label="Median" stroke="var(--chart-3)" stroke_width=1.5 />
                    <Line data_key="p95" label="p95" stroke_width=3.0 />
                    <XAxis />
                    <YAxis format_value=|value| format!("{value:.0} ms") width=48.0 />
                    <ChartTooltip format_value=|value| format!("{value:.0} ms") />
                </LineChart>
            </CardContent>
        </Card>
    }
}
// </line-threshold>

// <line-profit-loss>
fn line_profit_loss() -> impl IntoView {
    let rows = Row::categories(
        &["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"],
        &[("result", &[-18000.0, -12500.0, -4200.0, 3800.0, 9600.0, 6100.0, -2400.0, -7900.0, 1200.0, 11400.0, 17800.0, 14300.0])],
    );
    view! {
        <Card class="w-full max-w-2xl">
            <CardHeader>
                <CardTitle>"Monthly result"</CardTitle>
                <CardDescription>"Above and below break-even"</CardDescription>
            </CardHeader>
            <CardContent>
                <ComposedChart data=rows aria_label="Monthly profit or loss">
                    <Grid horizontal=true highlight_row_values=vec![0.0] />
                    <ProfitLossLine data_key="result" label="Result" />
                    <XAxis />
                    <YAxis format_value=|value| format!("${}", compact(value)) />
                    <ChartTooltip />
                </ComposedChart>
            </CardContent>
        </Card>
    }
}
// </line-profit-loss>

// <line-profit-loss-legend>
fn line_profit_loss_legend() -> impl IntoView {
    let rows = Row::every(date(2026, 7, 6), 7.0 * DAY, &[("net", &[4200.0, 2600.0, -800.0, -2400.0, -1500.0, 900.0, 3100.0, 3800.0, 1200.0, -600.0, -1900.0, 700.0, 2900.0, 4400.0])]);
    view! {
        <Card class="w-full max-w-2xl">
            <CardHeader>
                <CardTitle>"Cash flow"</CardTitle>
                <CardDescription>"Net per week, with a legend for the two signs"</CardDescription>
            </CardHeader>
            <CardContent>
                <ComposedChart data=rows aria_label="Weekly net cash flow, above and below zero">
                    <Grid horizontal=true highlight_row_values=vec![0.0] />
                    <ProfitLossLine data_key="net" label="Net" stroke_width=2.5 />
                    <XAxis />
                    <YAxis format_value=|value| format!("${}", compact(value)) />
                    <ChartTooltip />
                </ComposedChart>
                <ChartLegend class="mt-3 justify-center" items=vec![("Profit".to_string(), "var(--chart-positive, oklch(0.72 0.19 150))".to_string()), ("Loss".to_string(), "var(--chart-negative, var(--destructive))".to_string())] />
            </CardContent>
        </Card>
    }
}
// </line-profit-loss-legend>

// <line-band>
fn line_band() -> impl IntoView {
    let rows: Vec<Row> = (0..30)
        .map(|i| {
            let (day, t) = (date(2026, 10, 1) + i as f64 * DAY, i as f64);
            let middle = 4200.0 + 95.0 * t;
            let sales = middle + 380.0 * (t / 3.0).sin();
            match i {
                0..=20 => Row::at(day, &[("revenue", sales)]),
                // The band opens on the last day of real data.
                21 => Row::at(day, &[("revenue", sales), ("low", sales), ("high", sales)]),
                _ => Row::at(day, &[("forecast", middle), ("low", middle - 150.0 * (t - 21.0)), ("high", middle + 150.0 * (t - 21.0))]),
            }
        })
        .collect();
    view! {
        <Card class="w-full max-w-2xl">
            <CardHeader>
                <CardTitle>"Revenue forecast"</CardTitle>
                <CardDescription>"Three weeks of sales and eight days ahead"</CardDescription>
            </CardHeader>
            <CardContent>
                <LineChart data=rows aria_label="Revenue with an eight day forecast">
                    <Grid horizontal=true />
                    <Band lower_key="low" upper_key="high" />
                    <Line data_key="revenue" label="Revenue" />
                    <ProjectionLine data_key="forecast" from_key="revenue" />
                    <XAxis />
                    <YAxis />
                    <ChartTooltip />
                </LineChart>
            </CardContent>
        </Card>
    }
}
// </line-band>

// <line-band-range>
fn line_band_range() -> impl IntoView {
    let rows = Row::daily((2026, 10, 1), &[
        ("low", &[9.3, 10.1, 12.2, 11.1, 10.9, 8.1, 5.8, 7.0, 8.6, 9.6, 11.2, 13.9, 13.3, 11.6, 9.6, 6.9, 6.6, 8.2, 10.0, 13.4, 12.8]),
        ("high", &[19.2, 21.1, 23.4, 20.7, 19.7, 17.3, 14.6, 15.4, 15.5, 18.8, 21.3, 23.5, 22.0, 19.2, 17.4, 16.4, 14.3, 18.6, 20.4, 21.3, 24.5]),
    ]);
    let range = Callback::new(|row: Row| {
        vec![
            TooltipRow { color: "var(--chart-4)".to_string(), label: "High".to_string(), value: format!("{:.1}°", row.get("high").unwrap_or(0.0)) },
            TooltipRow { color: "var(--chart-4)".to_string(), label: "Low".to_string(), value: format!("{:.1}°", row.get("low").unwrap_or(0.0)) },
        ]
    });
    view! {
        <Card class="w-full max-w-2xl">
            <CardHeader>
                <CardTitle>"Temperature"</CardTitle>
                <CardDescription>"Daily low to high, in degrees"</CardDescription>
            </CardHeader>
            <CardContent>
                <LineChart data=rows aria_label="Daily low and high temperature">
                    <Grid horizontal=true />
                    <Band lower_key="low" upper_key="high" fill="var(--chart-4)" fill_opacity=0.35 />
                    <XAxis />
                    <YAxis format_value=|value| format!("{value:.0}°") />
                    <ChartTooltip show_dots=false rows=range />
                </LineChart>
            </CardContent>
        </Card>
    }
}
// </line-band-range>

// <line-band-ranges>
fn line_band_ranges() -> impl IntoView {
    let rows: Vec<Row> = (0..21)
        .map(|i| {
            let t = i as f64;
            let (eu, us) = (120.0 + 14.0 * (t / 3.0).sin(), 210.0 + 22.0 * (t / 4.0).cos());
            Row::at(date(2026, 10, 1) + t * DAY, &[("eu", eu), ("eu_low", eu - 28.0), ("eu_high", eu + 36.0 + 8.0 * (t / 2.0).sin()), ("us", us), ("us_low", us - 34.0), ("us_high", us + 44.0 + 10.0 * (t / 2.5).cos())])
        })
        .collect();
    view! {
        <Card class="w-full max-w-2xl">
            <CardHeader>
                <CardTitle>"Response time"</CardTitle>
                <CardDescription>"Median inside its range, per region"</CardDescription>
            </CardHeader>
            <CardContent>
                <LineChart data=rows aria_label="Median response time by region, each inside its range">
                    <Grid horizontal=true />
                    <Band lower_key="eu_low" upper_key="eu_high" />
                    <Band lower_key="us_low" upper_key="us_high" fill="var(--chart-3)" />
                    <Line data_key="eu" label="Europe" />
                    <Line data_key="us" label="US East" stroke="var(--chart-3)" />
                    <XAxis />
                    <YAxis format_value=|value| format!("{value:.0} ms") width=48.0 />
                    <ChartTooltip format_value=|value| format!("{value:.0} ms") />
                </LineChart>
            </CardContent>
        </Card>
    }
}
// </line-band-ranges>

// <line-band-bollinger>
fn line_band_bollinger() -> impl IntoView {
    let rows = with_bollinger(&[185.77, 189.09, 193.94, 192.36, 193.66, 191.99, 187.4, 185.26, 179.73, 178.6, 178.22, 181.09, 183.04, 186.4, 192.21, 197.21, 196.52, 200.48, 197.12, 191.06, 189.62, 185.15, 183.79, 184.64, 184.84, 189.03, 192.27, 195.95, 200.12, 201.17, 200.8, 202.88, 198.93, 194.45, 189.15, 188.16, 185.91, 187.93, 192.99, 195.97]);
    view! {
        <Card class="w-full max-w-2xl">
            <CardHeader>
                <CardTitle>"Daily close"</CardTitle>
                <CardDescription>"Inside 10-day Bollinger bands"</CardDescription>
            </CardHeader>
            <CardContent>
                <LineChart data=rows aria_label="Daily close inside its Bollinger bands">
                    <Grid horizontal=true />
                    <Band lower_key="low" upper_key="high" fill_opacity=0.14 />
                    <Line data_key="close" label="Close" from_zero=false />
                    <XAxis />
                    <YAxis format_value=|value| format!("${value:.0}") />
                    <ChartTooltip format_value=|value| format!("${value:.2}") />
                </LineChart>
            </CardContent>
        </Card>
    }
}
// </line-band-bollinger>

// <line-band-fill>
fn line_band_fill() -> impl IntoView {
    let rows: Vec<Row> = (0..24)
        .map(|i| {
            let (day, t) = (date(2026, 10, 1) + i as f64 * DAY, i as f64);
            let middle = 320.0 + 9.0 * t + 40.0 * (t / 3.5).sin();
            Row::at(day, &[("signups", middle + 22.0 * (t * 1.7).sin()), ("low", middle - 55.0 - 2.0 * t), ("high", middle + 55.0 + 2.0 * t)])
        })
        .collect();
    let fill = RwSignal::new(0);
    view! {
        <Card class="w-full max-w-2xl">
            <CardHeader>
                <CardTitle>"Sign-ups"</CardTitle>
                <CardDescription>"One band, three fills"</CardDescription>
                <CardAction>
                    <div class="flex gap-1">
                        <Button variant=Variant::Outline size=Size::Sm on:click=move |_| fill.set(0)>"Solid"</Button>
                        <Button variant=Variant::Outline size=Size::Sm on:click=move |_| fill.set(1)>"Gradient"</Button>
                        <Button variant=Variant::Outline size=Size::Sm on:click=move |_| fill.set(2)>"Stripes"</Button>
                    </div>
                </CardAction>
            </CardHeader>
            <CardContent>
                <LineChart data=rows aria_label="Daily sign-ups over a forecast band">
                    <LinearGradient id="line-band-fill-ramp" stops=vec![(0.0, "var(--chart-1)", 0.5), (1.0, "var(--chart-1)", 0.0)] />
                    <ChartPattern id="line-band-fill-stripes".to_string() color="var(--chart-1)" size=7.0 />
                    <Grid horizontal=true />
                    {move || {
                        let (fill, opacity) = match fill.get() {
                            0 => ("var(--chart-1)", 0.16),
                            1 => ("url(#line-band-fill-ramp)", 1.0),
                            _ => ("url(#line-band-fill-stripes)", 0.6),
                        };
                        view! { <Band lower_key="low" upper_key="high" fill=fill fill_opacity=opacity /> }
                    }}
                    <Line data_key="signups" label="Sign-ups" />
                    <XAxis />
                    <YAxis />
                    <ChartTooltip />
                </LineChart>
            </CardContent>
        </Card>
    }
}
// </line-band-fill>

// <line-band-fade>
fn line_band_fade() -> impl IntoView {
    let rows: Vec<Row> = (0..24)
        .map(|i| {
            let (day, t) = (date(2026, 10, 1) + i as f64 * DAY, i as f64);
            let middle = 320.0 + 9.0 * t + 40.0 * (t / 3.5).sin();
            Row::at(day, &[("signups", middle + 22.0 * (t * 1.7).sin()), ("low", middle - 55.0 - 2.0 * t), ("high", middle + 55.0 + 2.0 * t)])
        })
        .collect();
    view! {
        <Card class="w-full max-w-2xl">
            <CardHeader>
                <CardTitle>"Sign-ups"</CardTitle>
                <CardDescription>"The band fades in and out at its ends"</CardDescription>
            </CardHeader>
            <CardContent>
                <LineChart data=rows aria_label="Daily sign-ups over a band that fades at both ends">
                    <LinearGradient id="line-band-fade-ramp" horizontal=true stops=vec![(0.0, "var(--chart-1)", 0.0), (0.2, "var(--chart-1)", 0.3), (0.8, "var(--chart-1)", 0.3), (1.0, "var(--chart-1)", 0.0)] />
                    <Grid horizontal=true />
                    <Band lower_key="low" upper_key="high" fill="url(#line-band-fade-ramp)" fill_opacity=1.0 />
                    <Line data_key="signups" label="Sign-ups" />
                    <XAxis />
                    <YAxis />
                    <ChartTooltip />
                </LineChart>
            </CardContent>
        </Card>
    }
}
// </line-band-fade>

// <line-band-edges>
fn line_band_edges() -> impl IntoView {
    let rows: Vec<Row> = (0..24)
        .map(|i| {
            let (day, t) = (date(2026, 10, 1) + i as f64 * DAY, i as f64);
            let middle = 320.0 + 9.0 * t + 40.0 * (t / 3.5).sin();
            Row::at(day, &[("signups", middle + 22.0 * (t * 1.7).sin()), ("low", middle - 55.0 - 2.0 * t), ("high", middle + 55.0 + 2.0 * t)])
        })
        .collect();
    view! {
        <Card class="w-full max-w-2xl">
            <CardHeader>
                <CardTitle>"Sign-ups"</CardTitle>
                <CardDescription>"A dotted ceiling, no floor"</CardDescription>
            </CardHeader>
            <CardContent>
                <LineChart data=rows aria_label="Daily sign-ups under a dotted upper estimate">
                    <LinearGradient id="line-band-edges-ramp" stops=vec![(0.0, "var(--chart-3)", 0.35), (1.0, "var(--chart-3)", 0.0)] />
                    <Grid horizontal=true />
                    <Band lower_key="low" upper_key="high" fill="url(#line-band-edges-ramp)" fill_opacity=1.0 />
                    <Line data_key="high" label="High estimate" stroke="var(--chart-3)" stroke_width=1.5 dash_from_index=0 dash_array="1 5" />
                    <Line data_key="signups" label="Sign-ups" />
                    <XAxis />
                    <YAxis />
                    <ChartTooltip />
                </LineChart>
            </CardContent>
        </Card>
    }
}
// </line-band-edges>

// <line-weekends>
fn line_weekends() -> impl IntoView {
    let rows: Vec<Row> = (0..28)
        .map(|i| {
            let t = i as f64;
            // Nothing moves at the weekend.
            let worked = (0..=i).filter(|day| !matches!(weekday(date(2026, 10, 1) + *day as f64 * DAY), 0 | 6)).count() as f64;
            Row::at(date(2026, 10, 1) + t * DAY, &[("scope", 60.0 + (t / 9.0).floor() * 6.0), ("started", (worked * 3.4).min(70.0)), ("completed", (worked * 2.6 - 4.0).max(0.0))])
        })
        .collect();
    view! {
        <Card class="w-full max-w-2xl">
            <CardHeader>
                <CardTitle>"Sprint progress"</CardTitle>
                <CardDescription>"Weekends are shaded"</CardDescription>
            </CardHeader>
            <CardContent>
                <LineChart data=rows aria_label="Scope, started and completed issues over four weeks, weekends shaded">
                    <Grid horizontal=true />
                    <Weekends />
                    <Line data_key="scope" label="Scope" stroke="var(--muted-foreground)" curve=Curve::Step />
                    <Line data_key="started" label="Started" stroke="var(--chart-3)" />
                    <Line data_key="completed" label="Completed" />
                    <XAxis />
                    <YAxis />
                    <ChartTooltip />
                </LineChart>
            </CardContent>
        </Card>
    }
}
// </line-weekends>

// <line-deadline>
fn line_deadline() -> impl IntoView {
    let rows: Vec<Row> = (0..30)
        .map(|i| {
            let t = i as f64;
            Row::at(date(2026, 10, 1) + t * DAY, &[("done", (4.0 + 3.1 * t + 6.0 * (t / 4.0).sin()).min(96.0)), ("scope", 80.0 + 0.6 * t)])
        })
        .collect();
    view! {
        <Card class="w-full max-w-2xl">
            <CardHeader>
                <CardTitle>"Migration"</CardTitle>
                <CardDescription>"Due October 22"</CardDescription>
            </CardHeader>
            <CardContent>
                <LineChart data=rows aria_label="Tables migrated against scope, with the due date marked">
                    <Grid horizontal=true />
                    <Deadline date=date(2026, 10, 22) label="Due" />
                    <Line data_key="scope" label="Scope" stroke="var(--muted-foreground)" stroke_width=1.5 />
                    <Line data_key="done" label="Done" />
                    <XAxis />
                    <YAxis />
                    <ChartTooltip />
                </LineChart>
            </CardContent>
        </Card>
    }
}
// </line-deadline>

// <line-deadline-fills>
fn line_deadline_fills() -> impl IntoView {
    let rows = Signal::stored((0..30)
        .map(|i| {
            let t = i as f64;
            Row::at(date(2026, 10, 1) + t * DAY, &[("done", (4.0 + 3.1 * t + 6.0 * (t / 4.0).sin()).min(96.0)), ("scope", 80.0 + 0.6 * t)])
        })
        .collect::<Vec<Row>>());
    view! {
        <div class="grid w-full max-w-4xl gap-4 md:grid-cols-3">
            {[("Stripes", FillType::Pattern), ("Gradient", FillType::Gradient), ("Solid", FillType::Solid)]
                .into_iter()
                .map(|(name, fill)| {
                    view! {
                        <Card class="w-full">
                            <CardHeader>
                                <CardTitle>{name}</CardTitle>
                            </CardHeader>
                            <CardContent>
                                <LineChart data=rows aspect_ratio="4 / 3" aria_label=format!("Progress with a deadline, filled with {name}")>
                                    <Deadline date=date(2026, 10, 22) fill_type=fill />
                                    <Line data_key="done" label="Done" />
                                    <XAxis num_ticks=3 />
                                    <ChartTooltip />
                                </LineChart>
                            </CardContent>
                        </Card>
                    }
                })
                .collect_view()}
        </div>
    }
}
// </line-deadline-fills>

// <line-date-highlights-brush>
fn line_date_highlights_brush() -> impl IntoView {
    let rows = Signal::stored(year());
    view! {
        <Card class="w-full max-w-2xl">
            <CardHeader>
                <CardTitle>"Visitors around the launch"</CardTitle>
                <CardDescription>"Narrow the window to see the weekends"</CardDescription>
            </CardHeader>
            <CardContent>
                <ChartBrushLayout data=rows data_key="visitors" initial={(0.62, 0.78)}>
                    <LineChart data=rows aria_label="Daily visitors with weekends and the launch date">
                        <Grid horizontal=true />
                        <Weekends />
                        <ChartMarkers items=vec![ChartMarker { x: date(2026, 9, 14), label: "Launch".to_string(), icon: "L", color: "var(--chart-3)" }] />
                        <Line data_key="visitors" label="Visitors" animate=false />
                        <XAxis />
                        <YAxis />
                        <ChartTooltip />
                    </LineChart>
                </ChartBrushLayout>
            </CardContent>
        </Card>
    }
}
// </line-date-highlights-brush>

// <line-glow>
fn line_glow() -> impl IntoView {
    let rows = Row::daily((2026, 10, 1), &[
        ("requests", &[5041.0, 5912.0, 6230.0, 5554.0, 4703.0, 4427.0, 4576.0, 5590.0, 6398.0, 6585.0, 6065.0, 5029.0, 4675.0, 4674.0, 5371.0, 6335.0, 7012.0, 6282.0, 5114.0, 4682.0, 4862.0]),
    ]);
    view! {
        <Card class="w-full max-w-2xl">
            <CardHeader>
                <CardTitle>"Throughput"</CardTitle>
                <CardDescription>"A glow under the line"</CardDescription>
            </CardHeader>
            <CardContent>
                <LineChart data=rows aria_label="Requests per day, drawn with a glow">
                    <Background />
                    <Line data_key="requests" label="Requests" glow=true stroke_width=2.5 />
                    <XAxis />
                    <ChartTooltip />
                </LineChart>
            </CardContent>
        </Card>
    }
}
// </line-glow>

// <line-trend>
fn line_trend() -> impl IntoView {
    let rows = Row::every(date(2026, 7, 6), 7.0 * DAY, &[("signups", &[415.0, 433.0, 366.0, 450.0, 514.0, 370.0, 457.0, 539.0, 426.0, 487.0, 543.0, 466.0, 536.0, 628.0])]);
    let style = RwSignal::new(0);
    view! {
        <Card class="w-full max-w-2xl">
            <CardHeader>
                <CardTitle>"Weekly sign-ups"</CardTitle>
                <CardDescription>"With the trend through them"</CardDescription>
                <CardAction>
                    <div class="flex gap-1">
                        <Button variant=Variant::Outline size=Size::Sm on:click=move |_| style.set(0)>"Dashed"</Button>
                        <Button variant=Variant::Outline size=Size::Sm on:click=move |_| style.set(1)>"Solid"</Button>
                        <Button variant=Variant::Outline size=Size::Sm on:click=move |_| style.set(2)>"Faded"</Button>
                    </div>
                </CardAction>
            </CardHeader>
            <CardContent>
                <LineChart data=rows aria_label="Weekly sign-ups with a trend line">
                    <Grid horizontal=true />
                    <Line data_key="signups" label="Sign-ups" show_markers=true />
                    {move || match style.get() {
                        0 => view! { <TrendLine data_key="signups" /> }.into_any(),
                        1 => view! { <TrendLine data_key="signups" stroke_dasharray="" stroke="var(--chart-3)" /> }.into_any(),
                        _ => view! { <TrendLine data_key="signups" stroke_dasharray="" stroke="var(--chart-3)" stroke_width=2.5 fade_edges=true /> }.into_any(),
                    }}
                    <XAxis />
                    <YAxis />
                    <ChartTooltip />
                </LineChart>
            </CardContent>
        </Card>
    }
}
// </line-trend>

// <line-bollinger>
fn line_bollinger() -> impl IntoView {
    let rows = with_bollinger(&[185.77, 189.09, 193.94, 192.36, 193.66, 191.99, 187.4, 185.26, 179.73, 178.6, 178.22, 181.09, 183.04, 186.4, 192.21, 197.21, 196.52, 200.48, 197.12, 191.06, 189.62, 185.15, 183.79, 184.64, 184.84, 189.03, 192.27, 195.95, 200.12, 201.17, 200.8, 202.88, 198.93, 194.45, 189.15, 188.16, 185.91, 187.93, 192.99, 195.97]);
    view! {
        <Card class="w-full max-w-2xl">
            <CardHeader>
                <CardTitle>"Daily close"</CardTitle>
                <CardDescription>"Close, 10-day average and bands"</CardDescription>
            </CardHeader>
            <CardContent>
                <LineChart data=rows aria_label="Daily close with a moving average and Bollinger bands">
                    <Grid horizontal=true />
                    <Band lower_key="low" upper_key="high" fill="var(--chart-3)" fill_opacity=0.14 />
                    <Line data_key="average" label="10-day average" stroke="var(--chart-3)" stroke_width=1.5 from_zero=false />
                    <Line data_key="close" label="Close" from_zero=false />
                    <XAxis />
                    <YAxis orientation=AxisSide::Right format_value=|value| format!("${value:.0}") />
                    <ChartTooltip format_value=|value| format!("${value:.2}") />
                </LineChart>
            </CardContent>
        </Card>
    }
}
// </line-bollinger>

// <line-crosshair-point>
fn line_crosshair_point() -> impl IntoView {
    let rows = Row::daily((2026, 10, 1), &[
        ("visitors", &[1470.0, 1547.0, 1703.0, 1588.0, 1542.0, 1335.0, 1225.0, 1409.0, 1618.0, 1705.0, 1752.0, 1821.0, 1653.0, 1500.0, 1441.0, 1430.0, 1599.0, 1804.0, 1863.0, 1914.0, 1640.0]),
    ]);
    view! {
        <Card class="w-full max-w-2xl">
            <CardHeader>
                <CardTitle>"Visitors"</CardTitle>
                <CardDescription>"The crosshair ends at the point"</CardDescription>
            </CardHeader>
            <CardContent>
                <LineChart data=rows aria_label="Daily visitors with a crosshair that stops at the point">
                    <Grid horizontal=true />
                    <Line data_key="visitors" label="Visitors" />
                    <XAxis />
                    <YAxis />
                    <ChartTooltip indicator_to_point=true indicator_color="var(--chart-1)" dot_variant=DotVariant::Ring dot_size=5.0 />
                </LineChart>
            </CardContent>
        </Card>
    }
}
// </line-crosshair-point>

// <line-fixed-scale>
fn line_fixed_scale() -> impl IntoView {
    let rows = Row::daily((2026, 10, 1), &[
        ("cpu", &[49.0, 54.0, 53.0, 42.0, 39.0, 35.0, 45.0, 54.0, 59.0, 52.0, 35.0, 35.0, 45.0, 57.0, 60.0, 48.0, 45.0, 37.0, 49.0, 59.0, 64.0]),
    ]);
    view! {
        <Card class="w-full max-w-2xl">
            <CardHeader>
                <CardTitle>"CPU"</CardTitle>
                <CardDescription>"On a fixed 0 to 100% scale"</CardDescription>
            </CardHeader>
            <CardContent>
                <LineChart data=rows y_domains=vec![("left", YDomain::Fixed(0.0, 100.0))] aria_label="CPU utilization on a fixed scale">
                    <Grid horizontal=true row_tick_values=vec![0.0, 25.0, 50.0, 75.0, 100.0] />
                    <Line data_key="cpu" label="CPU" />
                    <XAxis />
                    <YAxis format_value=|value| format!("{value:.0}%") />
                    <ChartTooltip format_value=|value| format!("{value:.0}%") />
                </LineChart>
            </CardContent>
        </Card>
    }
}
// </line-fixed-scale>

// <line-straight>
fn line_straight() -> impl IntoView {
    let rows = Row::daily((2026, 10, 1), &[
        ("orders", &[224.0, 297.0, 274.0, 242.0, 213.0, 259.0, 308.0, 285.0, 227.0, 248.0, 277.0, 341.0, 319.0, 266.0]),
        ("returns", &[62.0, 72.0, 63.0, 39.0, 68.0, 80.0, 57.0, 51.0, 74.0, 84.0, 64.0, 59.0, 76.0, 93.0]),
    ]);
    view! {
        <Card class="w-full max-w-2xl">
            <CardHeader>
                <CardTitle>"Orders and returns"</CardTitle>
                <CardDescription>"No smoothing"</CardDescription>
            </CardHeader>
            <CardContent>
                <LineChart data=rows aria_label="Orders and returns per day, joined with straight segments">
                    <Grid horizontal=true />
                    <Line data_key="orders" label="Orders" curve=Curve::Linear />
                    <Line data_key="returns" label="Returns" stroke="var(--chart-3)" curve=Curve::Linear />
                    <XAxis />
                    <YAxis />
                    <ChartTooltip />
                </LineChart>
            </CardContent>
        </Card>
    }
}
// </line-straight>

// <line-export>
fn line_export() -> impl IntoView {
    let rows = Row::every(date(2026, 7, 6), 7.0 * DAY, &[("users", &[5209.0, 5722.0, 5911.0, 5858.0, 5551.0, 5819.0, 6185.0, 7010.0, 6988.0, 6908.0, 6779.0, 7061.0, 7485.0, 8012.0])]);
    view! {
        <Card class="w-full max-w-2xl">
            <CardHeader>
                <CardTitle>"Weekly active users"</CardTitle>
                <CardDescription>"Save it for a report"</CardDescription>
                <CardAction>
                    <div class="flex gap-2">
                        <ChartExportButton filename="weekly-active-users" />
                        <ChartExportButton filename="weekly-active-users" format=ExportFormat::Svg label="Save chart as SVG">"SVG"</ChartExportButton>
                    </div>
                </CardAction>
            </CardHeader>
            <CardContent>
                <LineChart data=rows aria_label="Weekly active users">
                    <Grid horizontal=true />
                    <Line data_key="users" label="Active users" show_markers=true />
                    <XAxis />
                    <YAxis />
                    <ChartTooltip />
                </LineChart>
            </CardContent>
        </Card>
    }
}
// </line-export>

// <line-large-data>
fn line_large_data() -> impl IntoView {
    let rows: Vec<Row> = (0..30_000)
        .map(|i| {
            let t = i as f64;
            let spike = if i % 4099 == 0 { 170.0 } else { 0.0 };
            Row::at(date(2026, 10, 1) + t * 60_000.0, &[("latency", 120.0 + 38.0 * (t / 2300.0).sin() + 16.0 * (t / 97.0).sin() + 9.0 * (t / 11.0).cos() + spike)])
        })
        .collect();
    view! {
        <Card class="w-full max-w-2xl">
            <CardHeader>
                <CardTitle>"Latency"</CardTitle>
                <CardDescription>"30,000 readings, one a minute"</CardDescription>
            </CardHeader>
            <CardContent>
                <LineChart data=rows aria_label="Request latency, one reading a minute for three weeks">
                    <Grid horizontal=true />
                    <Line data_key="latency" label="Latency (ms)" stroke_width=1.5 animate=false />
                    <XAxis format_value=format_date />
                    <YAxis />
                    <ChartTooltip format_value=|value| format!("{value:.0} ms") />
                </LineChart>
            </CardContent>
        </Card>
    }
}
// </line-large-data>

// <line-loading>
fn line_loading() -> impl IntoView {
    let status = RwSignal::new(Status::Loading);
    let rows = Row::daily((2026, 10, 1), &[("visitors", &[1564.0, 1784.0, 1811.0, 1681.0, 1361.0, 1382.0, 1335.0, 1668.0, 1796.0, 1845.0, 1780.0, 1551.0, 1306.0, 1505.0, 1640.0, 1741.0, 1917.0, 1871.0])]);
    view! {
        <Card class="w-full max-w-2xl">
            <CardHeader>
                <CardTitle>"Visitors"</CardTitle>
                <CardDescription>"Toggle the status"</CardDescription>
                <CardAction>
                    <Button variant=Variant::Outline size=Size::Sm on:click=move |_| status.update(|now| *now = if *now == Status::Loading { Status::Ready } else { Status::Loading })>
                        {move || if status.get() == Status::Loading { "Show data" } else { "Show loading" }}
                    </Button>
                </CardAction>
            </CardHeader>
            <CardContent>
                <LineChart data=rows status=status loading_label="Loading visitors" aria_label="Daily visitors">
                    <Grid horizontal=true />
                    <Line data_key="visitors" label="Visitors" />
                    <XAxis />
                    <YAxis />
                    <ChartTooltip />
                </LineChart>
            </CardContent>
        </Card>
    }
}
// </line-loading>

// <chart-data-table>
fn chart_data_table() -> impl IntoView {
    let rows = Signal::stored(Row::categories(&["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug"], &[("orders", &[1240.0, 1310.0, 1520.0, 1480.0, 1690.0, 1820.0, 1760.0, 1930.0])]));
    let table = RwSignal::new(false);
    view! {
        <Card class="w-full max-w-2xl">
            <CardHeader>
                <CardTitle>"Orders by month"</CardTitle>
                <CardDescription>"The same data, as a chart or as a table"</CardDescription>
                <CardAction>
                    <Button variant=Variant::Outline size=Size::Sm on:click=move |_| table.update(|shown| *shown = !*shown)>
                        {move || if table.get() { "View as chart" } else { "View as table" }}
                    </Button>
                </CardAction>
            </CardHeader>
            <CardContent>
                {move || {
                    if table.get() {
                        view! {
                            <Table>
                                <TableCaption>"Orders by month, 2026"</TableCaption>
                                <TableHeader>
                                    <TableRow>
                                        <TableHead>"Month"</TableHead>
                                        <TableHead class="text-right">"Orders"</TableHead>
                                    </TableRow>
                                </TableHeader>
                                <TableBody>
                                    {rows
                                        .get()
                                        .into_iter()
                                        .map(|row| {
                                            let (month, orders) = (row.name(), format_number(row.get("orders").unwrap_or(0.0)));
                                            view! {
                                                <TableRow>
                                                    <TableCell>{month}</TableCell>
                                                    <TableCell class="text-right tabular-nums">{orders}</TableCell>
                                                </TableRow>
                                            }
                                        })
                                        .collect_view()}
                                </TableBody>
                            </Table>
                        }
                        .into_any()
                    } else {
                        view! {
                            <LineChart data=rows aria_label="Orders by month">
                                <Grid horizontal=true />
                                <Line data_key="orders" label="Orders" show_markers=true />
                                <XAxis />
                                <YAxis />
                                <ChartTooltip />
                            </LineChart>
                        }
                        .into_any()
                    }
                }}
            </CardContent>
        </Card>
    }
}
// </chart-data-table>

// <line-loading-placeholder>
fn line_loading_placeholder() -> impl IntoView {
    view! {
        <Card class="w-full max-w-2xl">
            <CardHeader>
                <CardTitle>"Revenue"</CardTitle>
                <CardDescription>"Nothing to draw yet"</CardDescription>
            </CardHeader>
            <CardContent>
                <LineChartLoading label="Loading revenue" />
            </CardContent>
        </Card>
    }
}
// </line-loading-placeholder>
