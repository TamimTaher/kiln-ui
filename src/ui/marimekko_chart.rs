//! A Marimekko chart: market size and mix in one chart, each column as
//! wide as its total and split into its parts. Hovering a segment lights
//! that series in every column.

// The docs site doesn't use every prop.
#![allow(dead_code)]

use super::chart_frame::{palette, skeleton, use_frame, ChartFrame, LegendHover, Skeleton};
use super::chart_plot::{use_plot, Plot, Scale};
use super::charts::{format_number, next_id, Row, Status, TooltipRow};
use leptos::prelude::*;

#[derive(Clone, Copy)]
struct Mekko {
    data: Signal<Vec<Row>>,
    keys: RwSignal<Vec<(usize, &'static str, String, String)>>,
    gap: f64,
    radius: f64,
    format_value: Option<fn(f64) -> String>,
    hover: RwSignal<Option<usize>>,
}

/// One segment as laid out: its column, its series, and its box in the
/// chart's units: x in the columns' running total, y in percent.
#[derive(Clone, PartialEq, Debug)]
struct Piece {
    column: usize,
    series: usize,
    x0: f64,
    x1: f64,
    y0: f64,
    y1: f64,
    value: f64,
}

impl Mekko {
    fn pieces(&self) -> Vec<Piece> {
        let keys = self.keys.get();
        let mut at = 0.0;
        self.data.with(|rows| {
            rows.iter()
                .enumerate()
                .flat_map(|(column, row)| {
                    let values: Vec<f64> = keys.iter().map(|key| row.get(key.1).unwrap_or(0.0).max(0.0)).collect();
                    let total: f64 = values.iter().sum();
                    let (x0, mut base) = (at, 0.0);
                    at += total;
                    values
                        .into_iter()
                        .enumerate()
                        .map(|(series, value)| {
                            let share = if total > 0.0 { value / total * 100.0 } else { 0.0 };
                            let piece = Piece { column, series, x0, x1: x0 + total, y0: base, y1: base + share, value };
                            base += share;
                            piece
                        })
                        .collect::<Vec<_>>()
                })
                .collect()
        })
    }
}

/// The root of a Marimekko chart: it sizes each column by its total and
/// stacks its segments to 100%.
#[component]
pub fn MarimekkoChart(
    /// One row per column: its name and a number per series.
    #[prop(into)]
    data: Signal<Vec<Row>>,
    /// Pixels between columns, and between a column's segments.
    #[prop(default = 3.0)]
    gap: f64,
    #[prop(default = 3.0)] radius: f64,
    #[prop(optional)] format_value: Option<fn(f64) -> String>,
    /// Runs with the hovered segment's series index, or `None`.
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
    let x = Signal::derive(move || {
        let series = keys.get();
        Scale::Weighted(data.with(|rows| rows.iter().map(|row| (row.label.clone(), series.iter().map(|key| row.get(key.1).unwrap_or(0.0).max(0.0)).sum())).collect()))
    });
    provide_context(Mekko { data, keys, gap, radius, format_value, hover });
    provide_context(Plot::new(x, Signal::stored(Scale::Linear(0.0, 100.0))));
    view! {
        <ChartFrame
            status=status
            loading_label=loading_label
            animation_duration=animation_duration
            aspect_ratio=aspect_ratio
            class=class
            style=style
            aria_label=if aria_label.is_empty() { "Marimekko chart".to_string() } else { aria_label }
            aria_description=aria_description
            hover_index=RwSignal::new(None::<usize>)
        >
            {children()}
        </ChartFrame>
    }
    })
}

/// One series, read from `data_key`. Segments stack in the order you write
/// them, the first at the bottom.
#[component]
pub fn MarimekkoSegment(
    data_key: &'static str,
    /// The series' name in the tooltip.
    #[prop(optional, into)]
    label: String,
    /// Left out, it takes the next theme color.
    #[prop(optional, into)]
    fill: Option<String>,
) -> impl IntoView {
    let (frame, plot, mekko) = (use_frame(), use_plot(), expect_context::<Mekko>());
    let id = next_id();
    let index = mekko.keys.with_untracked(Vec::len);
    let color = fill.unwrap_or_else(|| palette(index));
    let name = if label.is_empty() { data_key.to_string() } else { label.clone() };
    mekko.keys.update(|all| all.push((id, data_key, label, color.clone())));
    on_cleanup(move || {
        mekko.keys.try_update(|all| all.retain(|key| key.0 != id));
    });
    view! {
        <g data-slot="marimekko-segment" class="chart-fade" opacity=move || if mekko.hover.get().is_some_and(|hovered| hovered != index) { 0.3 } else { 1.0 }>
            {move || {
                let (width, height) = frame.size();
                if frame.loading() {
                    return if index == 0 { skeleton(Skeleton::Blocks, width, height) } else { ().into_any() };
                }
                let names: Vec<String> = mekko.data.with(|rows| rows.iter().map(|row| row.label.clone()).collect());
                mekko
                    .pieces()
                    .into_iter()
                    .filter(|piece| piece.series == index && piece.value > 0.0)
                    .map(|piece| {
                        let half = mekko.gap / 2.0;
                        let (x, y) = (plot.x_at(frame, piece.x0) + half, plot.y_at(frame, piece.y1) + half);
                        let (w, h) = ((plot.x_at(frame, piece.x1) - plot.x_at(frame, piece.x0) - mekko.gap).max(1.0), (plot.y_at(frame, piece.y0) - plot.y_at(frame, piece.y1) - mekko.gap).max(1.0));
                        let value = mekko.format_value.map_or_else(|| format_number(piece.value), |f| f(piece.value));
                        let rows = vec![TooltipRow { color: color.clone(), label: name.clone(), value }, TooltipRow { color: "transparent".to_string(), label: "Share of column".to_string(), value: format!("{:.0}%", piece.y1 - piece.y0) }];
                        let title = names.get(piece.column).cloned().unwrap_or_default();
                        view! {
                            <rect
                                x=x
                                y=y
                                width=w
                                height=h
                                rx=mekko.radius.min(w / 2.0).min(h / 2.0)
                                fill=color.clone()
                                on:pointermove=move |ev| {
                                    let (px, py) = frame.place(&ev);
                                    frame.tip.set(Some(super::chart_frame::Tip { x: px, y: py, title: title.clone(), rows: rows.clone() }));
                                    if mekko.hover.get_untracked() != Some(index) {
                                        mekko.hover.set(Some(index));
                                    }
                                }
                                on:pointerleave=move |_| mekko.hover.set(None)
                            />
                        }
                    })
                    .collect_view()
                    .into_any()
            }}
        </g>
    }
}

/// Each segment's share of its column, inside it where it fits.
#[component]
pub fn MarimekkoLabels(
    /// Adds the value under the share where there is room for a second line.
    #[prop(optional)]
    show_values: bool,
) -> impl IntoView {
    let (frame, plot, mekko) = (use_frame(), use_plot(), expect_context::<Mekko>());
    view! {
        <g data-slot="marimekko-labels" class="pointer-events-none chart-fade">
            {move || {
                if frame.loading() {
                    return ().into_any();
                }
                mekko
                    .pieces()
                    .into_iter()
                    .filter_map(|piece| {
                        let (w, h) = (plot.x_at(frame, piece.x1) - plot.x_at(frame, piece.x0), plot.y_at(frame, piece.y0) - plot.y_at(frame, piece.y1));
                        // A segment needs 34 by 22 pixels for its share, and more for a second line.
                        (w >= 34.0 && h >= 22.0).then(|| {
                            let (x, y) = ((plot.x_at(frame, piece.x0) + plot.x_at(frame, piece.x1)) / 2.0, (plot.y_at(frame, piece.y0) + plot.y_at(frame, piece.y1)) / 2.0);
                            let second = show_values && h >= 38.0 && w >= 44.0;
                            view! {
                                <text x=x y={y + if second { -2.0 } else { 4.0 }} text-anchor="middle" fill="var(--background)" class="text-[11px] font-semibold tabular-nums">{format!("{:.0}%", piece.y1 - piece.y0)}</text>
                                {second.then(|| view! { <text x=x y=y + 11.0 text-anchor="middle" fill="var(--background)" class="text-[10px] tabular-nums opacity-80">{mekko.format_value.map_or_else(|| format_number(piece.value), |f| f(piece.value))}</text> })}
                            }
                        })
                    })
                    .collect_view()
                    .into_any()
            }}
        </g>
    }
}
