//! A stream chart: how a mix shifts over time, as layers around a moving
//! baseline or as shares of 100%. Labels sit inside each layer where it is
//! thickest.

// The docs site doesn't use every prop.
#![allow(dead_code)]

use super::chart_frame::{palette, skeleton, use_frame, ChartFrame, LegendHover, Skeleton, Tip};
use super::chart_plot::{use_plot, Plot, Scale};
use super::charts::{area_path, format_number, next_id, Curve, Row, Status, TooltipRow};
use leptos::prelude::*;

/// Where the stack sits.
#[derive(Clone, Copy, PartialEq, Default, Debug)]
pub enum StreamOffset {
    /// Moves the baseline to keep the layers calm.
    #[default]
    Wiggle,
    /// Centers the stack on zero.
    Silhouette,
    /// Fills every date to 100%.
    Expand,
    /// A plain stacked area, from zero.
    None,
}

/// Which layers go where in the stack.
#[derive(Clone, Copy, PartialEq, Default, Debug)]
pub enum StreamOrder {
    /// The largest layers in the middle.
    #[default]
    InsideOut,
    /// The order you wrote them in.
    None,
}

/// Stacks layers of values. `values[layer][row]` goes in; out comes, for
/// each layer in its drawn order, the layer's index and its bottom and top
/// at every row.
pub fn stack(values: &[Vec<f64>], offset: StreamOffset, order: StreamOrder) -> Vec<(usize, Vec<(f64, f64)>)> {
    let (layers, rows) = (values.len(), values.first().map_or(0, Vec::len));
    let mut placed: Vec<usize> = (0..layers).collect();
    if order == StreamOrder::InsideOut {
        // Largest first, dealt alternately to the top and the bottom of the pile.
        let mut by_size = placed.clone();
        by_size.sort_by(|a, b| values[*b].iter().sum::<f64>().total_cmp(&values[*a].iter().sum::<f64>()));
        let (mut top, mut bottom) = (Vec::new(), Vec::new());
        for (rank, layer) in by_size.into_iter().enumerate() {
            if rank % 2 == 0 {
                bottom.push(layer);
            } else {
                top.push(layer);
            }
        }
        bottom.reverse();
        placed = bottom.into_iter().chain(top).collect();
    }
    let total = |row: usize| values.iter().map(|layer| layer[row]).sum::<f64>();
    let scaled = |layer: usize, row: usize| if offset == StreamOffset::Expand { values[layer][row] / total(row).max(1e-12) } else { values[layer][row] };
    // The baseline at each row.
    let mut base = vec![0.0; rows];
    match offset {
        StreamOffset::Silhouette => (0..rows).for_each(|row| base[row] = -total(row) / 2.0),
        StreamOffset::Wiggle => {
            let mut y = 0.0;
            for row in 1..rows {
                let (mut sum, mut weighted) = (0.0, 0.0);
                for (i, layer) in placed.iter().enumerate() {
                    let (now, before) = (values[*layer][row], values[*layer][row - 1]);
                    // How far this layer's middle moved: half its own change, plus all of the ones under it.
                    let moved = (now - before) / 2.0 + placed[..i].iter().map(|under| values[*under][row] - values[*under][row - 1]).sum::<f64>();
                    sum += now;
                    weighted += moved * now;
                }
                if sum > 0.0 {
                    y -= weighted / sum;
                }
                base[row] = y;
            }
        }
        _ => {}
    }
    let mut floor = base;
    placed
        .into_iter()
        .map(|layer| {
            let band: Vec<(f64, f64)> = (0..rows).map(|row| (floor[row], floor[row] + scaled(layer, row))).collect();
            band.iter().enumerate().for_each(|(row, (_, top))| floor[row] = *top);
            (layer, band)
        })
        .collect()
}

#[derive(Clone, Copy)]
struct Streams {
    data: Signal<Vec<Row>>,
    keys: RwSignal<Vec<(usize, &'static str, String, String)>>,
    stacked: Memo<Vec<(usize, Vec<(f64, f64)>)>>,
    curve: Curve,
    expand: bool,
    format_value: Option<fn(f64) -> String>,
    hover: RwSignal<Option<usize>>,
}

/// The root of a stream chart: it stacks the layers and handles hover.
#[component]
pub fn StreamChart(
    /// One row per date, with a number for each layer.
    #[prop(into)]
    data: Signal<Vec<Row>>,
    #[prop(optional)] offset: StreamOffset,
    #[prop(optional)] order: StreamOrder,
    /// How a layer's edges run between dates: Smooth eases past the points,
    /// Monotone passes through each value.
    #[prop(default = Curve::Smooth)]
    curve: Curve,
    #[prop(optional)] format_value: Option<fn(f64) -> String>,
    /// Runs with the hovered layer's index, or `None`.
    #[prop(optional)]
    on_hover_change: Option<Callback<Option<usize>>>,
    #[prop(default = Signal::stored(Status::Ready), into)] status: Signal<Status>,
    #[prop(optional, into)] loading_label: String,
    #[prop(default = 900.0)] animation_duration: f64,
    #[prop(default = "2 / 1")] aspect_ratio: &'static str,
    #[prop(optional, into)] class: String,
    #[prop(optional, into)] style: String,
    #[prop(optional, into)] aria_label: String,
    #[prop(optional, into)] aria_description: String,
    children: Children,
) -> impl IntoView {
    super::charts::isolated(move || {
    let keys = RwSignal::new(Vec::<(usize, &'static str, String, String)>::new());
    let hover = use_context::<LegendHover>().map_or_else(|| RwSignal::new(None), |shared| shared.0);
    if let Some(changed) = on_hover_change {
        Effect::new(move |_| changed.run(hover.get()));
    }
    let stacked = Memo::new(move |_| {
        let series = keys.get();
        let values: Vec<Vec<f64>> = data.with(|rows| series.iter().map(|key| rows.iter().map(|row| row.get(key.1).unwrap_or(0.0).max(0.0)).collect()).collect());
        stack(&values, offset, order)
    });
    let x = Signal::derive(move || data.with(|rows| Scale::Time(rows.first().map_or(0.0, |row| row.x), rows.last().map_or(1.0, |row| row.x))));
    let y = Signal::derive(move || {
        let (low, high) = stacked.with(|layers| layers.iter().flat_map(|layer| layer.1.iter()).fold((f64::INFINITY, f64::NEG_INFINITY), |(low, high), (bottom, top)| (low.min(*bottom), high.max(*top))));
        if low.is_finite() { Scale::Linear(low, if high > low { high } else { low + 1.0 }) } else { Scale::Linear(0.0, 1.0) }
    });
    provide_context(Streams { data, keys, stacked, curve, expand: offset == StreamOffset::Expand, format_value, hover });
    provide_context(Plot::new(x, y));
    view! {
        <ChartFrame
            data=data
            status=status
            loading_label=loading_label
            animation_duration=animation_duration
            aspect_ratio=aspect_ratio
            class=class
            style=style
            aria_label=if aria_label.is_empty() { "Stream chart".to_string() } else { aria_label }
            aria_description=aria_description
            hover_index=RwSignal::new(None::<usize>)
        >
            {children()}
        </ChartFrame>
    }
    })
}

/// One layer, read from `data_key`.
#[component]
pub fn Stream(
    data_key: &'static str,
    /// The layer's name: in its label and in the tooltip.
    #[prop(optional, into)]
    label: String,
    /// Left out, it takes the next theme color.
    #[prop(optional, into)]
    fill: Option<String>,
) -> impl IntoView {
    let (frame, plot, streams) = (use_frame(), use_plot(), expect_context::<Streams>());
    let id = next_id();
    let index = streams.keys.with_untracked(Vec::len);
    let color = fill.unwrap_or_else(|| palette(index));
    let name = if label.is_empty() { data_key.to_string() } else { label.clone() };
    streams.keys.update(|all| all.push((id, data_key, label, color.clone())));
    on_cleanup(move || {
        streams.keys.try_update(|all| all.retain(|key| key.0 != id));
    });
    view! {
        <g data-slot="stream" class="chart-reveal" opacity=move || if streams.hover.get().is_some_and(|hovered| hovered != index) { 0.3 } else { 1.0 }>
            {move || {
                let (width, height) = frame.size();
                if frame.loading() {
                    return if index == 0 { skeleton(Skeleton::Rows, width, height) } else { ().into_any() };
                }
                let rows = frame.rows();
                let Some((_, band)) = streams.stacked.with(|layers| layers.iter().find(|layer| layer.0 == index).cloned()) else { return ().into_any() };
                let xs: Vec<f64> = rows.iter().map(|row| plot.x_at(frame, row.x)).collect();
                let (top, bottom): (Vec<(f64, f64)>, Vec<(f64, f64)>) = band.iter().zip(&xs).map(|((low, high), x)| ((*x, plot.y_at(frame, *high)), (*x, plot.y_at(frame, *low)))).unzip();
                let (name, color, values) = (name.clone(), color.clone(), band.clone());
                view! {
                    <path
                        d=area_path(&top, &bottom, streams.curve)
                        fill=color.clone()
                        on:pointermove=move |ev| {
                            let (px, py) = frame.place(&ev);
                            // The row nearest the pointer.
                            let Some(row) = xs.iter().enumerate().min_by(|a, b| (a.1 - px).abs().total_cmp(&(b.1 - px).abs())).map(|(i, _)| i) else { return };
                            let amount = values[row].1 - values[row].0;
                            let value = if streams.expand { format!("{:.0}%", amount * 100.0) } else { streams.format_value.map_or_else(|| format_number(amount), |f| f(amount)) };
                            frame.tip.set(Some(Tip { x: px, y: py, title: rows[row].name(), rows: vec![TooltipRow { color: color.clone(), label: name.clone(), value }] }));
                            if streams.hover.get_untracked() != Some(index) {
                                streams.hover.set(Some(index));
                            }
                        }
                        on:pointerleave=move |_| streams.hover.set(None)
                    />
                }
                    .into_any()
            }}
        </g>
    }
}

/// Each layer's name at its thickest point, left out of a layer too thin
/// to hold it.
#[component]
pub fn StreamLabels(
    /// The thinnest a layer can be at its thickest point and still get its name, in pixels.
    #[prop(default = 16.0)]
    min_thickness: f64,
) -> impl IntoView {
    let (frame, plot, streams) = (use_frame(), use_plot(), expect_context::<Streams>());
    view! {
        <g data-slot="stream-labels" class="pointer-events-none chart-fade">
            {move || {
                if frame.loading() {
                    return ().into_any();
                }
                let (rows, keys) = (frame.rows(), streams.keys.get());
                streams
                    .stacked
                    .get()
                    .into_iter()
                    .filter_map(|(layer, band)| {
                        // Not in the first or last tenth, where a name would run off the plot.
                        let edge = band.len() / 10;
                        let (row, (low, high)) = band.iter().copied().enumerate().skip(edge).take(band.len().saturating_sub(edge * 2).max(1)).max_by(|a, b| (a.1 .1 - a.1 .0).total_cmp(&(b.1 .1 - b.1 .0)))?;
                        let thick = plot.y_at(frame, low) - plot.y_at(frame, high);
                        let (key, x) = (keys.get(layer)?, plot.x_at(frame, rows.get(row)?.x));
                        (thick >= min_thickness).then(|| view! { <text x=x y=plot.y_at(frame, (low + high) / 2.0) + 4.0 text-anchor="middle" fill="var(--background)" class="text-[11px] font-semibold">{if key.2.is_empty() { key.1.to_string() } else { key.2.clone() }}</text> })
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
    fn layers_sit_on_each_other_whatever_the_baseline() {
        let values = vec![vec![1.0, 2.0, 3.0], vec![4.0, 4.0, 4.0], vec![2.0, 1.0, 2.0]];
        for offset in [StreamOffset::None, StreamOffset::Silhouette, StreamOffset::Wiggle, StreamOffset::Expand] {
            let layers = stack(&values, offset, StreamOrder::None);
            for pair in layers.windows(2) {
                for row in 0..3 {
                    assert!((pair[0].1[row].1 - pair[1].1[row].0).abs() < 1e-9, "{offset:?}");
                }
            }
        }
        // A plain stack starts at zero; an expanded one always ends at 1.
        assert_eq!(stack(&values, StreamOffset::None, StreamOrder::None)[0].1[0].0, 0.0);
        let expanded = stack(&values, StreamOffset::Expand, StreamOrder::None);
        assert!(expanded[2].1.iter().all(|(_, top)| (top - 1.0).abs() < 1e-9));
        // Inside out puts the largest layer between the others.
        assert_eq!(stack(&values, StreamOffset::None, StreamOrder::InsideOut)[1].0, 1);
    }
}
