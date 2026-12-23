//! A diverging bar chart, for survey answers on a scale: disagreement left
//! of the center line, agreement right of it, and the neutral answer split
//! across it. `DivergingBarChart` is the kit's plot on its side; each
//! `DivergingSegment` is one answer, written from most negative to most
//! positive.

// The docs site doesn't use every prop.
#![allow(dead_code)]

use super::chart_frame::LegendHover;
use super::charts::{format_number, next_id, use_chart, CartesianChart, Chart, Margin, Mark, Orientation, Row, Series, Status};
use leptos::prelude::*;

#[derive(Clone, Copy)]
struct Diverging {
    center: &'static str,
    normalize: bool,
    radius: f64,
    bar_size: Option<f64>,
    hover: RwSignal<Option<usize>>,
}

/// The root of a diverging bar chart: one horizontal bar per row, lined up
/// on the neutral point.
#[component]
pub fn DivergingBarChart(
    /// One row per bar, with a count for each answer.
    #[prop(into)]
    data: Signal<Vec<Row>>,
    /// The neutral answer's key: that segment is split in half across the
    /// line. Left out, an odd number of segments splits the middle one and
    /// an even number puts the line between the two halves.
    #[prop(optional)]
    center: &'static str,
    /// Shows shares of each row; false plots the raw counts.
    #[prop(default = true)]
    normalize: bool,
    /// The bars' thickness, in pixels.
    #[prop(optional)]
    bar_size: Option<f64>,
    #[prop(default = 3.0)] radius: f64,
    /// Runs with the hovered answer's index, or `None`.
    #[prop(optional)]
    on_hover_change: Option<Callback<Option<usize>>>,
    #[prop(default = Signal::stored(Status::Ready), into)] status: Signal<Status>,
    #[prop(optional, into)] loading_label: String,
    #[prop(default = 1100.0)] animation_duration: f64,
    #[prop(optional)] margin: Option<Margin>,
    #[prop(default = "2 / 1")] aspect_ratio: &'static str,
    #[prop(optional, into)] class: String,
    #[prop(optional, into)] style: String,
    #[prop(optional, into)] aria_label: String,
    #[prop(optional, into)] aria_description: String,
    children: Children,
) -> impl IntoView {
    super::charts::isolated(move || {
    let hover = use_context::<LegendHover>().map_or_else(|| RwSignal::new(None), |shared| shared.0);
    if let Some(changed) = on_hover_change {
        Effect::new(move |_| changed.run(hover.get()));
    }
    provide_context(Diverging { center, normalize, radius, bar_size, hover });
    view! {
        <CartesianChart
            data=data
            orientation=Orientation::Horizontal
            stacked=true
            status=status
            loading_label=loading_label
            animation_duration=animation_duration
            margin=margin
            aspect_ratio=aspect_ratio
            class=class
            style=style
            aria_label=aria_label
            aria_description=aria_description
        >
            {children()}
        </CartesianChart>
    }
    })
}

/// Where one answer's segment of one row starts and ends on the value
/// axis, and its share or count.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Piece {
    pub row: usize,
    pub segment: usize,
    pub from: f64,
    pub to: f64,
    pub value: f64,
}

/// Lays a row's answers out around zero.
pub fn diverging_pieces(values: &[f64], center: Option<usize>, normalize: bool, row: usize) -> Vec<Piece> {
    let total: f64 = values.iter().sum();
    let scaled: Vec<f64> = values.iter().map(|value| if normalize && total > 0.0 { value / total * 100.0 } else { *value }).collect();
    let count = scaled.len();
    // What lies left of the line: the segments before the middle, and half of a split one.
    let split = center.or((count % 2 == 1).then_some(count / 2));
    let left: f64 = match split {
        Some(middle) => scaled[..middle].iter().sum::<f64>() + scaled[middle] / 2.0,
        None => scaled[..count / 2].iter().sum(),
    };
    let mut at = -left;
    scaled
        .iter()
        .enumerate()
        .map(|(segment, value)| {
            let piece = Piece { row, segment, from: at, to: at + value, value: *value };
            at += value;
            piece
        })
        .collect()
}

fn pieces(chart: Chart, options: Diverging) -> Vec<Piece> {
    let keys: Vec<&'static str> = chart.series().iter().filter(|s| s.kind == Mark::Bar).map(|s| s.key).collect();
    let center = keys.iter().position(|key| *key == options.center);
    chart.rows().iter().enumerate().flat_map(|(i, row)| diverging_pieces(&keys.iter().map(|key| row.get(key).unwrap_or(0.0)).collect::<Vec<_>>(), center, options.normalize, i)).collect()
}

/// One answer, read from `data_key`. Write them in scale order.
#[component]
pub fn DivergingSegment(
    data_key: &'static str,
    /// The answer's name in the tooltip.
    #[prop(optional, into)]
    label: String,
    /// Left out, it takes the next theme color.
    #[prop(optional, into)]
    fill: Option<String>,
) -> impl IntoView {
    let chart = use_chart();
    let options = expect_context::<Diverging>();
    let id = next_id();
    let index = untrack(|| chart.series().iter().filter(|s| s.kind == Mark::Bar).count());
    let fill = fill.unwrap_or_else(|| format!("var(--chart-{})", index % 5 + 1));
    chart.register(Series { id, key: data_key, keys: Vec::new(), label, color: fill.clone(), axis: "left", kind: Mark::Bar, stack: false, zero: true, tooltip: true, dot: false });
    Effect::new(move |_| {
        let reach = pieces(chart, options).iter().fold(0.0f64, |reach, piece| reach.max(piece.from.abs()).max(piece.to.abs()));
        // The line stays in the middle: the scale reaches as far left as right.
        chart.fit(id, "left", -reach, reach, false);
    });
    view! {
        <g data-slot="chart-diverging-segment" class="chart-fade" opacity=move || if options.hover.get().is_some_and(|hovered| hovered != index) { 0.3 } else { 1.0 }>
            {move || {
                if chart.loading() {
                    return ().into_any();
                }
                let rows = chart.rows();
                let slot = chart.slot();
                let thick = options.bar_size.unwrap_or(slot * 0.62).min(slot);
                let count = chart.series().iter().filter(|s| s.kind == Mark::Bar).count();
                pieces(chart, options)
                    .into_iter()
                    .filter(|piece| piece.segment == index && piece.value > 0.0)
                    .map(|piece| {
                        let (x1, x2) = (chart.y("left", piece.from), chart.y("left", piece.to));
                        let y = chart.x(rows[piece.row].x) - thick / 2.0;
                        // Only the bar's two outer ends are rounded.
                        let round = if index == 0 || index + 1 == count { options.radius } else { 0.0 };
                        view! {
                            <rect
                                x=x1 + 0.5
                                y=y
                                width=(x2 - x1 - 1.0).max(0.5)
                                height=thick
                                rx=round
                                fill=fill.clone()
                                on:pointerenter=move |_| options.hover.set(Some(index))
                                on:pointerleave=move |_| options.hover.set(None)
                            />
                        }
                    })
                    .collect_view()
                    .into_any()
            }}
        </g>
    }
}

/// Each segment's share, or count, inside it, where there is room.
#[component]
pub fn DivergingLabels(
    /// The narrowest segment that still gets a label, in pixels.
    #[prop(default = 30.0)]
    min_width: f64,
    #[prop(optional)] format_value: Option<fn(f64) -> String>,
) -> impl IntoView {
    let chart = use_chart();
    let options = expect_context::<Diverging>();
    view! {
        <g data-slot="chart-diverging-labels" class="pointer-events-none chart-fade">
            {move || {
                if chart.loading() {
                    return ().into_any();
                }
                let rows = chart.rows();
                pieces(chart, options)
                    .into_iter()
                    .filter_map(|piece| {
                        let (x1, x2) = (chart.y("left", piece.from), chart.y("left", piece.to));
                        (x2 - x1 >= min_width).then(|| {
                            let text = match format_value {
                                Some(format) => format(piece.value),
                                None if options.normalize => format!("{:.0}%", piece.value),
                                None => format_number(piece.value),
                            };
                            view! { <text x=(x1 + x2) / 2.0 y=chart.x(rows[piece.row].x) + 4.0 text-anchor="middle" fill="var(--background)" class="text-[10px] font-medium tabular-nums">{text}</text> }
                        })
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
    fn the_neutral_answer_straddles_the_line() {
        let pieces = diverging_pieces(&[20.0, 20.0, 60.0], Some(1), true, 0);
        assert_eq!((pieces[0].from, pieces[0].to), (-30.0, -10.0));
        assert_eq!((pieces[1].from, pieces[1].to), (-10.0, 10.0));
        assert_eq!((pieces[2].from, pieces[2].to), (10.0, 70.0));
        // An even number of answers puts the line between the halves.
        let even = diverging_pieces(&[10.0, 30.0, 40.0, 20.0], None, false, 0);
        assert_eq!(even[2].from, 0.0);
    }
}
