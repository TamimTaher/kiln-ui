//! Examples of Bar Chart: one function each, between its markers.

use crate::site::Gallery;
use crate::ui::chart_frame::palette;
use crate::ui::charts::{TooltipIndicator, TooltipRow, YDomain, format_number};
use crate::ui::bar_chart::{Bar, BarChart, BarColumnTrack, BarDepthBack, BarDepthFront, BarDepthProvider, BarPulse, BarSquares, BarXAxis, BarYAxis, ValueLabelPosition};
use crate::ui::button::{Button, Size, Variant};
use crate::ui::card::{Card, CardAction, CardContent, CardDescription, CardHeader, CardTitle};
use crate::ui::chart_frame::ChartLegend;
use crate::ui::charts::{ChartTooltip, Grid, Orientation, Row, Status};
use leptos::prelude::*;

pub const GALLERY: Gallery = Gallery {
    slug: "bar-chart",
    title: "Bar Chart",
    summary: "Bar charts for comparing categories: grouped, stacked and horizontal bars, value labels, negative values, square and 3D bars, linked charts and loading states.",
    examples: &[
        ("bar-default", "Bar Chart", "Bar chart", "One series of monthly bars with a tooltip."),
        ("bar-grouped", "Grouped Bar Chart", "Bar chart", "Two series side by side in each month, with a value axis."),
        ("bar-stacked", "Stacked Bar Chart", "Bar chart", "Three channels stacked into one bar per month, with a legend naming the segments."),
        ("bar-values", "Bar Chart with Value Labels", "Bar chart", "Each value written in its bar, or above it when you ask for outside labels."),
        ("bar-profit-loss", "Bar Chart with Positive and Negative Values", "Bar chart", "Bars grow up or down from a zero line drawn heavier than the grid."),
        ("bar-sources", "Horizontal Bar Chart of Traffic Sources", "Bar chart", "Long names down the side and bars growing to the right."),
        ("bar-squares", "Bar Chart with Squares", "Bar chart", "Bars built from rounded squares over a faint track that fills each column."),
        ("bar-squares-legend", "Square Bar Chart with Legend", "Bar chart", "Two series of square bars and a legend naming them."),
        ("bar-depth", "3D Bar Chart", "Bar chart", "Bars with side and top faces and a glass front, and a pulse on the latest month."),
        ("bar-synced", "Bar Chart with Synced Cursors", "Bar chart", "Two charts on one cursor: hovering a month in either highlights it in both."),
        ("bar-loading", "Bar Chart Loading State", "Bar chart", "A skeleton while the data loads, then the bars grow in."),
        ("bar-series-selector", "Interactive Bar Chart", "Bar chart", "Switch between categories and see their totals and daily counts."),
        ("bar-category-labels", "Bar Chart with Category and Value Labels", "Bar chart", "Category names sit inside horizontal bars and values sit just beyond their ends."),
        ("bar-category-colors", "Bar Chart with Per-Category Colors", "Bar chart", "Each horizontal bar uses its category's own color."),
        ("bar-highlighted", "Bar Chart with a Highlighted Bar", "Bar chart", "A dashed outline keeps one category highlighted while the others remain interactive."),
        ("bar-signed-colors", "Positive and Negative Bars with Category Labels", "Bar chart", "Signed bars use two fills and print the period beside each bar."),
    ],
    source: include_str!("bar_chart.rs"),
    render,
};

fn render(slug: &str) -> AnyView {
    match slug {
        "bar-default" => bar_default().into_any(),
        "bar-grouped" => bar_grouped().into_any(),
        "bar-stacked" => bar_stacked().into_any(),
        "bar-values" => bar_values().into_any(),
        "bar-profit-loss" => bar_profit_loss().into_any(),
        "bar-sources" => bar_sources().into_any(),
        "bar-squares" => bar_squares().into_any(),
        "bar-squares-legend" => bar_squares_legend().into_any(),
        "bar-depth" => bar_depth().into_any(),
        "bar-synced" => bar_synced().into_any(),
        "bar-loading" => bar_loading().into_any(),
        "bar-series-selector" => bar_series_selector().into_any(),
        "bar-category-labels" => bar_category_labels().into_any(),
        "bar-category-colors" => bar_category_colors().into_any(),
        "bar-highlighted" => bar_highlighted().into_any(),
        "bar-signed-colors" => bar_signed_colors().into_any(),
        _ => ().into_any(),
    }
}

// <bar-series-selector>
fn bar_series_selector() -> impl IntoView {
    let feeds: [(&str, [f64; 8]); 2] = [
        ("New accounts", [18.0, 22.0, 17.0, 31.0, 28.0, 34.0, 26.0, 35.0]),
        ("Renewals", [32.0, 27.0, 25.0, 38.0, 26.0, 31.0, 39.0, 42.0]),
    ];
    let active = RwSignal::new(0_usize);
    let rows = Signal::derive(move || Row::daily((2026, 6, 1), &[("count", &feeds[active.get()].1)]));
    view! {
        <div class="grid w-full max-w-2xl gap-4">
            <div class="flex flex-wrap gap-2" role="group" aria-label="Account activity">
                {feeds.into_iter().enumerate().map(|(index, (name, values))| view! {
                    <button type="button" class="rounded-md border border-border px-3 py-2 text-sm aria-pressed:bg-muted" aria-pressed=move || (active.get() == index).to_string() on:click=move |_| active.set(index)>
                        {format!("{name} · {:.0}", values.iter().sum::<f64>())}
                    </button>
                }).collect_view()}
            </div>
            <BarChart data=rows aria_label="Daily account activity for the selected series">
                <Grid horizontal=true />
                <Bar data_key="count" label="Accounts" />
                <BarXAxis />
                <ChartTooltip />
            </BarChart>
        </div>
    }
}
// </bar-series-selector>

// <bar-category-labels>
fn bar_category_labels() -> impl IntoView {
    let rows = Row::categories(&["Search", "Newsletter", "Partner", "Direct", "Social"], &[("visits", &[92.0, 66.0, 79.0, 54.0, 43.0])]);
    view! {
        <BarChart data=rows orientation=Orientation::Horizontal y_domains=vec![("left", YDomain::Fixed(0.0, 114.0))] class="max-w-2xl" aria_label="Traffic sources with labels inside and counts outside the bars">
            <Grid vertical=true />
            <Bar data_key="visits" label="Visits" show_category_label=true show_value=true value_label_position=ValueLabelPosition::Outside />
            <ChartTooltip panel_indicator=TooltipIndicator::Line />
        </BarChart>
    }
}
// </bar-category-labels>

// <bar-category-colors>
fn bar_category_colors() -> impl IntoView {
    let rows = Row::categories(&["Search", "Newsletter", "Partner", "Direct", "Social"], &[("visits", &[92.0, 66.0, 79.0, 54.0, 43.0])]);
    let color = Callback::new(|row: Row| palette(row.x as usize));
    view! {
        <BarChart data=rows orientation=Orientation::Horizontal class="max-w-2xl" aria_label="Traffic sources with a distinct color per category">
            <Bar data_key="visits" label="Visits" row_fill=color />
            <BarYAxis width=78.0 />
            <ChartTooltip rows=Callback::new(move |row: Row| vec![TooltipRow {
                color: color.run(row.clone()), label: "Visits".into(), value: format_number(row.get("visits").unwrap_or_default()),
            }]) />
        </BarChart>
    }
}
// </bar-category-colors>

// <bar-highlighted>
fn bar_highlighted() -> impl IntoView {
    let rows = Row::categories(&["Search", "Newsletter", "Partner", "Direct", "Social"], &[("visits", &[92.0, 66.0, 79.0, 54.0, 43.0])]);
    let color = Callback::new(|row: Row| palette(row.x as usize));
    view! {
        <BarChart data=rows class="max-w-2xl" aria_label="Visits with the partner category outlined">
            <Grid horizontal=true />
            <Bar data_key="visits" label="Visits" highlighted_index=2 row_fill=color faded_opacity=1.0 />
            <BarXAxis />
            <ChartTooltip show_crosshair=false />
        </BarChart>
    }
}
// </bar-highlighted>

// <bar-signed-colors>
fn bar_signed_colors() -> impl IntoView {
    let rows = Row::categories(&["Jan", "Feb", "Mar", "Apr", "May", "Jun"], &[("net", &[29.0, -23.0, 38.0, -45.0, 8.0, 32.0])]);
    view! {
        <BarChart data=rows y_domains=vec![("left", YDomain::Fixed(-60.0, 60.0))] class="max-w-2xl" aria_label="Monthly gains and losses with signed colors">
            <Grid horizontal=true highlight_row_values=vec![0.0] />
            <Bar data_key="net" label="Net orders" show_value=true value_label_position=ValueLabelPosition::Outside
                value_label=Callback::new(|row: Row| row.label)
                row_fill=Callback::new(|row: Row| if row.get("net").unwrap_or_default() >= 0.0 { "var(--chart-1)".into() } else { "var(--chart-4)".into() })
            />
            <ChartTooltip panel_indicator=TooltipIndicator::None />
        </BarChart>
    }
}
// </bar-signed-colors>


// <bar-default>
fn bar_default() -> impl IntoView {
    let rows = Row::categories(&["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug"], &[
        ("orders", &[327.0, 431.0, 370.0, 255.0, 235.0, 361.0, 439.0, 398.0]),
    ]);
    view! {
        <Card class="w-full max-w-2xl">
            <CardHeader>
                <CardTitle>"Orders"</CardTitle>
                <CardDescription>"By month"</CardDescription>
            </CardHeader>
            <CardContent>
                <BarChart data=rows aria_label="Orders by month">
                    <Grid horizontal=true />
                    <Bar data_key="orders" label="Orders" />
                    <BarXAxis />
                    <ChartTooltip />
                </BarChart>
            </CardContent>
        </Card>
    }
}
// </bar-default>

// <bar-grouped>
fn bar_grouped() -> impl IntoView {
    let rows = Row::categories(&["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug"], &[
        ("desktop", &[327.0, 431.0, 370.0, 255.0, 235.0, 361.0, 439.0, 398.0]),
        ("mobile", &[168.0, 259.0, 222.0, 136.0, 251.0, 320.0, 262.0, 189.0]),
    ]);
    view! {
        <Card class="w-full max-w-2xl">
            <CardHeader>
                <CardTitle>"Bar Chart"</CardTitle>
                <CardDescription>"Desktop and mobile orders by month"</CardDescription>
            </CardHeader>
            <CardContent>
                <BarChart data=rows aria_label="Desktop and mobile orders by month">
                    <Grid horizontal=true />
                    <Bar data_key="desktop" label="Desktop" />
                    <Bar data_key="mobile" label="Mobile" fill="var(--chart-3)" />
                    <BarXAxis />
                    <BarYAxis />
                    <ChartTooltip panel_indicator=TooltipIndicator::Dashed />
                </BarChart>
            </CardContent>
        </Card>
    }
}
// </bar-grouped>

// <bar-stacked>
fn bar_stacked() -> impl IntoView {
    let rows = Row::categories(&["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug"], &[
        ("organic", &[212.0, 248.0, 231.0, 270.0, 295.0, 310.0, 342.0, 361.0]),
        ("paid", &[140.0, 122.0, 168.0, 151.0, 190.0, 174.0, 205.0, 188.0]),
        ("referral", &[48.0, 61.0, 55.0, 72.0, 66.0, 81.0, 77.0, 94.0]),
    ]);
    view! {
        <Card class="w-full max-w-2xl">
            <CardHeader>
                <CardTitle>"Sign-ups by channel"</CardTitle>
                <CardDescription>"Stacked, with a 2 px gap"</CardDescription>
            </CardHeader>
            <CardContent>
                <BarChart data=rows stacked=true stack_gap=2.0 aria_label="Sign-ups by month, stacked by channel">
                    <Grid horizontal=true />
                    <Bar data_key="organic" label="Organic" />
                    <Bar data_key="paid" label="Paid" fill="var(--chart-3)" />
                    <Bar data_key="referral" label="Referral" fill="var(--chart-5)" />
                    <BarXAxis />
                    <BarYAxis />
                    <ChartTooltip />
                </BarChart>
                <ChartLegend class="mt-3" items=vec![
                    ("Organic".into(), "var(--chart-1)".into()),
                    ("Paid".into(), "var(--chart-3)".into()),
                    ("Referral".into(), "var(--chart-5)".into()),
                ] />
            </CardContent>
        </Card>
    }
}
// </bar-stacked>

// <bar-values>
fn bar_values() -> impl IntoView {
    let rows = Row::categories(&["Q1", "Q2", "Q3", "Q4"], &[("last", &[412.0, 468.0, 455.0, 530.0]), ("this", &[498.0, 541.0, 577.0, 640.0])]);
    view! {
        <Card class="w-full max-w-2xl">
            <CardHeader>
                <CardTitle>"Revenue by quarter"</CardTitle>
                <CardDescription>"In thousands of dollars"</CardDescription>
            </CardHeader>
            <CardContent>
                <BarChart data=rows aria_label="Revenue by quarter for two years">
                    <Grid horizontal=true />
                    <Bar data_key="last" label="2025" fill="var(--chart-2)" show_value=true value_label_formatter=|value| format!("{value:.0}k") />
                    <Bar data_key="this" label="2026" fill="var(--chart-4)" show_value=true value_label_position=ValueLabelPosition::Outside value_label_formatter=|value| format!("{value:.0}k") />
                    <BarXAxis />
                    <ChartTooltip />
                </BarChart>
            </CardContent>
        </Card>
    }
}
// </bar-values>

// <bar-profit-loss>
fn bar_profit_loss() -> impl IntoView {
    let rows = Row::categories(&["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug"], &[("net", &[42.0, 65.0, -18.0, 23.0, -37.0, -9.0, 51.0, 74.0])]);
    view! {
        <Card class="w-full max-w-2xl">
            <CardHeader>
                <CardTitle>"Net new customers"</CardTitle>
                <CardDescription>"Sign-ups minus cancellations"</CardDescription>
            </CardHeader>
            <CardContent>
                <BarChart data=rows aria_label="Net new customers by month">
                    <Grid horizontal=true highlight_row_values=vec![0.0] />
                    <Bar data_key="net" label="Net new" />
                    <BarXAxis />
                    <BarYAxis />
                    <ChartTooltip />
                </BarChart>
            </CardContent>
        </Card>
    }
}
// </bar-profit-loss>

// <bar-sources>
fn bar_sources() -> impl IntoView {
    let rows = Row::categories(&["/pricing", "/docs/install", "/blog/launch", "/changelog", "/docs/theming", "/careers"], &[("views", &[18400.0, 14200.0, 11800.0, 7600.0, 6900.0, 3100.0])]);
    view! {
        <Card class="w-full max-w-2xl">
            <CardHeader>
                <CardTitle>"Top pages"</CardTitle>
                <CardDescription>"Views this week"</CardDescription>
            </CardHeader>
            <CardContent>
                <BarChart data=rows orientation=Orientation::Horizontal aspect_ratio="16 / 10" aria_label="Page views this week by page">
                    <Grid vertical=true />
                    <Bar data_key="views" label="Views" />
                    <BarXAxis />
                    <BarYAxis width=108.0 />
                    <ChartTooltip />
                </BarChart>
            </CardContent>
        </Card>
    }
}
// </bar-sources>

// <bar-squares>
fn bar_squares() -> impl IntoView {
    let rows = Row::categories(&["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"], &[("commits", &[34.0, 48.0, 41.0, 56.0, 38.0, 12.0, 7.0])]);
    view! {
        <Card class="w-full max-w-2xl">
            <CardHeader>
                <CardTitle>"Commits"</CardTitle>
                <CardDescription>"By weekday"</CardDescription>
            </CardHeader>
            <CardContent>
                <BarChart data=rows aria_label="Commits by weekday">
                    <BarColumnTrack />
                    <BarSquares data_key="commits" label="Commits" gradient=true />
                    <BarXAxis />
                    <ChartTooltip />
                </BarChart>
            </CardContent>
        </Card>
    }
}
// </bar-squares>

// <bar-squares-legend>
fn bar_squares_legend() -> impl IntoView {
    let rows = Row::categories(&["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"], &[
        ("commits", &[34.0, 48.0, 41.0, 56.0, 38.0, 12.0, 7.0]),
        ("reviews", &[21.0, 30.0, 36.0, 28.0, 33.0, 5.0, 2.0]),
    ]);
    view! {
        <Card class="w-full max-w-2xl">
            <CardHeader>
                <CardTitle>"Commits and reviews"</CardTitle>
                <CardDescription>"By weekday"</CardDescription>
            </CardHeader>
            <CardContent>
                <BarChart data=rows aria_label="Commits and reviews by weekday">
                    <BarSquares data_key="commits" label="Commits" />
                    <BarSquares data_key="reviews" label="Reviews" fill="var(--chart-3)" />
                    <BarXAxis />
                    <ChartTooltip />
                </BarChart>
                <ChartLegend class="mt-3 justify-center" items=vec![("Commits".to_string(), "var(--chart-1)".to_string()), ("Reviews".to_string(), "var(--chart-3)".to_string())] />
            </CardContent>
        </Card>
    }
}
// </bar-squares-legend>

// <bar-depth>
fn bar_depth() -> impl IntoView {
    let rows = Row::categories(&["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug"], &[("shipments", &[509.0, 626.0, 611.0, 549.0, 498.0, 601.0, 738.0, 743.0])]);
    view! {
        <Card class="w-full max-w-2xl">
            <CardHeader>
                <CardTitle>"Shipments"</CardTitle>
                <CardDescription>"This month marked"</CardDescription>
            </CardHeader>
            <CardContent>
                <BarChart data=rows aria_label="Shipments by month, with August marked">
                    <Grid horizontal=true />
                    <BarDepthProvider depth=9.0>
                        <BarDepthBack />
                        <Bar data_key="shipments" label="Shipments" radius=0.0 />
                        <BarDepthFront />
                    </BarDepthProvider>
                    <BarPulse index=7 />
                    <BarXAxis />
                    <ChartTooltip />
                </BarChart>
            </CardContent>
        </Card>
    }
}
// </bar-depth>

// <bar-synced>
fn bar_synced() -> impl IntoView {
    let rows = Signal::stored(Row::categories(&["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug"], &[
        ("orders", &[858.0, 1036.0, 988.0, 848.0, 742.0, 924.0, 1111.0, 1090.0]),
        ("returns", &[69.0, 74.0, 70.0, 54.0, 61.0, 86.0, 70.0, 54.0]),
    ]));
    view! {
        <div class="grid w-full max-w-3xl gap-4 sm:grid-cols-2">
            {[("orders", "Orders", "var(--chart-1)"), ("returns", "Returns", "var(--chart-4)")]
                .into_iter()
                .map(|(key, name, color)| {
                    view! {
                        <div class="rounded-xl border border-border p-4">
                            <p class="mb-3 text-sm font-medium">{name}</p>
                            <BarChart data=rows sync_id="orders-and-returns" aspect_ratio="4 / 3" aria_label=format!("{name} by month")>
                                <Grid horizontal=true />
                                <Bar data_key=key label=name fill=color />
                                <BarXAxis />
                                <ChartTooltip />
                            </BarChart>
                        </div>
                    }
                })
                .collect_view()}
        </div>
    }
}
// </bar-synced>

// <bar-loading>
fn bar_loading() -> impl IntoView {
    let status = RwSignal::new(Status::Loading);
    let rows = Row::categories(&["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug"], &[
        ("desktop", &[327.0, 431.0, 370.0, 255.0, 235.0, 361.0, 439.0, 398.0]),
        ("mobile", &[168.0, 259.0, 222.0, 136.0, 251.0, 320.0, 262.0, 189.0]),
    ]);
    view! {
        <Card class="w-full max-w-2xl">
            <CardHeader>
                <CardTitle>"Orders"</CardTitle>
                <CardDescription>"Toggle the status"</CardDescription>
                <CardAction>
                    <Button variant=Variant::Outline size=Size::Sm on:click=move |_| status.update(|now| *now = if *now == Status::Loading { Status::Ready } else { Status::Loading })>
                        {move || if status.get() == Status::Loading { "Show data" } else { "Show loading" }}
                    </Button>
                </CardAction>
            </CardHeader>
            <CardContent>
                <BarChart data=rows status=status loading_label="Loading" aria_label="Orders by month">
                    <Grid horizontal=true />
                    <Bar data_key="desktop" label="Desktop" />
                    <BarXAxis />
                    <BarYAxis />
                    <ChartTooltip />
                </BarChart>
            </CardContent>
        </Card>
    }
}
// </bar-loading>
