//! A waffle chart: shares as cells you can count, easier to compare than
//! pie slices when the parts are small. Give it a total and the leftover
//! cells become a progress track.

// The docs site doesn't use every prop.
#![allow(dead_code)]

use super::chart_frame::{skeleton, use_frame, ChartFrame, Datum, Skeleton};
use super::charts::{format_number, Status, TooltipRow};
use leptos::prelude::*;

/// A cell's shape.
#[derive(Clone, Copy, PartialEq, Default, Debug)]
pub enum WaffleShape {
    #[default]
    Square,
    Circle,
}

/// Which way the cells fill.
#[derive(Clone, Copy, PartialEq, Default, Debug)]
pub enum WaffleFill {
    /// Left to right, row by row.
    #[default]
    Rows,
    /// Top to bottom, column by column, so each category reads as a band.
    Columns,
}

/// How many of `cells` each value gets. Values round to whole cells by
/// largest remainder, so the cells handed out add up to the right share.
pub fn share_cells(values: &[f64], whole: f64, cells: usize) -> Vec<usize> {
    let exact: Vec<f64> = values.iter().map(|value| value.max(0.0) / whole.max(1e-12) * cells as f64).collect();
    let mut counts: Vec<usize> = exact.iter().map(|share| share.floor() as usize).collect();
    let wanted = (exact.iter().sum::<f64>().round() as usize).min(cells);
    let mut order: Vec<usize> = (0..values.len()).collect();
    order.sort_by(|a, b| (exact[*b] - exact[*b].floor()).total_cmp(&(exact[*a] - exact[*a].floor())));
    let mut given: usize = counts.iter().sum();
    for index in order {
        if given >= wanted {
            break;
        }
        counts[index] += 1;
        given += 1;
    }
    counts
}

#[derive(Clone)]
struct Waffle {
    data: Signal<Vec<Datum>>,
    total: Option<f64>,
    columns: usize,
    rows: usize,
    gap: f64,
    shape: WaffleShape,
    radius: f64,
    fill: WaffleFill,
    colors: Vec<&'static str>,
    format_value: Option<fn(f64) -> String>,
    value_label: &'static str,
}

/// The whole grid, drawn from the data. Its only child is an optional
/// `ChartTooltip`.
#[component]
pub fn WaffleChart(
    /// The categories: a label and a value each, filled in order.
    #[prop(into)]
    data: Signal<Vec<Datum>>,
    /// What every cell together stands for. Above the values' sum, the
    /// cells past the sum stay empty.
    #[prop(optional)]
    total: Option<f64>,
    #[prop(default = 10)] columns: usize,
    #[prop(default = 10)] rows: usize,
    /// Pixels between cells.
    #[prop(default = 3.0)]
    gap: f64,
    #[prop(optional)] shape: WaffleShape,
    /// A square cell's corner radius.
    #[prop(default = 3.0)]
    radius: f64,
    #[prop(optional)] fill: WaffleFill,
    /// A color per category, in place of the theme's.
    #[prop(optional)]
    colors: Vec<&'static str>,
    #[prop(optional)] format_value: Option<fn(f64) -> String>,
    /// What the tooltip calls the value.
    #[prop(default = "Value")]
    value_label: &'static str,
    /// The hovered category, to read, to set, or to share with a legend.
    #[prop(optional)]
    hovered_index: Option<RwSignal<Option<usize>>>,
    #[prop(optional)] on_hover_change: Option<Callback<Option<usize>>>,
    #[prop(default = Signal::stored(Status::Ready), into)] status: Signal<Status>,
    #[prop(optional, into)] loading_label: String,
    #[prop(default = 900.0)] animation_duration: f64,
    /// The chart's shape. Left out, it follows the grid: square for 10 by 10.
    #[prop(optional)]
    aspect_ratio: &'static str,
    #[prop(optional, into)] class: String,
    #[prop(optional, into)] style: String,
    #[prop(optional, into)] aria_label: String,
    #[prop(optional, into)] aria_description: String,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    let (columns, rows) = (columns.max(1), rows.max(1));
    let shape_style = if aspect_ratio.is_empty() && !style.contains("height") { format!("aspect-ratio:{columns} / {rows};{style}") } else { style };
    let waffle = Waffle { data, total, columns, rows, gap, shape, radius, fill, colors, format_value, value_label };
    view! {
        <ChartFrame
            status=status
            loading_label=loading_label
            animation_duration=animation_duration
            aspect_ratio=if aspect_ratio.is_empty() { "1 / 1" } else { aspect_ratio }
            class=class
            style=shape_style
            aria_label=if aria_label.is_empty() { "Waffle chart".to_string() } else { aria_label }
            aria_description=aria_description
            hover_index=hovered_index
            on_hover_change=on_hover_change
        >
            {children.map(|children| children())}
            <WaffleCells waffle=waffle />
        </ChartFrame>
    }
}

#[component]
fn WaffleCells(waffle: Waffle) -> impl IntoView {
    let frame = use_frame();
    view! {
        <g data-slot="waffle-cells" class="chart-fade">
            {move || {
                let (width, height) = frame.size();
                if frame.loading() {
                    return skeleton(Skeleton::Blocks, width, height);
                }
                let items = waffle.data.get();
                let sum: f64 = items.iter().map(|item| item.value.max(0.0)).sum();
                // A total below the sum is ignored.
                let whole = waffle.total.filter(|total| *total > sum).unwrap_or(sum);
                let cells = waffle.columns * waffle.rows;
                let counts = share_cells(&items.iter().map(|item| item.value).collect::<Vec<_>>(), whole, cells);
                // Which category each cell belongs to, in fill order.
                let owners: Vec<Option<usize>> = counts.iter().enumerate().flat_map(|(i, count)| std::iter::repeat(Some(i)).take(*count)).chain(std::iter::repeat(None)).take(cells).collect();
                let size = ((width - waffle.gap * (waffle.columns as f64 - 1.0)) / waffle.columns as f64).min((height - waffle.gap * (waffle.rows as f64 - 1.0)) / waffle.rows as f64).max(1.0);
                let (left, top) = ((width - size * waffle.columns as f64 - waffle.gap * (waffle.columns as f64 - 1.0)) / 2.0, (height - size * waffle.rows as f64 - waffle.gap * (waffle.rows as f64 - 1.0)) / 2.0);
                owners
                    .into_iter()
                    .enumerate()
                    .map(|(n, owner)| {
                        let (column, row) = match waffle.fill {
                            WaffleFill::Rows => (n % waffle.columns, n / waffle.columns),
                            WaffleFill::Columns => (n / waffle.rows, n % waffle.rows),
                        };
                        let (x, y) = (left + column as f64 * (size + waffle.gap), top + row as f64 * (size + waffle.gap));
                        let color = owner.map_or("var(--muted-foreground)".to_string(), |i| if !items[i].color.is_empty() { items[i].color.clone() } else if waffle.colors.is_empty() { items[i].paint(i) } else { waffle.colors[i % waffle.colors.len()].to_string() });
                        let tip = owner.map(|i| {
                            let value = waffle.format_value.map_or_else(|| format_number(items[i].value), |f| f(items[i].value));
                            (i, items[i].label.clone(), vec![TooltipRow { color: color.clone(), label: waffle.value_label.to_string(), value }, TooltipRow { color: "transparent".to_string(), label: "Share".to_string(), value: format!("{:.1}%", items[i].value / whole.max(1e-12) * 100.0) }])
                        });
                        let round = if waffle.shape == WaffleShape::Circle { size / 2.0 } else { waffle.radius.min(size / 2.0) };
                        view! {
                            <rect
                                x=x
                                y=y
                                width=size
                                height=size
                                rx=round
                                fill=color
                                fill-opacity=if owner.is_some() { 1.0 } else { 0.14 }
                                opacity=move || owner.map_or(1.0, |i| frame.dim(i, 0.3))
                                on:pointermove=move |ev| {
                                    match tip.clone() {
                                        Some((i, title, rows)) => frame.show(&ev, i, title, rows),
                                        None => frame.hide(),
                                    }
                                }
                            />
                        }
                    })
                    .collect_view()
                    .into_any()
            }}
        </g>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cells_add_up_and_the_leftover_goes_to_the_largest_remainders() {
        // 41.6, 33.4 and 25 percent of a hundred cells.
        assert_eq!(share_cells(&[416.0, 334.0, 250.0], 1000.0, 100), vec![42, 33, 25]);
        // Against a larger total, some cells stay empty.
        let counts = share_cells(&[4260.0], 6000.0, 100);
        assert_eq!(counts, vec![71]);
        assert_eq!(share_cells(&[1.0, 1.0, 1.0], 3.0, 10).iter().sum::<usize>(), 10);
    }
}
