//! The tooltip's extra parts: the pieces to build your own panel from, and
//! a price crosshair that reads a value off the y axis. `ChartTooltip`
//! itself lives with the chart kit, in `charts.rs`.

// The docs site doesn't use every prop.
#![allow(dead_code)]

pub use super::charts::ChartTooltip;
use super::charts::{format_number, tooltip_panel, use_chart, AxisSide, TooltipRow};
use leptos::prelude::*;

/// The default panel's contents: a title and a row per entry. For a
/// `content` callback that only wants different rows under its own title.
#[component]
pub fn TooltipContent(#[prop(into)] title: String, rows: Vec<TooltipRow>) -> impl IntoView {
    tooltip_panel(title, rows)
}

/// A panel's first line.
#[component]
pub fn TooltipHeader(children: Children) -> impl IntoView {
    view! { <p data-slot="chart-tooltip-header" class="mb-1.5 font-medium text-foreground">{children()}</p> }
}

/// One line of a panel: a name on the left, its value on the right, and a
/// dot in `color` if it has one.
#[component]
pub fn TooltipDetail(#[prop(into)] label: String, #[prop(into)] value: String, #[prop(optional, into)] color: String) -> impl IntoView {
    view! {
        <div data-slot="chart-tooltip-detail" class="flex items-center gap-2 py-0.5">
            {(!color.is_empty()).then(|| view! { <span class="size-2 shrink-0 rounded-full" style=format!("background:{color}")></span> })}
            <span class="text-muted-foreground">{label}</span>
            <span class="ml-auto pl-4 font-medium tabular-nums text-foreground">{value}</span>
        </div>
    }
}

/// A crosshair that follows the pointer and prints the value under it on
/// the y axis, the way a price chart does. Upright charts only.
#[component]
pub fn ChartCrosshair(
    /// The line across the plot, at the pointer's height.
    #[prop(default = true)]
    horizontal: bool,
    /// A line down the plot at the pointer, between rows as well as on them.
    #[prop(optional)]
    vertical: bool,
    /// A series' key. The line then sits on the hovered row's value instead of under the pointer.
    #[prop(optional)]
    snap_key: &'static str,
    /// The scale the value is read off.
    #[prop(default = "left")]
    y_axis_id: &'static str,
    /// The side of the plot the value is printed on.
    #[prop(default = AxisSide::Right)]
    side: AxisSide,
    #[prop(default = true)] show_value_label: bool,
    #[prop(optional)] format_value: Option<fn(f64) -> String>,
    #[prop(optional)] prefix: &'static str,
    #[prop(optional)] suffix: &'static str,
    #[prop(default = "var(--muted-foreground)")] stroke: &'static str,
    #[prop(default = "3 3")] stroke_dasharray: &'static str,
) -> impl IntoView {
    let chart = use_chart();
    view! {
        <g data-slot="chart-price-crosshair" class="pointer-events-none">
            {move || {
                if chart.loading() {
                    return None;
                }
                let (px, py) = chart.pointer.get()?;
                let (width, height) = chart.plot();
                let (low, high) = chart.y_domain(y_axis_id);
                let snapped = if snap_key.is_empty() { None } else { chart.active.get().and_then(|index| chart.rows().get(index).and_then(|row| row.get(snap_key))) };
                let (value, y) = match snapped {
                    Some(value) => (value, chart.y(y_axis_id, value)),
                    None => (low + (1.0 - py / height) * (high - low), py),
                };
                let text = format!("{prefix}{}{suffix}", format_value.map_or_else(|| format_number(value), |f| f(value)));
                // ponytail: the pill's width is guessed from the text's length; measure it if a font ever makes the guess show.
                let pill = text.chars().count() as f64 * 6.4 + 12.0;
                let left = if side == AxisSide::Right { width + 2.0 } else { -pill - 2.0 };
                Some(view! {
                    {horizontal.then(|| view! { <line x1="0" y1=y x2=width y2=y stroke=stroke stroke-width="1" stroke-dasharray=stroke_dasharray /> })}
                    {vertical.then(|| view! { <line x1=px y1="0" x2=px y2=height stroke=stroke stroke-width="1" stroke-dasharray=stroke_dasharray /> })}
                    {show_value_label
                        .then(|| {
                            view! {
                                <rect x=left y=y - 9.0 width=pill height="18" rx="4" fill="var(--foreground)" />
                                <text x=left + pill / 2.0 y=y + 3.5 text-anchor="middle" class="fill-background text-[10px] font-medium tabular-nums">{text}</text>
                            }
                        })}
                })
            }}
        </g>
    }
}
