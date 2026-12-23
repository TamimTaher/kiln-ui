//! A ring chart: progress toward several goals in one figure, each ring
//! filling against its own target. The rings come from the data, the first
//! item innermost; a grid, the rings' names and a number in the middle are
//! children you add.

// The docs site doesn't use every prop.
#![allow(dead_code)]

use super::chart_frame::{arc_line, fit_arc, polar, skeleton, use_frame, ChartFrame, Datum, Frame, Skeleton};
use super::charts::{format_number, Status, TooltipRow};
use leptos::prelude::*;
use std::f64::consts::{FRAC_PI_2, PI};

/// How a ring's fill ends.
#[derive(Clone, Copy, PartialEq, Default, Debug)]
pub enum LineCap {
    #[default]
    Round,
    Butt,
}

#[derive(Clone, PartialEq, Debug)]
struct RingStyle {
    index: usize,
    color: Option<String>,
    cap: LineCap,
}

#[derive(Clone, Copy)]
struct Rings {
    data: Signal<Vec<Datum>>,
    styles: RwSignal<Vec<RingStyle>>,
    stroke_width: f64,
    ring_gap: f64,
    padding: f64,
    start_angle: f64,
    end_angle: f64,
}

impl Rings {
    /// The center, and the radius of each ring's middle line, innermost first.
    fn layout(&self, frame: Frame) -> (f64, f64, Vec<f64>) {
        let (width, height) = frame.size();
        let (cx, cy, outer) = fit_arc(self.start_angle, self.end_angle, width, height, self.padding);
        let count = self.data.with(Vec::len);
        let radii = (0..count).map(|i| (outer - self.stroke_width / 2.0 - (count - 1 - i) as f64 * (self.stroke_width + self.ring_gap)).max(2.0)).collect();
        (cx, cy, radii)
    }
}

/// The root of a ring chart: one ring per item, each filled to
/// `value / max` of its track.
#[component]
pub fn RingChart(
    /// Each item's label, value and the `max` that fills its ring.
    #[prop(into)]
    data: Signal<Vec<Datum>>,
    /// The rings' thickness, in pixels.
    #[prop(default = 14.0)]
    stroke_width: f64,
    /// Pixels between two rings.
    #[prop(default = 6.0)]
    ring_gap: f64,
    /// Room around the rings, for a grid's labels.
    #[prop(default = 8.0)]
    padding: f64,
    /// Where the rings start, in radians clockwise from 12 o'clock.
    #[prop(default = -FRAC_PI_2)]
    start_angle: f64,
    #[prop(default = 3.0 * FRAC_PI_2)] end_angle: f64,
    /// The hovered ring, to read, to set, or to share with a legend.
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
    provide_context(Rings { data, styles: RwSignal::new(Vec::new()), stroke_width, ring_gap, padding, start_angle, end_angle });
    view! {
        <ChartFrame
            status=status
            loading_label=loading_label
            animation_duration=animation_duration
            aspect_ratio=aspect_ratio
            class=class
            style=style
            aria_label=if aria_label.is_empty() { "Ring chart".to_string() } else { aria_label }
            aria_description=aria_description
            hover_index=hovered_index
            on_hover_change=on_hover_change
        >
            {children.map(|children| children())}
            <RingArcs />
        </ChartFrame>
    }
    })
}

#[component]
fn RingArcs() -> impl IntoView {
    let frame = use_frame();
    let rings = expect_context::<Rings>();
    view! {
        <g data-slot="ring-arcs" fill="none" class="chart-fade">
            {move || {
                let (width, height) = frame.size();
                if frame.loading() {
                    return skeleton(Skeleton::Ring, width, height);
                }
                let (cx, cy, radii) = rings.layout(frame);
                let (items, styles) = (rings.data.get(), rings.styles.get());
                let sweep = rings.end_angle - rings.start_angle;
                items
                    .into_iter()
                    .enumerate()
                    .map(|(i, item)| {
                        let style = styles.iter().find(|style| style.index == i);
                        let color = style.and_then(|style| style.color.clone()).unwrap_or_else(|| item.paint(i));
                        let cap = if style.is_some_and(|style| style.cap == LineCap::Butt) { "butt" } else { "round" };
                        let share = if item.max > 0.0 { (item.value / item.max).clamp(0.0, 1.0) } else { 0.0 };
                        let radius = radii[i];
                        let rows = vec![TooltipRow { color: color.clone(), label: "Progress".to_string(), value: format!("{} of {}", format_number(item.value), format_number(item.max)) }, TooltipRow { color: "transparent".to_string(), label: "Share".to_string(), value: format!("{:.0}%", share * 100.0) }];
                        let label = item.label.clone();
                        view! {
                            <g
                                opacity=move || frame.dim(i, 0.35)
                                style=move || format!("transform-origin:{cx}px {cy}px;transition:transform 200ms ease-out;transform:scale({})", if frame.hover.get() == Some(i) { 1.03 } else { 1.0 })
                                on:pointermove=move |ev| frame.show(&ev, i, label.clone(), rows.clone())
                            >
                                <path d=arc_line(cx, cy, radius, rings.start_angle, rings.end_angle) stroke=color.clone() stroke-opacity="0.16" stroke-width=rings.stroke_width stroke-linecap=cap style="pointer-events:stroke" />
                                {(share > 0.0).then(|| view! { <path d=arc_line(cx, cy, radius, rings.start_angle, rings.start_angle + sweep * share) stroke=color.clone() stroke-width=rings.stroke_width stroke-linecap=cap /> })}
                            </g>
                        }
                    })
                    .collect_view()
                    .into_any()
            }}
        </g>
    }
}

/// Changes one ring, by its index: its color, or square ends.
#[component]
pub fn Ring(index: usize, #[prop(optional, into)] color: Option<String>, #[prop(optional)] line_cap: LineCap) -> impl IntoView {
    let rings = expect_context::<Rings>();
    rings.styles.update(|all| all.push(RingStyle { index, color, cap: line_cap }));
}

/// Spokes across the rings at progress ticks, labeled past the outer ring.
/// Write it before the rings' other parts, and give the chart `padding`
/// for its labels.
#[component]
pub fn RingGrid(
    /// The fractions of the way to `max` to mark.
    #[prop(default = vec![0.0, 0.25, 0.5, 0.75, 1.0])]
    ticks: Vec<f64>,
    /// Prints a tick's fraction.
    #[prop(optional)]
    tick_format: Option<fn(f64) -> String>,
    #[prop(default = true)] show_spokes: bool,
    #[prop(default = true)] show_labels: bool,
    #[prop(default = "var(--muted-foreground)")] stroke: &'static str,
    #[prop(default = 0.5)] stroke_opacity: f64,
) -> impl IntoView {
    let frame = use_frame();
    let rings = expect_context::<Rings>();
    view! {
        <g data-slot="ring-grid" class="pointer-events-none">
            {move || {
                let (cx, cy, radii) = rings.layout(frame);
                let (Some(inner), Some(outer)) = (radii.first(), radii.last()) else { return ().into_any() };
                let (from, to) = (inner - rings.stroke_width / 2.0 - 2.0, outer + rings.stroke_width / 2.0 + 4.0);
                let sweep = rings.end_angle - rings.start_angle;
                // On a closed circle the last tick would land on the first.
                let closed = (sweep - 2.0 * PI).abs() < 1e-6;
                ticks
                    .iter()
                    .filter(|tick| !(closed && **tick >= 1.0))
                    .map(|tick| {
                        let angle = rings.start_angle + sweep * tick;
                        let ((x1, y1), (x2, y2), (lx, ly)) = (polar(cx, cy, from, angle), polar(cx, cy, to, angle), polar(cx, cy, to + 12.0, angle));
                        view! {
                            {show_spokes.then(|| view! { <line x1=x1 y1=y1 x2=x2 y2=y2 stroke=stroke stroke-opacity=stroke_opacity stroke-dasharray="2 3" /> })}
                            {show_labels.then(|| view! { <text x=lx y=ly + 3.5 text-anchor="middle" class="fill-muted-foreground text-[10px] tabular-nums">{tick_format.map_or_else(|| format!("{:.0}%", tick * 100.0), |f| f(*tick))}</text> })}
                        }
                    })
                    .collect_view()
                    .into_any()
            }}
        </g>
    }
}

/// Each ring's name just before its start. It needs a gap in the circle:
/// a three-quarter arc or a half ring.
#[component]
pub fn RingLabels(
    /// Writes each name in its ring's color.
    #[prop(optional)]
    color_by_ring: bool,
    /// Pixels between a name and its ring's start.
    #[prop(default = 10.0)]
    offset: f64,
) -> impl IntoView {
    let frame = use_frame();
    let rings = expect_context::<Rings>();
    view! {
        <g data-slot="ring-labels" class="pointer-events-none">
            {move || {
                let (cx, cy, radii) = rings.layout(frame);
                let styles = rings.styles.get();
                rings
                    .data
                    .get()
                    .into_iter()
                    .enumerate()
                    .map(|(i, item)| {
                        let (x, y) = polar(cx, cy, radii[i], rings.start_angle);
                        // The name sits back along the tangent, before the ring begins.
                        let (tx, ty) = (-rings.start_angle.cos(), -rings.start_angle.sin());
                        let color = if color_by_ring { styles.iter().find(|style| style.index == i).and_then(|style| style.color.clone()).unwrap_or_else(|| item.paint(i)) } else { "var(--muted-foreground)".to_string() };
                        view! { <text x=x + tx * offset y=y + ty * offset + 3.5 text-anchor={if tx < -0.3 { "end" } else if tx > 0.3 { "start" } else { "middle" }} fill=color class="text-[10px] font-medium">{item.label}</text> }
                    })
                    .collect_view()
            }}
        </g>
    }
}

/// The total in the middle, or the hovered ring's value and name.
#[component]
pub fn RingCenter(
    /// What the middle says under the total.
    #[prop(default = "Total".to_string(), into)]
    default_label: String,
    #[prop(optional, into)] prefix: String,
    #[prop(optional, into)] suffix: String,
    #[prop(optional)] format_value: Option<fn(f64) -> String>,
) -> impl IntoView {
    let frame = use_frame();
    let rings = expect_context::<Rings>();
    let (prefix, suffix, default_label) = (StoredValue::new(prefix), StoredValue::new(suffix), StoredValue::new(default_label));
    frame.overlay(move || {
        view! {
            <Show when=move || !frame.loading()>
                <div
                    data-slot="ring-center"
                    class="absolute flex -translate-x-1/2 -translate-y-1/2 flex-col items-center text-center"
                    style=move || {
                        let (cx, cy, _) = rings.layout(frame);
                        format!("left:{cx:.1}px;top:{cy:.1}px")
                    }
                >
                    <span class="text-2xl font-semibold tabular-nums text-foreground">
                        {move || {
                            let items = rings.data.get();
                            let value = frame.hover.get().and_then(|i| items.get(i)).map_or_else(|| items.iter().map(|item| item.value).sum(), |item| item.value);
                            format!("{}{}{}", prefix.get_value(), format_value.map_or_else(|| format_number(value), |f| f(value)), suffix.get_value())
                        }}
                    </span>
                    <span class="text-xs text-muted-foreground">
                        {move || frame.hover.get().and_then(|i| rings.data.with(|items| items.get(i).map(|item| item.label.clone()))).unwrap_or_else(|| default_label.get_value())}
                    </span>
                </div>
            </Show>
        }
        .into_any()
    });
}
