//! A funnel chart: where a pipeline loses people, stage by stage, with
//! each stage's count and its share of the first. One component: the
//! stages come from the data and everything else is a prop.

// The docs site doesn't use every prop.
#![allow(dead_code)]

use super::chart_frame::{skeleton, use_frame, ChartFrame, Datum, Skeleton};
use super::charts::{format_number, next_id, Status, TooltipRow};
use leptos::prelude::*;

/// Which way the stages run.
#[derive(Clone, Copy, PartialEq, Default, Debug)]
pub enum FunnelOrientation {
    #[default]
    Horizontal,
    Vertical,
}

/// How one stage narrows into the next.
#[derive(Clone, Copy, PartialEq, Default, Debug)]
pub enum Edges {
    #[default]
    Curved,
    Straight,
}

/// Where a stage's value, share and name go.
#[derive(Clone, Copy, PartialEq, Default, Debug)]
pub enum LabelLayout {
    /// The value before the stage, the share inside it, the name after it.
    #[default]
    Spread,
    /// All three stacked inside the stage.
    Grouped,
}

/// Where a grouped label sits along its stage.
#[derive(Clone, Copy, PartialEq, Default, Debug)]
pub enum FunnelLabelAlign {
    Start,
    #[default]
    Center,
    End,
}

#[derive(Clone)]
struct Funnel {
    data: Signal<Vec<Datum>>,
    upright: bool,
    color: String,
    layers: usize,
    show_percentage: bool,
    show_values: bool,
    show_labels: bool,
    format_percentage: Option<fn(f64) -> String>,
    format_value: Option<fn(f64) -> String>,
    gap: f64,
    edges: Edges,
    label_layout: LabelLayout,
    label_align: FunnelLabelAlign,
    grid: bool,
    grid_bands: bool,
    grid_lines: bool,
    gradients: Vec<(usize, Vec<&'static str>)>,
}

/// The stages, the halo rings around each, their labels and an optional
/// grid behind them. Pass the stages in order, widest first: the first
/// counts as 100% and every other is sized against it.
#[component]
pub fn FunnelChart(
    #[prop(into)] data: Signal<Vec<Datum>>,
    #[prop(optional)] orientation: FunnelOrientation,
    /// Every stage's color, unless a stage has its own.
    #[prop(default = "var(--chart-1)".to_string(), into)]
    color: String,
    /// How many halo rings surround each stage.
    #[prop(default = 3)]
    layers: usize,
    #[prop(default = true)] show_percentage: bool,
    #[prop(default = true)] show_values: bool,
    #[prop(default = true)] show_labels: bool,
    /// Prints a stage's share of the first, from 0 to 100.
    #[prop(optional)]
    format_percentage: Option<fn(f64) -> String>,
    #[prop(optional)] format_value: Option<fn(f64) -> String>,
    /// Pixels between two stages.
    #[prop(default = 4.0)]
    gap: f64,
    #[prop(optional)] edges: Edges,
    #[prop(optional)] label_layout: LabelLayout,
    #[prop(optional)] label_align: FunnelLabelAlign,
    /// Alternating bands behind the stages and a line at each gap.
    #[prop(optional)]
    grid: bool,
    #[prop(default = true)] grid_bands: bool,
    #[prop(default = true)] grid_lines: bool,
    /// Color stops for a stage, by its index, in place of a flat color.
    #[prop(optional)]
    gradients: Vec<(usize, Vec<&'static str>)>,
    /// The hovered stage, to read, to set, or to share with a legend.
    #[prop(optional)]
    hovered_index: Option<RwSignal<Option<usize>>>,
    #[prop(optional)] on_hover_change: Option<Callback<Option<usize>>>,
    #[prop(default = Signal::stored(Status::Ready), into)] status: Signal<Status>,
    #[prop(optional, into)] loading_label: String,
    #[prop(default = 900.0)] animation_duration: f64,
    #[prop(default = "2 / 1")] aspect_ratio: &'static str,
    #[prop(optional, into)] class: String,
    #[prop(optional, into)] style: String,
    #[prop(optional, into)] aria_label: String,
    #[prop(optional, into)] aria_description: String,
    /// A `ChartTooltip`, or patterns for a stage's `color` to point at.
    #[prop(optional)]
    children: Option<Children>,
) -> impl IntoView {
    let funnel = Funnel {
        data,
        upright: orientation == FunnelOrientation::Vertical,
        color,
        layers,
        show_percentage,
        show_values,
        show_labels,
        format_percentage,
        format_value,
        gap,
        edges,
        label_layout,
        label_align,
        grid,
        grid_bands,
        grid_lines,
        gradients,
    };
    view! {
        <ChartFrame
            status=status
            loading_label=loading_label
            animation_duration=animation_duration
            aspect_ratio=aspect_ratio
            class=class
            style=style
            aria_label=if aria_label.is_empty() { "Funnel chart".to_string() } else { aria_label }
            aria_description=aria_description
            hover_index=hovered_index
            on_hover_change=on_hover_change
        >
            {children.map(|children| children())}
            <FunnelStages funnel=funnel />
        </ChartFrame>
    }
}

#[component]
fn FunnelStages(funnel: Funnel) -> impl IntoView {
    let frame = use_frame();
    let id = next_id();
    view! {
        <g data-slot="funnel-stages" class="chart-fade">
            {move || {
                let (width, height) = frame.size();
                if frame.loading() {
                    return skeleton(if funnel.upright { Skeleton::Rows } else { Skeleton::Bars }, width, height);
                }
                let items = funnel.data.get();
                let count = items.len().max(1);
                let first = items.first().map_or(1.0, |item| item.value).max(1e-9);
                let spread = funnel.label_layout == LabelLayout::Spread;
                // `along` runs the way the stages flow, `across` the other way.
                let (along, across) = if funnel.upright { (height, width) } else { (width, height) };
                let side = if spread && (funnel.show_values || funnel.show_labels) { if funnel.upright { 76.0 } else { 26.0 } } else { 8.0 };
                let reach = (across - side * 2.0) / (1.0 + funnel.layers as f64 * 0.2);
                let slot = (along - funnel.gap * (count as f64 - 1.0)) / count as f64;
                let mid = across / 2.0;
                let at = |a: f64, b: f64| if funnel.upright { (b, a) } else { (a, b) };
                let shape = |from: f64, to: f64, start: f64, end: f64, grow: f64| {
                    let (h1, h2) = (start * grow / 2.0, end * grow / 2.0);
                    let (bend, p) = ((from + to) / 2.0, |a: f64, b: f64| {
                        let (x, y) = at(a, b);
                        format!("{x:.1},{y:.1}")
                    });
                    match funnel.edges {
                        Edges::Straight => format!("M{}L{}L{}L{}Z", p(from, mid - h1), p(to, mid - h2), p(to, mid + h2), p(from, mid + h1)),
                        Edges::Curved => format!(
                            "M{}C{} {} {}L{}C{} {} {}Z",
                            p(from, mid - h1),
                            p(bend, mid - h1),
                            p(bend, mid - h2),
                            p(to, mid - h2),
                            p(to, mid + h2),
                            p(bend, mid + h2),
                            p(bend, mid + h1),
                            p(from, mid + h1)
                        ),
                    }
                };
                let grid = funnel.grid.then(|| {
                    (0..count)
                        .map(|i| {
                            let from = i as f64 * (slot + funnel.gap);
                            let ((x, y), (w, h)) = (at(from, 0.0), at(slot, across));
                            let ((lx1, ly1), (lx2, ly2)) = (at(from - funnel.gap / 2.0, 0.0), at(from - funnel.gap / 2.0, across));
                            view! {
                                {(funnel.grid_bands && i % 2 == 0).then(|| view! { <rect x=x y=y width=w height=h fill="var(--muted-foreground)" fill-opacity="0.06" /> })}
                                {(funnel.grid_lines && i > 0).then(|| view! { <line x1=lx1 y1=ly1 x2=lx2 y2=ly2 stroke="var(--border)" stroke-dasharray="3 3" /> })}
                            }
                        })
                        .collect_view()
                });
                let stages = items
                    .iter()
                    .enumerate()
                    .map(|(i, item)| {
                        let share = (item.value / first).clamp(0.0, 1.0);
                        let next = items.get(i + 1).map_or(share, |after| (after.value / first).clamp(0.0, 1.0));
                        let (from, to) = (i as f64 * (slot + funnel.gap), i as f64 * (slot + funnel.gap) + slot);
                        let stops = funnel.gradients.iter().find(|(index, _)| *index == i).map(|(_, stops)| stops.clone());
                        let ramp = format!("funnel-{id}-{i}");
                        let own = if item.color.is_empty() { funnel.color.clone() } else { item.color.clone() };
                        let fill = if stops.is_some() { format!("url(#{ramp})") } else { own.clone() };
                        let value = if !item.display.is_empty() { item.display.clone() } else { funnel.format_value.map_or_else(|| format_number(item.value), |f| f(item.value)) };
                        let percent = funnel.format_percentage.map_or_else(|| format!("{:.0}%", share * 100.0), |f| f(share * 100.0));
                        let center = match funnel.label_align {
                            FunnelLabelAlign::Start => from + slot * 0.24,
                            FunnelLabelAlign::Center => (from + to) / 2.0,
                            FunnelLabelAlign::End => to - slot * 0.24,
                        };
                        let words = |a: f64, b: f64, text: String, class: &'static str, anchor: &'static str| {
                            let (x, y) = at(a, b);
                            view! { <text x=x y=y + 4.0 text-anchor=anchor class=class>{text}</text> }
                        };
                        let (strong, soft, inside) = ("fill-foreground text-xs font-semibold tabular-nums", "fill-muted-foreground text-[11px]", "fill-background text-xs font-semibold tabular-nums");
                        let labels = if spread {
                            let (before, after) = if funnel.upright { ((mid - reach / 2.0 - 12.0, "end"), (mid + reach / 2.0 + 12.0, "start")) } else { ((12.0, "middle"), (across - 12.0, "middle")) };
                            view! {
                                {funnel.show_values.then(|| words((from + to) / 2.0, before.0, value.clone(), strong, before.1))}
                                {funnel.show_percentage.then(|| words((from + to) / 2.0, mid, percent.clone(), inside, "middle"))}
                                {funnel.show_labels.then(|| words((from + to) / 2.0, after.0, item.label.clone(), soft, after.1))}
                            }
                                .into_any()
                        } else {
                            let lines: Vec<(String, &'static str)> = [(funnel.show_values, value.clone(), inside), (funnel.show_percentage, percent.clone(), "fill-background text-[11px] tabular-nums opacity-80"), (funnel.show_labels, item.label.clone(), "fill-background text-[11px] opacity-80")].into_iter().filter(|line| line.0).map(|line| (line.1, line.2)).collect();
                            let top = mid - (lines.len() as f64 - 1.0) * 7.5;
                            lines.into_iter().enumerate().map(|(n, (text, class))| words(center, top + n as f64 * 15.0, text, class, "middle")).collect_view().into_any()
                        };
                        let rows = vec![TooltipRow { color: own.clone(), label: "Count".to_string(), value: value.clone() }, TooltipRow { color: "transparent".to_string(), label: "Of the first stage".to_string(), value: percent.clone() }];
                        let title = item.label.clone();
                        let (x1, y1, x2, y2) = if funnel.upright { ("0", "0", "0", "1") } else { ("0", "0", "1", "0") };
                        view! {
                            <g opacity=move || frame.dim(i, 0.4) on:pointermove=move |ev| frame.show(&ev, i, title.clone(), rows.clone())>
                                {stops
                                    .map(|stops| {
                                        let last = (stops.len().max(2) - 1) as f64;
                                        view! {
                                            <defs>
                                                <linearGradient id=ramp x1=x1 y1=y1 x2=x2 y2=y2>
                                                    {stops.into_iter().enumerate().map(|(n, color)| view! { <stop offset=n as f64 / last stop-color=color /> }).collect_view()}
                                                </linearGradient>
                                            </defs>
                                        }
                                    })}
                                // The halo rings: the same shape, larger and fainter, and larger still on hover.
                                {(1..=funnel.layers)
                                    .rev()
                                    .map(|layer| {
                                        let (rest, out) = (shape(from, to, share * reach, next * reach, 1.0 + layer as f64 * 0.12), shape(from, to, share * reach, next * reach, 1.0 + layer as f64 * 0.2));
                                        view! { <path d=move || if frame.hover.get() == Some(i) { out.clone() } else { rest.clone() } fill=fill.clone() fill-opacity=0.2 / layer as f64 class="transition-[d] duration-300" /> }
                                    })
                                    .collect_view()}
                                <path d=shape(from, to, share * reach, next * reach, 1.0) fill=fill.clone() />
                                {labels}
                            </g>
                        }
                    })
                    .collect_view();
                view! { {grid} {stages} }.into_any()
            }}
        </g>
    }
}
