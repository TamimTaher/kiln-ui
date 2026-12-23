//! A pie chart: parts of a whole, as a pie or a donut. The slices come
//! from the data; `PieSlice` changes one of them and `PieCenter` fills a
//! donut's hole with the total, or the hovered slice's value.

// The docs site doesn't use every prop.
#![allow(dead_code)]

use super::chart_frame::{arc_slice, fit_arc, polar, skeleton, use_frame, ChartFrame, Datum, Skeleton};
use super::charts::{format_number, Status, TooltipRow};
use leptos::prelude::*;
use std::f64::consts::TAU;

/// What a hovered slice does.
#[derive(Clone, Copy, PartialEq, Default, Debug)]
pub enum HoverEffect {
    /// Moves out from the center.
    #[default]
    Offset,
    /// Reaches further out, staying in place.
    Grow,
    None,
}

#[derive(Clone, Copy, PartialEq, Default, Debug)]
pub enum PieLabelPosition {
    #[default]
    None,
    Inside,
    Outside,
}

/// What a `PieSlice` changes about one slice.
#[derive(Clone, PartialEq, Debug, Default)]
struct SliceStyle {
    index: usize,
    fill: Option<String>,
    glow: bool,
    effect: Option<HoverEffect>,
    offset: Option<f64>,
}

#[derive(Clone, Copy)]
struct Pie {
    data: Signal<Vec<Datum>>,
    styles: RwSignal<Vec<SliceStyle>>,
    inner_radius: f64,
    inner_ratio: Option<f64>,
    outer_ratio: f64,
    pad_angle: f64,
    corner_radius: f64,
    start_angle: f64,
    end_angle: f64,
    layout_padding: f64,
    hover_offset: f64,
    separator_width: f64,
    label_position: PieLabelPosition,
    label_text: Option<Callback<Datum, String>>,
    show_leader_lines: bool,
    selected_index: Signal<Option<usize>>,
    selection_ring: bool,
}

impl Pie {
    fn layout(self, width: f64, height: f64) -> (f64, f64, f64) {
        fit_arc(self.start_angle, self.end_angle, width, height, self.layout_padding)
    }
}

/// The root of a pie chart: one slice per item, in order, clockwise from
/// 12 o'clock.
#[component]
pub fn PieChart(
    #[prop(into)] data: Signal<Vec<Datum>>,
    /// The hole's radius, in pixels. Above 0 the pie is a donut.
    #[prop(optional)]
    inner_radius: f64,
    /// The outer radius as a fraction of the available radius.
    #[prop(default = 1.0)] outer_ratio: f64,
    /// A background-colored separator between adjacent slices.
    #[prop(optional)] separator_width: f64,
    #[prop(optional)] label_position: PieLabelPosition,
    /// Formats a slice's label. The default is its numeric value.
    #[prop(optional)] label_text: Option<Callback<Datum, String>>,
    #[prop(default = true)] show_leader_lines: bool,
    /// A slice to emphasize independently of hover.
    #[prop(default = Signal::stored(None), into)]
    selected_index: Signal<Option<usize>>,
    /// Draws a second arc outside the selected slice.
    #[prop(optional)] selection_ring: bool,
    /// The gap between slices, in radians.
    #[prop(optional)]
    pad_angle: f64,
    /// Rounds the slices' corners.
    #[prop(optional)]
    corner_radius: f64,
    /// Where the first slice starts, in radians clockwise from 12 o'clock.
    #[prop(optional)]
    start_angle: f64,
    #[prop(default = TAU)] end_angle: f64,
    /// How far a hovered slice moves out, in pixels.
    #[prop(default = 10.0)]
    hover_offset: f64,
    /// The hovered slice, to read, to set, or to share with a legend.
    #[prop(optional)]
    hovered_index: Option<RwSignal<Option<usize>>>,
    #[prop(optional)] on_hover_change: Option<Callback<Option<usize>>>,
    #[prop(default = Signal::stored(Status::Ready), into)] status: Signal<Status>,
    #[prop(optional, into)] loading_label: String,
    #[prop(default = 900.0)] animation_duration: f64,
    #[prop(default = "1 / 1")] aspect_ratio: &'static str,
    #[prop(optional, into)] class: String,
    #[prop(optional, into)] style: String,
    #[prop(optional, into)] aria_label: String,
    #[prop(optional, into)] aria_description: String,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    super::charts::isolated(move || {
    let label_space = if label_position == PieLabelPosition::Outside { 34.0 } else { 0.0 };
    let selection_space = if selection_ring { 11.0 } else { 0.0 };
    let layout_padding = hover_offset + 6.0 + label_space + selection_space;
    provide_context(Pie { data, styles: RwSignal::new(Vec::new()), inner_radius, inner_ratio: None, outer_ratio, pad_angle, corner_radius, start_angle, end_angle, layout_padding, hover_offset, separator_width, label_position, label_text, show_leader_lines, selected_index, selection_ring });
    view! {
        <ChartFrame
            status=status
            loading_label=loading_label
            animation_duration=animation_duration
            aspect_ratio=aspect_ratio
            class=class
            style=style
            aria_label=if aria_label.is_empty() { "Pie chart".to_string() } else { aria_label }
            aria_description=aria_description
            hover_index=hovered_index
            on_hover_change=on_hover_change
        >
            {children.map(|children| children())}
            <PieSlices />
        </ChartFrame>
    }
    })
}

/// Adds a concentric series inside the same pie chart and tooltip frame.
#[component]
pub fn PieRing(
    #[prop(into)] data: Signal<Vec<Datum>>,
    inner_ratio: f64,
    #[prop(default = 1.0)] outer_ratio: f64,
    #[prop(optional)] pad_angle: f64,
) -> impl IntoView {
    let parent = expect_context::<Pie>();
    let ring = Pie { data, styles: RwSignal::new(Vec::new()), inner_ratio: Some(inner_ratio), outer_ratio, pad_angle, label_position: PieLabelPosition::None, selected_index: Signal::stored(None), selection_ring: false, ..parent };
    view! { <PieSlices pie=ring /> }
}

#[component]
fn PieSlices(#[prop(optional)] pie: Option<Pie>) -> impl IntoView {
    let frame = use_frame();
    let additional_ring = pie.is_some();
    let pie = pie.unwrap_or_else(expect_context::<Pie>);
    view! {
        <g data-slot="pie-slices" class="chart-fade">
            {move || {
                let (width, height) = frame.size();
                let (cx, cy, available_radius) = pie.layout(width, height);
                let radius = (available_radius * pie.outer_ratio.clamp(0.0, 1.0)).max(1.0);
                if frame.loading() {
                    if additional_ring {
                        return ().into_any();
                    }
                    return skeleton(if pie.inner_radius > 0.0 { Skeleton::Ring } else { Skeleton::Circle }, width, height);
                }
                let (items, styles) = (pie.data.get(), pie.styles.get());
                let total: f64 = items.iter().map(|item| item.value.max(0.0)).sum();
                let sweep = pie.end_angle - pie.start_angle;
                let inner = pie.inner_ratio.map_or(pie.inner_radius, |ratio| available_radius * ratio).min(radius - 1.0).max(0.0);
                let round = pie.corner_radius.clamp(0.0, (radius - inner) / 2.0);
                let mut at = pie.start_angle;
                items
                    .into_iter()
                    .enumerate()
                    .filter_map(|(i, item)| {
                        let share = if total > 0.0 { item.value.max(0.0) / total } else { 0.0 };
                        let (from, to) = (at + pie.pad_angle / 2.0, at + share * sweep - pie.pad_angle / 2.0);
                        at += share * sweep;
                        if share == 0.0 || to <= from {
                            return None;
                        }
                        let style = styles.iter().find(|style| style.index == i).cloned().unwrap_or_default();
                        let fill = style.fill.clone().unwrap_or_else(|| item.paint(i));
                        let (effect, offset) = (style.effect.unwrap_or_default(), style.offset.unwrap_or(pie.hover_offset));
                        // A rounded slice is a smaller slice with a thick, round-joined edge.
                        let path = arc_slice(cx, cy, (inner + round).min(radius - round), radius - round, from + round / radius, (to - round / radius).max(from + round / radius));
                        let grown = arc_slice(cx, cy, (inner + round).min(radius - round), radius - round + offset, from + round / radius, (to - round / radius).max(from + round / radius));
                        let angle = (from + to) / 2.0;
                        let (dx, dy) = polar(0.0, 0.0, offset, angle);
                        let rows = vec![TooltipRow { color: fill.clone(), label: "Value".to_string(), value: if item.display.is_empty() { format_number(item.value) } else { item.display.clone() } }, TooltipRow { color: "transparent".to_string(), label: "Share".to_string(), value: format!("{:.1}%", share * 100.0) }];
                        let label = item.label.clone();
                        let glow = style.glow.then(|| format!("filter:drop-shadow(0 0 10px {fill});"));
                        let label_position = pie.label_position;
                        let label_view = (label_position != PieLabelPosition::None).then(|| {
                            let outside = label_position == PieLabelPosition::Outside;
                            let text = match pie.label_text {
                                Some(format) => format.run(item),
                                None => format_number(item.value),
                            };
                            let (x, y) = polar(cx, cy, if outside { radius + 15.0 } else { (inner + radius) / 2.0 }, angle);
                            let anchor = if !outside || angle.sin().abs() < 0.14 { "middle" } else if angle.sin() > 0.0 { "start" } else { "end" };
                            let (start_x, start_y) = polar(cx, cy, radius + 2.0, angle);
                            let dy = if outside && angle.cos() > 0.0 { "-3" } else if outside { "8" } else { "3" };
                            view! {
                                <g data-slot="pie-label" class="pointer-events-none">
                                    {(outside && pie.show_leader_lines).then(|| view! { <line x1=start_x y1=start_y x2=x y2=y stroke="var(--muted-foreground)" /> })}
                                    <text x=x y=y dy=dy text-anchor=anchor class=if outside { "fill-foreground text-[11px]" } else { "fill-background text-[10px] font-semibold" }>{text}</text>
                                </g>
                            }
                        });
                        let selected = move || pie.selected_index.get() == Some(i);
                        let (stroke, stroke_width) = if pie.separator_width > 0.0 {
                            ("var(--background)".to_string(), pie.separator_width)
                        } else {
                            (fill.clone(), round * 2.0)
                        };
                        let ring_fill = fill.clone();
                        let ring = pie.selection_ring.then(|| {
                            let accent = arc_slice(cx, cy, radius + offset + 3.0, radius + offset + 9.0, from, to);
                            view! { <Show when=selected><path data-slot="pie-selection-ring" d=accent.clone() fill=ring_fill.clone() class="pointer-events-none" /></Show> }
                        });
                        Some(view! {
                            <path
                                d=move || if selected() || effect == HoverEffect::Grow && frame.hover.get() == Some(i) { grown.clone() } else { path.clone() }
                                fill=fill.clone()
                                stroke=stroke
                                stroke-width=stroke_width
                                stroke-linejoin="round"
                                opacity=move || frame.dim(i, 0.45)
                                style=move || {
                                    let moved = !selected() && effect == HoverEffect::Offset && frame.hover.get() == Some(i);
                                    format!("transition:transform 200ms cubic-bezier(.2,.8,.2,1);transform:translate({:.1}px,{:.1}px);{}", if moved { dx } else { 0.0 }, if moved { dy } else { 0.0 }, glow.clone().unwrap_or_default())
                                }
                                on:pointermove=move |ev| frame.show(&ev, i, label.clone(), rows.clone())
                            />
                            {ring}
                            {label_view}
                        })
                    })
                    .collect_view()
                    .into_any()
            }}
        </g>
    }
}

/// Changes one slice, by its index: its fill, its hover effect, a glow.
#[component]
pub fn PieSlice(
    index: usize,
    /// A color, or `url(#id)` for a pattern or gradient defined in the chart.
    #[prop(optional, into)]
    fill: Option<String>,
    /// A glow in the slice's color.
    #[prop(optional)]
    show_glow: bool,
    #[prop(optional)] hover_effect: Option<HoverEffect>,
    #[prop(optional)] hover_offset: Option<f64>,
) -> impl IntoView {
    let pie = expect_context::<Pie>();
    pie.styles.update(|all| all.push(SliceStyle { index, fill, glow: show_glow, effect: hover_effect, offset: hover_offset }));
}

/// The total in a donut's hole, or the hovered slice's value and name.
#[component]
pub fn PieCenter(
    /// What the hole says under the total.
    #[prop(default = "Total".to_string(), into)]
    default_label: String,
    #[prop(optional, into)] prefix: String,
    #[prop(optional, into)] suffix: String,
    #[prop(optional)] format_value: Option<fn(f64) -> String>,
) -> impl IntoView {
    let frame = use_frame();
    let pie = expect_context::<Pie>();
    let (prefix, suffix, default_label) = (StoredValue::new(prefix), StoredValue::new(suffix), StoredValue::new(default_label));
    frame.overlay(move || {
        view! {
            <Show when=move || !frame.loading()>
                <div
                    data-slot="pie-center"
                    class="absolute flex -translate-x-1/2 -translate-y-1/2 flex-col items-center text-center"
                    style=move || {
                        let (width, height) = frame.size();
                        let (cx, cy, _) = pie.layout(width, height);
                        format!("left:{cx:.1}px;top:{cy:.1}px")
                    }
                >
                    <span class="text-2xl font-semibold tabular-nums text-foreground">
                        {move || {
                            let items = pie.data.get();
                            let value = pie.selected_index.get().or_else(|| frame.hover.get()).and_then(|i| items.get(i)).map_or_else(|| items.iter().map(|item| item.value).sum(), |item| item.value);
                            format!("{}{}{}", prefix.get_value(), format_value.map_or_else(|| format_number(value), |f| f(value)), suffix.get_value())
                        }}
                    </span>
                    <span class="text-xs text-muted-foreground">
                        {move || pie.selected_index.get().or_else(|| frame.hover.get()).and_then(|i| pie.data.with(|items| items.get(i).map(|item| item.label.clone()))).unwrap_or_else(|| default_label.get_value())}
                    </span>
                </div>
            </Show>
        }
        .into_any()
    });
}
