//! A slope chart: before and after for each category, as one line between
//! two columns. Rises and falls get their own colors, and the labels at
//! each end push apart rather than overlap. `SlopeChart` is the kit's
//! frame; `Slope` draws the whole chart.

// The docs site doesn't use every prop.
#![allow(dead_code)]

pub use super::chart_frame::ChartFrame as SlopeChart;
use super::chart_frame::{skeleton, use_frame, Skeleton};
use super::charts::{format_number, TooltipRow};
use leptos::prelude::*;

/// Moves label positions apart until each has `gap` pixels to itself,
/// keeping their order.
pub fn spread(mut at: Vec<f64>, gap: f64, low: f64, high: f64) -> Vec<f64> {
    let mut order: Vec<usize> = (0..at.len()).collect();
    order.sort_by(|a, b| at[*a].total_cmp(&at[*b]));
    for _ in 0..24 {
        let mut moved = false;
        for pair in order.windows(2) {
            let overlap = gap - (at[pair[1]] - at[pair[0]]);
            if overlap > 0.01 {
                at[pair[0]] -= overlap / 2.0;
                at[pair[1]] += overlap / 2.0;
                moved = true;
            }
        }
        if let (Some(first), Some(last)) = (order.first(), order.last()) {
            let (under, over) = ((low - at[*first]).max(0.0), (at[*last] - high).max(0.0));
            order.iter().for_each(|i| at[*i] += under - over);
        }
        if !moved {
            break;
        }
    }
    at
}

/// The lines, a dot at each end, the column headings and the labels.
#[component]
pub fn Slope(
    /// The key of the first column's value.
    from: &'static str,
    /// The key of the second column's value.
    to: &'static str,
    /// The first column's heading.
    #[prop(optional, into)]
    from_label: String,
    #[prop(optional, into)] to_label: String,
    /// The color of a line that rises or stays level.
    #[prop(default = "var(--chart-1)".to_string(), into)]
    increase_color: String,
    #[prop(default = "var(--chart-negative, var(--destructive))".to_string(), into)] decrease_color: String,
    #[prop(default = 2.0)] stroke_width: f64,
    /// The name and value at each end of a line.
    #[prop(default = true)]
    show_labels: bool,
    #[prop(optional)] format_value: Option<fn(f64) -> String>,
    /// The other lines' opacity while one is hovered.
    #[prop(default = 0.2)]
    faded_opacity: f64,
) -> impl IntoView {
    let frame = use_frame();
    let print = move |value: f64| format_value.map_or_else(|| format_number(value), |f| f(value));
    let (from_label, to_label) = (StoredValue::new(from_label), StoredValue::new(to_label));
    view! {
        <g data-slot="chart-slope" class="chart-fade">
            {move || {
                let (width, height) = frame.size();
                if frame.loading() {
                    return skeleton(Skeleton::Rows, width, height);
                }
                let rows = frame.rows();
                let lines: Vec<(usize, String, f64, f64)> = rows.iter().enumerate().filter_map(|(i, row)| Some((i, row.label.clone(), row.get(from)?, row.get(to)?))).collect();
                let (low, high) = lines.iter().fold((f64::INFINITY, f64::NEG_INFINITY), |(low, high), line| (low.min(line.2).min(line.3), high.max(line.2).max(line.3)));
                let side = if show_labels { (width * 0.3).clamp(72.0, 170.0) } else { 16.0 };
                let (left, right, top, bottom) = (side, width - side, 34.0, height - 14.0);
                let y = |value: f64| bottom - (value - low) / (high - low).max(1e-9) * (bottom - top);
                let starts = spread(lines.iter().map(|line| y(line.2)).collect(), 14.0, top, bottom);
                let ends = spread(lines.iter().map(|line| y(line.3)).collect(), 14.0, top, bottom);
                view! {
                    <line x1=left x2=left y1=top - 8.0 y2=bottom + 6.0 stroke="var(--border)" />
                    <line x1=right x2=right y1=top - 8.0 y2=bottom + 6.0 stroke="var(--border)" />
                    <text x=left y="14" text-anchor="middle" class="fill-muted-foreground text-[11px] font-medium">{from_label.get_value()}</text>
                    <text x=right y="14" text-anchor="middle" class="fill-muted-foreground text-[11px] font-medium">{to_label.get_value()}</text>
                    {lines
                        .into_iter()
                        .enumerate()
                        .map(|(n, (i, name, a, b))| {
                            let color = if b >= a { increase_color.clone() } else { decrease_color.clone() };
                            let (y1, y2) = (y(a), y(b));
                            let change = b - a;
                            let rows = vec![
                                TooltipRow { color: "var(--muted-foreground)".to_string(), label: from_label.get_value(), value: print(a) },
                                TooltipRow { color: color.clone(), label: to_label.get_value(), value: print(b) },
                                TooltipRow { color: "transparent".to_string(), label: "Change".to_string(), value: format!("{}{}{}", if change > 0.0 { "+" } else { "" }, print(change), if a != 0.0 { format!(" ({:+.0}%)", change / a.abs() * 100.0) } else { String::new() }) },
                            ];
                            let title = name.clone();
                            view! {
                                <g opacity=move || frame.dim(i, faded_opacity)>
                                    <line x1=left y1=y1 x2=right y2=y2 stroke=color.clone() stroke-width=stroke_width stroke-linecap="round" />
                                    // A wide, unseen line makes the thin one easy to point at.
                                    <line x1=left y1=y1 x2=right y2=y2 stroke="transparent" stroke-width="14" style="pointer-events:stroke" on:pointermove=move |ev| frame.show(&ev, i, title.clone(), rows.clone()) />
                                    <circle cx=left cy=y1 r=stroke_width + 2.0 fill=color.clone() />
                                    <circle cx=right cy=y2 r=stroke_width + 2.0 fill=color.clone() />
                                    {show_labels
                                        .then(|| {
                                            view! {
                                                <text x=left - 10.0 y=starts[n] + 4.0 text-anchor="end" class="fill-foreground text-[11px]">
                                                    {name.clone()}
                                                    <tspan class="fill-muted-foreground tabular-nums" dx="6">{print(a)}</tspan>
                                                </text>
                                                <text x=right + 10.0 y=ends[n] + 4.0 text-anchor="start" class="fill-foreground text-[11px]">
                                                    <tspan class="fill-muted-foreground tabular-nums">{print(b)}</tspan>
                                                    <tspan dx="6">{name.clone()}</tspan>
                                                </text>
                                            }
                                        })}
                                </g>
                            }
                        })
                        .collect_view()}
                }
                    .into_any()
            }}
        </g>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn crowded_labels_move_apart_and_stay_in_bounds() {
        let at = spread(vec![50.0, 52.0, 53.0, 120.0], 14.0, 0.0, 200.0);
        let mut sorted = at.clone();
        sorted.sort_by(f64::total_cmp);
        assert!(sorted.windows(2).all(|pair| pair[1] - pair[0] >= 13.9), "{at:?}");
        assert!(at.iter().all(|y| (0.0..=200.0).contains(y)));
        // The order is kept.
        assert!(at[0] < at[1] && at[1] < at[2] && at[2] < at[3]);
    }
}
