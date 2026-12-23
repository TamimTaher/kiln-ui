//! Examples of Area Chart: one function each, between its markers.

use crate::site::Gallery;
use crate::ui::chart_frame::ChartLegend;
use crate::ui::charts::{TooltipIndicator, TooltipRow};
use crate::ui::icon::Icon;
use crate::ui::area_chart::{Area, AreaChart, PatternArea};
use crate::ui::button::{Button, Size, Variant};
use crate::ui::card::{Card, CardAction, CardContent, CardDescription, CardHeader, CardTitle};
use crate::ui::chart_layers::{Background, Deadline, LinearGradient, PatternPreset, ReferenceArea, SegmentBackground, SegmentLineFrom, SegmentLineTo, TrendLine, Weekends};
use crate::ui::charts::{AxisSide, ChartTooltip, Curve, DAY, Grid, Row, Status, XAxis, YAxis, compact, date};
use crate::ui::select::Select;
use leptos::prelude::*;

pub const GALLERY: Gallery = Gallery {
    slug: "area-chart",
    title: "Area Chart",
    summary: "Area charts for amounts over time: fills, gradients and patterns, forecasts, target bands, weekends and deadlines, value labels, small multiples and loading states.",
    examples: &[
        ("area-default", "Area Chart", "Area chart", "Two series over three weeks as translucent fills, with the default tooltip."),
        ("area-fill", "Fill-Only Area Chart", "Area chart", "No line along the top: a denser fill alone."),
        ("area-gradient-fill", "Area Chart with Gradient Fill", "Area chart", "A gradient of three theme colors under one series."),
        ("area-pattern", "Hatched Area Chart", "Area chart", "Diagonal hatching under a solid line: a `PatternArea` with a line-only `Area` over it."),
        ("area-mixed", "Area Chart with Mixed Fills", "Area chart", "Desktop as a gradient and mobile as dots, so two overlapping series stay easy to tell apart."),
        ("area-forecast", "Area Chart with Forecast", "Area chart", "The line turns dashed after September, where actual revenue ends and the forecast begins."),
        ("area-reference-band", "Area Chart with a Target Band", "Area chart", "A band marks the target range, so the days that miss it stand out."),
        ("area-reference-range", "Area Chart with Highlighted Range", "Area chart", "Launch week shaded between two edges, placed by its dates."),
        ("area-background", "Area Chart with Patterned Background", "Area chart", "A diagonal pattern that fades toward the edges, in place of grid lines."),
        ("area-small-multiples", "Area Chart Small Multiples", "Area chart", "One panel per region on a shared y scale. Hovering any panel shows that week in all of them."),
        ("area-date-highlights", "Area Chart with Weekends and a Deadline", "Area chart", "Weekends shaded behind the count, and the days past the freeze marked."),
        ("area-trend", "Area Chart with Trend Line", "Area chart", "Ten months of visits with a least-squares trend whose ends fade out."),
        ("area-value-labels", "Area Chart with Value Labels", "Area chart", "Values written above the series, a few at most, skipping any that would run into its neighbor."),
        ("area-dual-axis", "Area Chart with Dual Axis", "Area chart", "Sessions on the left axis and a conversion rate on the right, each on its own scale."),
        ("area-steps", "Stepped Area Chart", "Area chart", "A count per day held flat until the next one: steps instead of a curve."),
        ("area-selection", "Area Chart with Range Selection", "Area chart", "Drag across the plot and the chosen days are shaded between two guides."),
        ("area-pattern-fade", "Area Chart with Faded Pattern", "Area chart", "Hatching that fades at both ends, with the line fading alongside."),
        ("area-fade-bottom", "Area Chart with Bottom Fade", "Area chart", "The fill keeps its opacity at the top and fades out over the bottom 60%."),
        ("area-custom-labels", "Area Chart with Custom Labels", "Area chart", "Sprints instead of dates on the axis and in the tooltip, from one list of labels."),
        ("area-loading", "Area Chart Loading State", "Area chart", "A skeleton while the rows load, then the data in the same box."),
        ("area-linear", "Linear Area Chart", "Area chart", "Straight segments connect daily readings."),
        ("area-window", "Area Chart with Date Range", "Area chart", "Choose the number of days to display in a stacked area chart."),
        ("area-stacked", "Stacked Area Chart", "Area chart", "Two filled series stack to show the monthly total."),
        ("area-percent-stack", "100% Stacked Area Chart", "Area chart", "Each period fills the same height. The tooltip shows the original counts."),
        ("area-legend", "Stacked Area Chart with Legend", "Area chart", "The legend names both series below the chart."),
        ("area-legend-icons", "Area Chart with Legend Icons", "Area chart", "Icons identify each series in the legend."),
        ("area-stacked-gradient", "Stacked Area Chart with Gradients", "Area chart", "Each stacked series has its own vertical color fade."),
        ("area-stacked-axes", "Stacked Area Chart with Both Axes", "Area chart", "Month and count axes show the total and its component series."),
    ],
    source: include_str!("area_chart.rs"),
    render,
};

fn render(slug: &str) -> AnyView {
    match slug {
        "area-default" => area_default().into_any(),
        "area-fill" => area_fill().into_any(),
        "area-gradient-fill" => area_gradient_fill().into_any(),
        "area-pattern" => area_pattern().into_any(),
        "area-mixed" => area_mixed().into_any(),
        "area-forecast" => area_forecast().into_any(),
        "area-reference-band" => area_reference_band().into_any(),
        "area-reference-range" => area_reference_range().into_any(),
        "area-background" => area_background().into_any(),
        "area-small-multiples" => area_small_multiples().into_any(),
        "area-date-highlights" => area_date_highlights().into_any(),
        "area-trend" => area_trend().into_any(),
        "area-value-labels" => area_value_labels().into_any(),
        "area-dual-axis" => area_dual_axis().into_any(),
        "area-steps" => area_steps().into_any(),
        "area-selection" => area_selection().into_any(),
        "area-pattern-fade" => area_pattern_fade().into_any(),
        "area-fade-bottom" => area_fade_bottom().into_any(),
        "area-custom-labels" => area_custom_labels().into_any(),
        "area-loading" => area_loading().into_any(),
        "area-linear" => area_linear().into_any(),
        "area-window" => area_window().into_any(),
        "area-stacked" => area_stacked().into_any(),
        "area-percent-stack" => area_percent_stack().into_any(),
        "area-legend" => area_legend().into_any(),
        "area-legend-icons" => area_legend_icons().into_any(),
        "area-stacked-gradient" => area_stacked_gradient().into_any(),
        "area-stacked-axes" => area_stacked_axes().into_any(),
        _ => ().into_any(),
    }
}

// <area-linear>
fn area_linear() -> impl IntoView {
    let rows = Row::categories(
        &["Jan", "Feb", "Mar", "Apr", "May", "Jun"],
        &[("direct", &[42.0, 64.0, 55.0, 82.0, 76.0, 94.0]), ("referral", &[29.0, 38.0, 48.0, 35.0, 56.0, 61.0])],
    );
    view! {
        <AreaChart data=rows class="max-w-2xl" aria_label="Direct visits with linear interpolation">
            <Grid horizontal=true />
            <Area data_key="direct" label="Direct" curve=Curve::Linear />
            <XAxis />
            <ChartTooltip show_label=false />
        </AreaChart>
    }
}
// </area-linear>

// <area-window>
fn area_window() -> impl IntoView {
    let days = RwSignal::new(90_usize);
    let history = StoredValue::new((0..90).map(|day| {
        let t = f64::from(day);
        Row::at(date(2026, 7, 1) + t * DAY, &[("direct", 52.0 + 18.0 * (t / 8.0).sin() + t / 3.0), ("referral", 35.0 + 12.0 * (t / 5.0).cos())])
    }).collect::<Vec<_>>());
    let rows = Signal::derive(move || history.with_value(|rows| rows[rows.len() - days.get()..].to_vec()));
    view! {
        <div class="grid w-full max-w-2xl gap-4">
            <div class="flex items-center justify-end gap-2 text-sm">
                <label for="area-window-range">"Date range"</label>
                <Select id="area-window-range" label="Date range" class="bg-background" on_change=move |value: String| {
                    if let Ok(value) = value.parse::<usize>() {
                        days.set(value.clamp(1, 90));
                    }
                }>
                    <option value="90">"Last 90 days"</option>
                    <option value="30">"Last 30 days"</option>
                    <option value="7">"Last 7 days"</option>
                </Select>
            </div>
            <AreaChart data=rows aria_label="Direct and referral visits over the selected date range">
                <Grid horizontal=true />
                <Area data_key="direct" label="Direct" stacked=true />
            <Area data_key="referral" label="Referral" stacked=true fill="var(--chart-3)" />
                <XAxis />
                <ChartTooltip />
            </AreaChart>
            <ChartLegend items=vec![("Direct".into(), "var(--chart-1)".into()), ("Referral".into(), "var(--chart-3)".into())] />
        </div>
    }
}
// </area-window>

// <area-stacked>
fn area_stacked() -> impl IntoView {
    let rows = Row::categories(
        &["Jan", "Feb", "Mar", "Apr", "May", "Jun"],
        &[("direct", &[42.0, 64.0, 55.0, 82.0, 76.0, 94.0]), ("referral", &[29.0, 38.0, 48.0, 35.0, 56.0, 61.0])],
    );
    view! {
        <AreaChart data=rows class="max-w-2xl" aria_label="Stacked direct and referral visits">
            <Grid horizontal=true />
            <Area data_key="direct" label="Direct" stacked=true />
            <Area data_key="referral" label="Referral" stacked=true fill="var(--chart-3)" />
            <XAxis />
            <ChartTooltip />
        </AreaChart>
    }
}
// </area-stacked>

// <area-percent-stack>
fn area_percent_stack() -> impl IntoView {
    let rows = Row::categories(
        &["Jan", "Feb", "Mar", "Apr", "May", "Jun"],
        &[("direct", &[42.0, 64.0, 55.0, 82.0, 76.0, 94.0]), ("referral", &[29.0, 38.0, 48.0, 35.0, 56.0, 61.0])],
    );
    view! {
        <AreaChart data=rows normalize_area_stack=true class="max-w-2xl" aria_label="Monthly share of direct and referral visits">
            <Grid horizontal=true />
            <Area data_key="direct" label="Direct" stacked=true />
            <Area data_key="referral" label="Referral" stacked=true fill="var(--chart-3)" />
            <XAxis />
            <YAxis format_value=|value| format!("{value:.0}%") />
            <ChartTooltip panel_indicator=TooltipIndicator::Line />
        </AreaChart>
    }
}
// </area-percent-stack>

// <area-legend>
fn area_legend() -> impl IntoView {
    let rows = Row::categories(
        &["Jan", "Feb", "Mar", "Apr", "May", "Jun"],
        &[("direct", &[42.0, 64.0, 55.0, 82.0, 76.0, 94.0]), ("referral", &[29.0, 38.0, 48.0, 35.0, 56.0, 61.0])],
    );
    view! {
        <div class="grid w-full max-w-2xl gap-3">
            <AreaChart data=rows aria_label="Stacked visits with a series legend">
                <Grid horizontal=true />
                <Area data_key="direct" label="Direct" stacked=true />
            <Area data_key="referral" label="Referral" stacked=true fill="var(--chart-3)" />
                <XAxis />
                <ChartTooltip />
            </AreaChart>
            <ChartLegend items=vec![("Direct".into(), "var(--chart-1)".into()), ("Referral".into(), "var(--chart-3)".into())] />
        </div>
    }
}
// </area-legend>

// <area-legend-icons>
fn area_legend_icons() -> impl IntoView {
    let rows = Row::categories(
        &["Jan", "Feb", "Mar", "Apr", "May", "Jun"],
        &[("direct", &[42.0, 64.0, 55.0, 82.0, 76.0, 94.0]), ("referral", &[29.0, 38.0, 48.0, 35.0, 56.0, 61.0])],
    );
    let icon = |direct| {
        let path = if direct { "M3 12h17m-6-6 6 6-6 6" } else { "M20 12H3m6-6-6 6 6 6" };
        view! { <Icon d=path /> }.into_any()
    };
    view! {
        <div class="grid w-full max-w-2xl gap-3">
            <AreaChart data=rows aria_label="Stacked visits by source">
                <Grid horizontal=true />
                <Area data_key="direct" label="Direct" stacked=true />
            <Area data_key="referral" label="Referral" stacked=true fill="var(--chart-3)" />
                <XAxis />
                <ChartTooltip panel_indicator=TooltipIndicator::Line row_icon=Callback::new(move |row: TooltipRow| icon(row.label == "Direct")) />
            </AreaChart>
            <ChartLegend items=vec![("Direct".into(), "var(--chart-1)".into()), ("Referral".into(), "var(--chart-3)".into())] icon=Callback::new(move |index| icon(index == 0)) />
        </div>
    }
}
// </area-legend-icons>

// <area-stacked-gradient>
fn area_stacked_gradient() -> impl IntoView {
    let rows = Row::categories(
        &["Jan", "Feb", "Mar", "Apr", "May", "Jun"],
        &[("direct", &[42.0, 64.0, 55.0, 82.0, 76.0, 94.0]), ("referral", &[29.0, 38.0, 48.0, 35.0, 56.0, 61.0])],
    );
    view! {
        <AreaChart data=rows class="max-w-2xl" aria_label="Stacked visits with gradient fills">
            <Grid horizontal=true />
            <Area data_key="direct" label="Direct" stacked=true fill_opacity=0.75 gradient_to_opacity=0.12 />
            <Area data_key="referral" label="Referral" stacked=true fill="var(--chart-3)" fill_opacity=0.65 gradient_to_opacity=0.1 />
            <XAxis />
            <ChartTooltip show_crosshair=false />
        </AreaChart>
    }
}
// </area-stacked-gradient>

// <area-stacked-axes>
fn area_stacked_axes() -> impl IntoView {
    let rows = Row::categories(
        &["Jan", "Feb", "Mar", "Apr", "May", "Jun"],
        &[("direct", &[42.0, 64.0, 55.0, 82.0, 76.0, 94.0]), ("referral", &[29.0, 38.0, 48.0, 35.0, 56.0, 61.0])],
    );
    view! {
        <AreaChart data=rows class="max-w-2xl" aria_label="Stacked visits with a month and count axis">
            <Grid horizontal=true />
            <Area data_key="direct" label="Direct" stacked=true />
            <Area data_key="referral" label="Referral" stacked=true fill="var(--chart-3)" />
            <XAxis label="Month" />
            <YAxis label="Visits" />
            <ChartTooltip show_crosshair=false />
        </AreaChart>
    }
}
// </area-stacked-axes>


// <area-default>
fn area_default() -> impl IntoView {
    let rows = Row::daily((2026, 10, 1), &[
        ("desktop", &[2730.0, 3012.0, 3161.0, 3114.0, 2877.0, 2522.0, 2277.0, 2407.0, 2551.0, 2799.0, 3230.0, 3357.0, 3245.0, 3106.0, 2800.0, 2645.0, 2438.0, 2846.0, 3082.0, 3365.0, 3497.0]),
        ("mobile", &[1395.0, 1718.0, 2020.0, 1695.0, 1333.0, 1262.0, 1378.0, 1479.0, 1837.0, 2037.0, 1949.0, 1441.0, 1422.0, 1542.0, 1679.0, 2017.0, 2091.0, 1996.0, 1527.0, 1528.0, 1652.0]),
    ]);
    view! {
        <Card class="w-full max-w-2xl">
            <CardHeader>
                <CardTitle>"Area Chart"</CardTitle>
                <CardDescription>"Desktop and mobile visitors, October 2026"</CardDescription>
            </CardHeader>
            <CardContent>
                <AreaChart data=rows aria_label="Desktop and mobile visitors in October 2026">
                    <Grid horizontal=true />
                    <Area data_key="desktop" label="Desktop" />
                    <Area data_key="mobile" label="Mobile" fill="var(--chart-3)" />
                    <XAxis />
                    <YAxis />
                    <ChartTooltip />
                </AreaChart>
            </CardContent>
        </Card>
    }
}
// </area-default>

// <area-fill>
fn area_fill() -> impl IntoView {
    let rows = Row::daily((2026, 10, 1), &[
        ("visitors", &[3142.0, 3336.0, 3675.0, 3408.0, 3264.0, 2779.0, 2524.0, 2921.0, 3394.0, 3611.0, 3717.0, 3838.0, 3438.0, 3069.0, 2919.0, 2905.0, 3294.0, 3759.0, 3892.0, 3976.0, 3351.0]),
    ]);
    view! {
        <Card class="w-full max-w-2xl">
            <CardHeader>
                <CardTitle>"Visitors"</CardTitle>
                <CardDescription>"A fill with no top line"</CardDescription>
            </CardHeader>
            <CardContent>
                <AreaChart data=rows aria_label="Daily visitors as a fill with no line">
                    <Grid horizontal=true />
                    <Area data_key="visitors" label="Visitors" show_line=false fill_opacity=0.6 />
                    <XAxis />
                    <YAxis />
                    <ChartTooltip />
                </AreaChart>
            </CardContent>
        </Card>
    }
}
// </area-fill>

// <area-gradient-fill>
fn area_gradient_fill() -> impl IntoView {
    let rows = Row::daily((2026, 10, 1), &[
        ("visitors", &[3142.0, 3336.0, 3675.0, 3408.0, 3264.0, 2779.0, 2524.0, 2921.0, 3394.0, 3611.0, 3717.0, 3838.0, 3438.0, 3069.0, 2919.0, 2905.0, 3294.0, 3759.0, 3892.0, 3976.0, 3351.0]),
    ]);
    view! {
        <Card class="w-full max-w-2xl">
            <CardHeader>
                <CardTitle>"Visitors"</CardTitle>
                <CardDescription>"Three colors, top to bottom"</CardDescription>
            </CardHeader>
            <CardContent>
                <AreaChart data=rows aria_label="Daily visitors over a three-color gradient">
                    <LinearGradient id="area-gradient-fill-ramp" stops=vec![(0.0, "var(--chart-1)", 0.75), (0.5, "var(--chart-2)", 0.45), (1.0, "var(--chart-3)", 0.1)] />
                    <Grid horizontal=true />
                    <Area data_key="visitors" label="Visitors" fill="url(#area-gradient-fill-ramp)" fill_opacity=1.0 stroke="var(--chart-1)" />
                    <XAxis />
                    <YAxis />
                    <ChartTooltip />
                </AreaChart>
            </CardContent>
        </Card>
    }
}
// </area-gradient-fill>

// <area-pattern>
fn area_pattern() -> impl IntoView {
    let rows = Row::daily((2026, 10, 1), &[
        ("visitors", &[3142.0, 3336.0, 3675.0, 3408.0, 3264.0, 2779.0, 2524.0, 2921.0, 3394.0, 3611.0, 3717.0, 3838.0, 3438.0, 3069.0, 2919.0, 2905.0, 3294.0, 3759.0, 3892.0, 3976.0, 3351.0]),
    ]);
    view! {
        <Card class="w-full max-w-2xl">
            <CardHeader>
                <CardTitle>"Visitors"</CardTitle>
                <CardDescription>"Hatching instead of a fill"</CardDescription>
            </CardHeader>
            <CardContent>
                <AreaChart data=rows aria_label="Daily visitors over diagonal hatching">
                    <Grid horizontal=true />
                    <PatternArea data_key="visitors" />
                    <Area data_key="visitors" label="Visitors" fill_opacity=0.0 />
                    <XAxis />
                    <YAxis />
                    <ChartTooltip />
                </AreaChart>
            </CardContent>
        </Card>
    }
}
// </area-pattern>

// <area-mixed>
fn area_mixed() -> impl IntoView {
    let rows = Row::daily((2026, 10, 1), &[
        ("desktop", &[3142.0, 3336.0, 3675.0, 3408.0, 3264.0, 2779.0, 2524.0, 2921.0, 3394.0, 3611.0, 3717.0, 3838.0, 3438.0, 3069.0, 2919.0, 2905.0, 3294.0, 3759.0, 3892.0, 3976.0, 3351.0]),
        ("mobile", &[1983.0, 2175.0, 2162.0, 1844.0, 1770.0, 1643.0, 1993.0, 2319.0, 2489.0, 2263.0, 1769.0, 1772.0, 2117.0, 2515.0, 2637.0, 2273.0, 2175.0, 1956.0, 2367.0, 2709.0, 2888.0]),
    ]);
    view! {
        <Card class="w-full max-w-2xl">
            <CardHeader>
                <CardTitle>"Desktop and mobile"</CardTitle>
                <CardDescription>"A gradient and a dot pattern"</CardDescription>
            </CardHeader>
            <CardContent>
                <AreaChart data=rows aria_label="Desktop and mobile visitors with different fills">
                    <LinearGradient id="area-mixed-ramp" stops=vec![(0.0, "var(--chart-1)", 0.6), (1.0, "var(--chart-1)", 0.05)] />
                    <Grid horizontal=true />
                    <Area data_key="desktop" label="Desktop" fill="url(#area-mixed-ramp)" fill_opacity=1.0 stroke="var(--chart-1)" />
                    <PatternArea data_key="mobile" pattern_preset=PatternPreset::Dots pattern_color="var(--chart-3)" />
                    <Area data_key="mobile" label="Mobile" fill="var(--chart-3)" fill_opacity=0.0 />
                    <XAxis />
                    <YAxis />
                    <ChartTooltip />
                </AreaChart>
            </CardContent>
        </Card>
    }
}
// </area-mixed>

// <area-forecast>
fn area_forecast() -> impl IntoView {
    let rows = Row::categories(&["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"], &[
        ("revenue", &[41000.0, 43500.0, 47200.0, 46100.0, 51800.0, 55400.0, 58900.0, 61200.0, 64800.0, 68500.0, 72000.0, 76400.0]),
    ]);
    view! {
        <Card class="w-full max-w-2xl">
            <CardHeader>
                <CardTitle>"Revenue"</CardTitle>
                <CardDescription>"Actual to September, forecast after"</CardDescription>
            </CardHeader>
            <CardContent>
                <AreaChart data=rows aria_label="Monthly revenue, forecast from October">
                    <Grid horizontal=true />
                    <Area data_key="revenue" label="Revenue" dash_from_index=8 />
                    <XAxis show_all_labels=true />
                    <YAxis format_value=|value| format!("${}", compact(value)) />
                    <ChartTooltip />
                </AreaChart>
            </CardContent>
        </Card>
    }
}
// </area-forecast>

// <area-reference-band>
fn area_reference_band() -> impl IntoView {
    let rows = Row::daily((2026, 10, 1), &[("contracts", &[179.0, 223.0, 218.0, 217.0, 201.0, 174.0, 174.0, 181.0, 209.0, 245.0, 251.0, 244.0, 220.0, 210.0, 189.0, 214.0, 222.0, 261.0])]);
    view! {
        <Card class="w-full max-w-2xl">
            <CardHeader>
                <CardTitle>"Signed contracts"</CardTitle>
                <CardDescription>"The target range, and five days of estimate"</CardDescription>
            </CardHeader>
            <CardContent>
                <AreaChart data=rows aria_label="Signed contracts against the target range">
                    <Grid horizontal=true />
                    <ReferenceArea y1=180.0 y2=240.0 label="Target" />
                    <Area data_key="contracts" label="Contracts" dash_from_index=13 show_markers=true />
                    <XAxis />
                    <YAxis />
                    <ChartTooltip />
                </AreaChart>
            </CardContent>
        </Card>
    }
}
// </area-reference-band>

// <area-reference-range>
fn area_reference_range() -> impl IntoView {
    let rows = Row::daily((2026, 10, 1), &[
        ("visitors", &[3142.0, 3336.0, 3675.0, 3408.0, 3264.0, 2779.0, 2524.0, 2921.0, 3394.0, 3611.0, 3717.0, 3838.0, 3438.0, 3069.0, 2919.0, 2905.0, 3294.0, 3759.0, 3892.0, 3976.0, 3351.0]),
    ]);
    view! {
        <Card class="w-full max-w-2xl">
            <CardHeader>
                <CardTitle>"Visitors"</CardTitle>
                <CardDescription>"Launch week is shaded"</CardDescription>
            </CardHeader>
            <CardContent>
                <AreaChart data=rows aria_label="Daily visitors with launch week highlighted">
                    <Grid horizontal=true />
                    <ReferenceArea x1=date(2026, 10, 12) x2=date(2026, 10, 18) label="Launch week" show_markers=true />
                    <Area data_key="visitors" label="Visitors" />
                    <XAxis />
                    <YAxis />
                    <ChartTooltip />
                </AreaChart>
            </CardContent>
        </Card>
    }
}
// </area-reference-range>

// <area-background>
fn area_background() -> impl IntoView {
    let rows = Row::daily((2026, 10, 1), &[
        ("visitors", &[3142.0, 3336.0, 3675.0, 3408.0, 3264.0, 2779.0, 2524.0, 2921.0, 3394.0, 3611.0, 3717.0, 3838.0, 3438.0, 3069.0, 2919.0, 2905.0, 3294.0, 3759.0, 3892.0, 3976.0, 3351.0]),
    ]);
    view! {
        <Card class="w-full max-w-2xl">
            <CardHeader>
                <CardTitle>"Visitors"</CardTitle>
                <CardDescription>"A pattern where the grid would be"</CardDescription>
            </CardHeader>
            <CardContent>
                <AreaChart data=rows aria_label="Daily visitors over a patterned background">
                    <Background pattern=PatternPreset::Diagonal opacity=0.25 />
                    <Area data_key="visitors" label="Visitors" />
                    <XAxis />
                    <ChartTooltip />
                </AreaChart>
            </CardContent>
        </Card>
    }
}
// </area-background>

// <area-small-multiples>
fn area_small_multiples() -> impl IntoView {
    let rows = Signal::stored(Row::every(date(2026, 7, 6), 7.0 * DAY, &[
        ("emea", &[833.0, 1010.0, 1020.0, 823.0, 679.0, 775.0, 859.0, 1060.0, 1037.0, 878.0, 750.0, 781.0, 984.0, 1145.0]),
        ("amer", &[1312.0, 1436.0, 1475.0, 1350.0, 1262.0, 987.0, 1150.0, 1415.0, 1639.0, 1601.0, 1500.0, 1243.0, 1157.0, 1204.0]),
        ("apac", &[509.0, 715.0, 663.0, 500.0, 525.0, 623.0, 819.0, 804.0, 618.0, 605.0, 767.0, 931.0, 907.0, 757.0]),
    ]));
    view! {
        <div class="grid w-full max-w-3xl gap-3 sm:grid-cols-3">
            {[("emea", "EMEA", "var(--chart-1)"), ("amer", "Americas", "var(--chart-2)"), ("apac", "APAC", "var(--chart-4)")]
                .into_iter()
                .map(|(key, name, color)| {
                    view! {
                        <div class="rounded-xl border border-border p-3">
                            <p class="mb-2 text-sm font-medium">{name}</p>
                            <AreaChart data=rows sync_id="regions" sync_y=true aspect_ratio="4 / 3" aria_label=format!("{name} orders per week")>
                                <Grid horizontal=true />
                                <Area data_key=key label=name fill=color />
                                <XAxis num_ticks=2 />
                                <ChartTooltip show_date_pill=false />
                            </AreaChart>
                        </div>
                    }
                })
                .collect_view()}
        </div>
    }
}
// </area-small-multiples>

// <area-date-highlights>
fn area_date_highlights() -> impl IntoView {
    let rows = Row::daily((2026, 10, 1), &[("closed", &[42.0, 47.0, 9.0, 6.0, 51.0, 58.0, 55.0, 49.0, 46.0, 12.0, 8.0, 57.0, 61.0, 63.0, 54.0, 50.0, 10.0, 7.0, 59.0, 66.0, 62.0, 57.0, 53.0, 14.0, 9.0, 41.0, 38.0, 35.0])]);
    view! {
        <Card class="w-full max-w-2xl">
            <CardHeader>
                <CardTitle>"Tickets closed"</CardTitle>
                <CardDescription>"Weekends shaded, and the release freeze"</CardDescription>
            </CardHeader>
            <CardContent>
                <AreaChart data=rows aria_label="Tickets closed per day, with weekends and the release freeze marked">
                    <Grid horizontal=true />
                    <Weekends />
                    <Area data_key="closed" label="Closed" />
                    <Deadline date=date(2026, 10, 23) label="Freeze" />
                    <XAxis />
                    <YAxis />
                    <ChartTooltip />
                </AreaChart>
            </CardContent>
        </Card>
    }
}
// </area-date-highlights>

// <area-trend>
fn area_trend() -> impl IntoView {
    let rows = Row::categories(&["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct"], &[
        ("visits", &[18200.0, 17400.0, 20100.0, 22600.0, 21300.0, 24800.0, 26100.0, 25200.0, 28900.0, 30400.0]),
    ]);
    view! {
        <Card class="w-full max-w-2xl">
            <CardHeader>
                <CardTitle>"Visits"</CardTitle>
                <CardDescription>"With the trend through them"</CardDescription>
            </CardHeader>
            <CardContent>
                <AreaChart data=rows aria_label="Monthly visits with a trend line">
                    <Grid horizontal=true />
                    <Area data_key="visits" label="Visits" />
                    <TrendLine data_key="visits" stroke="var(--foreground)" stroke_dasharray="" fade_edges=true />
                    <XAxis show_all_labels=true />
                    <YAxis />
                    <ChartTooltip />
                </AreaChart>
            </CardContent>
        </Card>
    }
}
// </area-trend>

// <area-value-labels>
fn area_value_labels() -> impl IntoView {
    let rows = Row::categories(
        &["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"],
        &[("revenue", &[47090.0, 54872.0, 60688.0, 60909.0, 58554.0, 55668.0, 54936.0, 53926.0, 61070.0, 69259.0, 76428.0, 79589.0])],
    );
    view! {
        <Card class="w-full max-w-2xl">
            <CardHeader>
                <CardTitle>"Monthly revenue"</CardTitle>
                <CardDescription>"Every other month labeled"</CardDescription>
            </CardHeader>
            <CardContent>
                <AreaChart data=rows aria_label="Monthly revenue">
                    <Grid horizontal=true />
                    <Area data_key="revenue" label="Revenue" show_value=true value_label_max_count=6 value_label_formatter=|value| format!("${}", compact(value)) />
                    <XAxis />
                    <ChartTooltip />
                </AreaChart>
            </CardContent>
        </Card>
    }
}
// </area-value-labels>

// <area-dual-axis>
fn area_dual_axis() -> impl IntoView {
    let rows = Row::daily((2026, 10, 1), &[
        ("sessions", &[5166.0, 6000.0, 6039.0, 5885.0, 5070.0, 4985.0, 4254.0, 4625.0, 5576.0, 6275.0, 6255.0, 5977.0, 5582.0, 4923.0, 5147.0, 5387.0, 5679.0, 6387.0]),
        ("conversion", &[2.9, 3.1, 3.3, 2.8, 2.6, 2.3, 2.8, 3.3, 3.2, 3.1, 2.5, 2.7, 3.2, 3.5, 3.6, 3.1, 2.6, 2.9]),
    ]);
    view! {
        <Card class="w-full max-w-2xl">
            <CardHeader>
                <CardTitle>"Sessions and conversion"</CardTitle>
                <CardDescription>"Counts on the left, percent on the right"</CardDescription>
            </CardHeader>
            <CardContent>
                <AreaChart data=rows aria_label="Sessions and conversion rate">
                    <Grid horizontal=true />
                    <Area data_key="sessions" label="Sessions" />
                    <Area data_key="conversion" label="Conversion" fill="var(--chart-4)" fill_opacity=0.15 y_axis_id="right" />
                    <XAxis />
                    <YAxis />
                    <YAxis y_axis_id="right" orientation=AxisSide::Right format_value=|value| format!("{value:.1}%") />
                    <ChartTooltip />
                </AreaChart>
            </CardContent>
        </Card>
    }
}
// </area-dual-axis>

// <area-steps>
fn area_steps() -> impl IntoView {
    let rows = Row::daily((2026, 10, 1), &[
        ("pages", &[3.0, 5.0, 2.0, 2.0, 7.0, 4.0, 1.0, 0.0, 2.0, 6.0, 9.0, 4.0, 3.0, 3.0, 1.0, 2.0, 5.0, 8.0, 3.0, 2.0, 1.0]),
    ]);
    view! {
        <Card class="w-full max-w-2xl">
            <CardHeader>
                <CardTitle>"On-call pages"</CardTitle>
                <CardDescription>"Each day's count held until the next"</CardDescription>
            </CardHeader>
            <CardContent>
                <AreaChart data=rows aria_label="On-call pages per day, as steps">
                    <Grid horizontal=true />
                    <Area data_key="pages" label="Pages" curve=Curve::Step />
                    <XAxis />
                    <YAxis />
                    <ChartTooltip />
                </AreaChart>
            </CardContent>
        </Card>
    }
}
// </area-steps>

// <area-selection>
fn area_selection() -> impl IntoView {
    let rows = Row::daily((2026, 10, 1), &[
        ("visitors", &[3142.0, 3336.0, 3675.0, 3408.0, 3264.0, 2779.0, 2524.0, 2921.0, 3394.0, 3611.0, 3717.0, 3838.0, 3438.0, 3069.0, 2919.0, 2905.0, 3294.0, 3759.0, 3892.0, 3976.0, 3351.0]),
    ]);
    view! {
        <Card class="w-full max-w-2xl">
            <CardHeader>
                <CardTitle>"Visitors"</CardTitle>
                <CardDescription>"Drag across the chart"</CardDescription>
            </CardHeader>
            <CardContent>
                <AreaChart data=rows aria_label="Daily visitors; drag to select a range">
                    <Grid horizontal=true />
                    <SegmentBackground />
                    <SegmentLineFrom stroke_dasharray="3 3" />
                    <SegmentLineTo stroke_dasharray="3 3" />
                    <Area data_key="visitors" label="Visitors" />
                    <XAxis />
                    <YAxis />
                    <ChartTooltip />
                </AreaChart>
            </CardContent>
        </Card>
    }
}
// </area-selection>

// <area-pattern-fade>
fn area_pattern_fade() -> impl IntoView {
    let rows = Row::daily((2026, 10, 1), &[
        ("visitors", &[3142.0, 3336.0, 3675.0, 3408.0, 3264.0, 2779.0, 2524.0, 2921.0, 3394.0, 3611.0, 3717.0, 3838.0, 3438.0, 3069.0, 2919.0, 2905.0, 3294.0, 3759.0, 3892.0, 3976.0, 3351.0]),
    ]);
    view! {
        <Card class="w-full max-w-2xl">
            <CardHeader>
                <CardTitle>"Visitors"</CardTitle>
                <CardDescription>"Hatching and line fade at the ends"</CardDescription>
            </CardHeader>
            <CardContent>
                <AreaChart data=rows aria_label="Daily visitors over hatching that fades at both ends">
                    <PatternArea data_key="visitors" fade_edges=true />
                    <Area data_key="visitors" label="Visitors" fill_opacity=0.0 fade_edges=true />
                    <XAxis />
                    <ChartTooltip />
                </AreaChart>
            </CardContent>
        </Card>
    }
}
// </area-pattern-fade>

// <area-fade-bottom>
fn area_fade_bottom() -> impl IntoView {
    let rows = Row::daily((2026, 10, 1), &[
        ("visitors", &[3142.0, 3336.0, 3675.0, 3408.0, 3264.0, 2779.0, 2524.0, 2921.0, 3394.0, 3611.0, 3717.0, 3838.0, 3438.0, 3069.0, 2919.0, 2905.0, 3294.0, 3759.0, 3892.0, 3976.0, 3351.0]),
    ]);
    view! {
        <Card class="w-full max-w-2xl">
            <CardHeader>
                <CardTitle>"Visitors"</CardTitle>
                <CardDescription>"The fill fades over its bottom 60%"</CardDescription>
            </CardHeader>
            <CardContent>
                <AreaChart data=rows aria_label="Daily visitors with a fill that fades toward the baseline">
                    <Grid horizontal=true />
                    <Area data_key="visitors" label="Visitors" fill_opacity=0.6 fade_bottom=60.0 />
                    <XAxis />
                    <YAxis />
                    <ChartTooltip />
                </AreaChart>
            </CardContent>
        </Card>
    }
}
// </area-fade-bottom>

// <area-custom-labels>
fn area_custom_labels() -> impl IntoView {
    let rows = Row::every(date(2026, 6, 1), 14.0 * DAY, &[("points", &[34.0, 41.0, 38.0, 46.0, 52.0, 49.0, 57.0, 61.0])]);
    let sprints: Vec<String> = (41..49).map(|n| format!("Sprint {n}")).collect();
    view! {
        <Card class="w-full max-w-2xl">
            <CardHeader>
                <CardTitle>"Velocity"</CardTitle>
                <CardDescription>"Sprints, not dates"</CardDescription>
            </CardHeader>
            <CardContent>
                <AreaChart data=rows aria_label="Story points per sprint">
                    <Grid horizontal=true />
                    <Area data_key="points" label="Story points" show_markers=true />
                    <XAxis labels=sprints.clone() show_all_labels=true />
                    <YAxis />
                    <ChartTooltip date_labels=sprints />
                </AreaChart>
            </CardContent>
        </Card>
    }
}
// </area-custom-labels>

// <area-loading>
fn area_loading() -> impl IntoView {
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
                <AreaChart data=rows status=status loading_label="Loading" aria_label="Visitors">
                    <Grid horizontal=true />
                    <Area data_key="visitors" label="Visitors" />
                    <XAxis />
                    <YAxis />
                    <ChartTooltip />
                </AreaChart>
            </CardContent>
        </Card>
    }
}
// </area-loading>
