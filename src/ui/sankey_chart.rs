//! A Sankey diagram: where traffic, budget or users go from one stage to
//! the next, each link as wide as its value. Hover a node or a link to
//! keep only its paths lit.

// The docs site doesn't use every prop.
#![allow(dead_code)]

use super::chart_frame::{palette, skeleton, use_frame, ChartFrame, Skeleton};
use super::charts::{format_number, Margin, Status, TooltipRow};
use leptos::prelude::*;

/// The nodes, by name, and the links between them: each a source and a
/// target, as indices into the nodes, and a value.
#[derive(Clone, PartialEq, Debug, Default)]
pub struct SankeyData {
    pub nodes: Vec<&'static str>,
    pub links: Vec<(usize, usize, f64)>,
}

/// A node as laid out: its column and its box.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct SankeyBox {
    pub column: usize,
    pub x: f64,
    pub y: f64,
    pub height: f64,
    pub value: f64,
}

/// A link as laid out: where its middle line leaves the source and
/// reaches the target, and how thick it is.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct SankeyRibbon {
    pub source: usize,
    pub target: usize,
    pub value: f64,
    pub y0: f64,
    pub y1: f64,
    pub width: f64,
}

/// Lays the diagram out in a box. Nodes go in columns by how far they are
/// from a source, sinks in the last one; each column is then nudged toward
/// the nodes it is linked to, without overlapping.
pub fn sankey_layout(data: &SankeyData, width: f64, height: f64, node_width: f64, padding: f64) -> (Vec<SankeyBox>, Vec<SankeyRibbon>) {
    let count = data.nodes.len();
    let links: Vec<(usize, usize, f64)> = data.links.iter().copied().filter(|(source, target, value)| *value > 0.0 && *source < count && *target < count && source != target).collect();
    let mut column = vec![0usize; count];
    for _ in 0..count {
        for (source, target, _) in &links {
            column[*target] = column[*target].max(column[*source] + 1);
        }
    }
    let last = column.iter().copied().max().unwrap_or(0).min(count);
    let (mut flow_in, mut flow_out) = (vec![0.0; count], vec![0.0; count]);
    for (source, target, value) in &links {
        flow_out[*source] += value;
        flow_in[*target] += value;
    }
    for node in 0..count {
        column[node] = column[node].min(last);
        if flow_out[node] == 0.0 && flow_in[node] > 0.0 {
            column[node] = last;
        }
    }
    let value: Vec<f64> = (0..count).map(|node| flow_in[node].max(flow_out[node])).collect();
    let columns: Vec<Vec<usize>> = (0..=last).map(|c| (0..count).filter(|node| column[*node] == c).collect()).collect();
    let scale = columns.iter().filter(|nodes| !nodes.is_empty()).map(|nodes| (height - padding * (nodes.len() as f64 - 1.0)) / nodes.iter().map(|node| value[*node]).sum::<f64>().max(1e-9)).fold(f64::INFINITY, f64::min);
    let scale = if scale.is_finite() { scale.max(0.0) } else { 0.0 };
    let step = if last > 0 { (width - node_width) / last as f64 } else { 0.0 };
    let mut boxes: Vec<SankeyBox> = (0..count).map(|node| SankeyBox { column: column[node], x: column[node] as f64 * step, y: 0.0, height: (value[node] * scale).max(1.0), value: value[node] }).collect();
    // Start with each column stacked and centered.
    let settle = |boxes: &mut Vec<SankeyBox>, nodes: &Vec<usize>| {
        let mut order = nodes.clone();
        order.sort_by(|a, b| boxes[*a].y.total_cmp(&boxes[*b].y));
        let mut floor = 0.0;
        for node in &order {
            boxes[*node].y = boxes[*node].y.max(floor);
            floor = boxes[*node].y + boxes[*node].height + padding;
        }
        let mut ceiling = height;
        for node in order.iter().rev() {
            boxes[*node].y = boxes[*node].y.min(ceiling - boxes[*node].height);
            ceiling = boxes[*node].y - padding;
        }
    };
    for nodes in &columns {
        let total: f64 = nodes.iter().map(|node| boxes[*node].height).sum::<f64>() + padding * (nodes.len() as f64 - 1.0).max(0.0);
        let mut at = (height - total) / 2.0;
        for node in nodes {
            boxes[*node].y = at;
            at += boxes[*node].height + padding;
        }
    }
    for round in 0..16 {
        let pull = 0.9 * 0.92f64.powi(round);
        let order: Vec<usize> = if round % 2 == 0 { (0..=last).rev().collect() } else { (0..=last).collect() };
        for c in order {
            for node in &columns[c] {
                // Toward the value-weighted middle of the nodes on the far side.
                let (mut sum, mut weight) = (0.0, 0.0);
                for (source, target, flow) in &links {
                    let other = if round % 2 == 0 && source == node { Some(*target) } else if round % 2 == 1 && target == node { Some(*source) } else { None };
                    if let Some(other) = other {
                        sum += (boxes[other].y + boxes[other].height / 2.0) * flow;
                        weight += flow;
                    }
                }
                if weight > 0.0 {
                    let middle = boxes[*node].y + boxes[*node].height / 2.0;
                    boxes[*node].y += (sum / weight - middle) * pull;
                }
            }
            settle(&mut boxes, &columns[c]);
        }
    }
    // Links leave and arrive in the order of the nodes at their far ends, so they cross as little as they can.
    let mut order: Vec<usize> = (0..links.len()).collect();
    let (mut leave, mut arrive) = (vec![0.0; count], vec![0.0; count]);
    let mut ribbons: Vec<SankeyRibbon> = links.iter().map(|(source, target, value)| SankeyRibbon { source: *source, target: *target, value: *value, y0: 0.0, y1: 0.0, width: (value * scale).max(1.0) }).collect();
    order.sort_by(|a, b| boxes[links[*a].1].y.total_cmp(&boxes[links[*b].1].y));
    for link in &order {
        let source = links[*link].0;
        ribbons[*link].y0 = boxes[source].y + leave[source] + ribbons[*link].width / 2.0;
        leave[source] += ribbons[*link].width;
    }
    order.sort_by(|a, b| boxes[links[*a].0].y.total_cmp(&boxes[links[*b].0].y));
    for link in &order {
        let target = links[*link].1;
        ribbons[*link].y1 = boxes[target].y + arrive[target] + ribbons[*link].width / 2.0;
        arrive[target] += ribbons[*link].width;
    }
    (boxes, ribbons)
}

/// How a node's name runs.
#[derive(Clone, Copy, PartialEq, Default, Debug)]
pub enum LabelOrientation {
    /// Beside the node.
    #[default]
    Horizontal,
    /// Along the node, which needs less room at the sides.
    Vertical,
}

#[derive(Clone, Copy)]
struct NodeStyle {
    fill: Option<&'static str>,
    faded_opacity: f64,
    show_labels: bool,
    show_value_labels: bool,
    format_value: Option<fn(f64) -> String>,
    orientation: LabelOrientation,
    get_node_color: Option<fn(usize, &str) -> String>,
}

#[derive(Clone, Copy)]
struct LinkStyle {
    stroke: Option<&'static str>,
    stroke_opacity: f64,
    faded_opacity: f64,
    use_gradient: bool,
    get_node_color: Option<fn(usize, &str) -> String>,
    get_link_color: Option<fn(usize, usize) -> String>,
    get_link_pattern: Option<fn(usize, usize) -> Option<&'static str>>,
}

#[derive(Clone, Copy)]
struct Sankey {
    data: Signal<SankeyData>,
    node_width: f64,
    node_padding: f64,
    margin: Margin,
    node: RwSignal<NodeStyle>,
    link: RwSignal<LinkStyle>,
    tip: RwSignal<(&'static str, Option<fn(f64) -> String>)>,
    hovered_link: RwSignal<Option<usize>>,
}

/// The root of a Sankey diagram: it lays out the nodes and links and draws
/// them. `SankeyNode`, `SankeyLink` and `SankeyTooltip` inside it draw
/// nothing themselves: they set how the chart draws its parts.
#[component]
pub fn SankeyChart(
    #[prop(into)] data: Signal<SankeyData>,
    /// The node bars' width, in pixels.
    #[prop(default = 12.0)]
    node_width: f64,
    /// Pixels between two nodes of a column.
    #[prop(default = 14.0)]
    node_padding: f64,
    /// Room around the diagram, for the names beside the first and last columns.
    #[prop(default = Margin::new(8.0, 96.0, 8.0, 8.0))]
    margin: Margin,
    /// The hovered node, to read or to set from outside.
    #[prop(optional)]
    hovered_node_index: Option<RwSignal<Option<usize>>>,
    #[prop(optional)] on_node_hover_change: Option<Callback<Option<usize>>>,
    #[prop(default = Signal::stored(Status::Ready), into)] status: Signal<Status>,
    #[prop(optional, into)] loading_label: String,
    #[prop(default = 900.0)] animation_duration: f64,
    #[prop(default = "16 / 9")] aspect_ratio: &'static str,
    #[prop(optional, into)] class: String,
    #[prop(optional, into)] style: String,
    #[prop(optional, into)] aria_label: String,
    #[prop(optional, into)] aria_description: String,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    super::charts::isolated(move || {
    provide_context(Sankey {
        data,
        node_width,
        node_padding,
        margin,
        node: RwSignal::new(NodeStyle { fill: None, faded_opacity: 0.3, show_labels: true, show_value_labels: true, format_value: None, orientation: LabelOrientation::Horizontal, get_node_color: None }),
        link: RwSignal::new(LinkStyle { stroke: None, stroke_opacity: 0.45, faded_opacity: 0.08, use_gradient: true, get_node_color: None, get_link_color: None, get_link_pattern: None }),
        tip: RwSignal::new(("Value", None)),
        hovered_link: RwSignal::new(None),
    });
    view! {
        <ChartFrame
            status=status
            loading_label=loading_label
            animation_duration=animation_duration
            aspect_ratio=aspect_ratio
            class=class
            style=style
            aria_label=if aria_label.is_empty() { "Sankey diagram".to_string() } else { aria_label }
            aria_description=aria_description
            hover_index=hovered_node_index
            on_hover_change=on_node_hover_change
        >
            {children.map(|children| children())}
            <SankeyParts />
        </ChartFrame>
    }
    })
}

#[component]
fn SankeyParts() -> impl IntoView {
    let frame = use_frame();
    let sankey = expect_context::<Sankey>();
    view! {
        <g data-slot="sankey" class="chart-fade">
            {move || {
                let (width, height) = frame.size();
                if frame.loading() {
                    return skeleton(Skeleton::Bars, width, height);
                }
                let (data, node, link, (value_label, tip_format)) = (sankey.data.get(), sankey.node.get(), sankey.link.get(), sankey.tip.get());
                let m = sankey.margin;
                let (inner_width, inner_height) = ((width - m.left - m.right).max(10.0), (height - m.top - m.bottom).max(10.0));
                let (boxes, ribbons) = sankey_layout(&data, inner_width, inner_height, sankey.node_width, sankey.node_padding);
                let last = boxes.iter().map(|b| b.column).max().unwrap_or(0);
                let node_color = |pick: Option<fn(usize, &str) -> String>, i: usize| pick.map_or_else(|| node.fill.map_or_else(|| palette(i), str::to_string), |pick| pick(i, data.nodes[i]));
                let print = move |value: f64| tip_format.or(node.format_value).map_or_else(|| format_number(value), |f| f(value));
                let ends: Vec<(usize, usize)> = ribbons.iter().map(|ribbon| (ribbon.source, ribbon.target)).collect();
                let ends = StoredValue::new(ends);
                // A link is lit when it is the hovered one, or touches the hovered node.
                let link_lit = move |i: usize| match (sankey.hovered_link.get(), frame.hover.get()) {
                    (Some(hovered), _) => hovered == i,
                    (None, Some(node)) => ends.with_value(|ends| ends[i].0 == node || ends[i].1 == node),
                    (None, None) => true,
                };
                let node_lit = move |i: usize| match (sankey.hovered_link.get(), frame.hover.get()) {
                    (Some(hovered), _) => ends.with_value(|ends| ends[hovered].0 == i || ends[hovered].1 == i),
                    (None, Some(node)) => node == i || ends.with_value(|ends| ends.iter().any(|(a, b)| (*a == node && *b == i) || (*b == node && *a == i))),
                    (None, None) => true,
                };
                let links = ribbons
                    .iter()
                    .enumerate()
                    .map(|(i, ribbon)| {
                        let (x0, x1) = (m.left + boxes[ribbon.source].x + sankey.node_width, m.left + boxes[ribbon.target].x);
                        let (y0, y1, bend) = (m.top + ribbon.y0, m.top + ribbon.y1, (x0 + x1) / 2.0);
                        let (from, to) = (node_color(link.get_node_color, ribbon.source), node_color(link.get_node_color, ribbon.target));
                        let ramp = format!("sankey-{}-{i}", frame.id);
                        let pattern = link.get_link_pattern.and_then(|pick| pick(ribbon.source, ribbon.target));
                        let (flat, gradient) = match (pattern, link.get_link_color, link.stroke) {
                            (Some(id), _, _) => (format!("url(#{id})"), false),
                            (None, Some(pick), _) => (pick(ribbon.source, ribbon.target), false),
                            (None, None, Some(stroke)) => (stroke.to_string(), false),
                            (None, None, None) if link.use_gradient => (format!("url(#{ramp})"), true),
                            (None, None, None) => (from.clone(), false),
                        };
                        let rows = vec![TooltipRow { color: from.clone(), label: value_label.to_string(), value: print(ribbon.value) }];
                        let title = format!("{} → {}", data.nodes[ribbon.source], data.nodes[ribbon.target]);
                        view! {
                            {gradient
                                .then(|| {
                                    view! {
                                        <defs>
                                            <linearGradient id=ramp gradientUnits="userSpaceOnUse" x1=x0 x2=x1 y1="0" y2="0">
                                                <stop offset="0" stop-color=from.clone() />
                                                <stop offset="1" stop-color=to />
                                            </linearGradient>
                                        </defs>
                                    }
                                })}
                            <path
                                d=format!("M{x0:.1},{y0:.1}C{bend:.1},{y0:.1} {bend:.1},{y1:.1} {x1:.1},{y1:.1}")
                                fill="none"
                                stroke=flat
                                stroke-width=ribbon.width
                                stroke-opacity={move || if link_lit(i) { if pattern.is_some() { 0.9 } else { link.stroke_opacity } } else { link.faded_opacity }}
                                on:pointermove=move |ev| {
                                    if sankey.hovered_link.get_untracked() != Some(i) {
                                        sankey.hovered_link.set(Some(i));
                                    }
                                    let (x, y) = frame.place(&ev);
                                    frame.tip.set(Some(super::chart_frame::Tip { x, y, title: title.clone(), rows: rows.clone() }));
                                }
                                on:pointerleave=move |_| sankey.hovered_link.set(None)
                            />
                        }
                    })
                    .collect_view();
                let nodes = boxes
                    .iter()
                    .enumerate()
                    .filter(|(_, node)| node.value > 0.0)
                    .map(|(i, b)| {
                        let (x, y) = (m.left + b.x, m.top + b.y);
                        let color = node_color(node.get_node_color, i);
                        let name = data.nodes[i];
                        let amount = node.format_value.map_or_else(|| format_number(b.value), |f| f(b.value));
                        let rows = vec![TooltipRow { color: color.clone(), label: value_label.to_string(), value: print(b.value) }];
                        // Names sit to the right of a node, except in the last column when there is no room there.
                        let left = b.column == last && last > 0 && m.right < 60.0;
                        let label = node.show_labels.then(|| match node.orientation {
                            LabelOrientation::Horizontal => {
                                let (lx, anchor) = if left { (x - 6.0, "end") } else { (x + sankey.node_width + 6.0, "start") };
                                view! {
                                    <text x=lx y={y + b.height / 2.0 + if node.show_value_labels { -1.0 } else { 4.0 }} text-anchor=anchor class="pointer-events-none fill-foreground text-[11px] font-medium">{name}</text>
                                    {node.show_value_labels.then(|| view! { <text x=lx y=y + b.height / 2.0 + 11.0 text-anchor=anchor class="pointer-events-none fill-muted-foreground text-[10px] tabular-nums">{amount.clone()}</text> })}
                                }
                                    .into_any()
                            }
                            LabelOrientation::Vertical => {
                                let (lx, ly) = (if left { x - 5.0 } else { x + sankey.node_width + 11.0 }, y + b.height / 2.0);
                                view! { <text x=lx y=ly text-anchor="middle" transform=format!("rotate(-90 {lx} {ly})") class="pointer-events-none fill-foreground text-[10px] font-medium">{name}</text> }.into_any()
                            }
                        });
                        view! {
                            <g opacity=move || if node_lit(i) { 1.0 } else { node.faded_opacity }>
                                <rect x=x y=y width=sankey.node_width height=b.height rx="2" fill=color on:pointermove=move |ev| frame.show(&ev, i, name, rows.clone()) />
                                {label}
                            </g>
                        }
                    })
                    .collect_view();
                view! { {links} {nodes} }.into_any()
            }}
        </g>
    }
}

/// How the chart draws its node bars and their labels.
#[component]
pub fn SankeyNode(
    /// One color for every node, in place of the theme's in turn.
    #[prop(optional)]
    fill: Option<&'static str>,
    /// The other nodes' opacity while one is hovered.
    #[prop(default = 0.3)]
    faded_opacity: f64,
    #[prop(default = true)] show_labels: bool,
    /// Each node's value under its name.
    #[prop(default = true)]
    show_value_labels: bool,
    #[prop(optional)] format_value: Option<fn(f64) -> String>,
    #[prop(optional)] label_orientation: LabelOrientation,
    /// A node's color, from its index and its name.
    #[prop(optional)]
    get_node_color: Option<fn(usize, &str) -> String>,
) -> impl IntoView {
    let sankey = expect_context::<Sankey>();
    sankey.node.set(NodeStyle { fill, faded_opacity, show_labels, show_value_labels, format_value, orientation: label_orientation, get_node_color });
}

/// How the chart draws its links: a gradient from source to target by
/// default, or one color, or a pattern.
#[component]
pub fn SankeyLink(
    /// One color for every link.
    #[prop(optional)]
    stroke: Option<&'static str>,
    #[prop(default = 0.45)] stroke_opacity: f64,
    /// The other links' opacity while a node or a link is hovered.
    #[prop(default = 0.08)]
    faded_opacity: f64,
    /// Fades each link from its source's color to its target's. False
    /// paints it in the color of the node it leaves.
    #[prop(default = true)]
    use_gradient: bool,
    /// The same function given to `SankeyNode`, so the links match the nodes.
    #[prop(optional)]
    get_node_color: Option<fn(usize, &str) -> String>,
    /// A link's color, from its source's and its target's index.
    #[prop(optional)]
    get_link_color: Option<fn(usize, usize) -> String>,
    /// The id of a pattern defined in the chart for a link, or `None` to
    /// keep its color.
    #[prop(optional)]
    get_link_pattern: Option<fn(usize, usize) -> Option<&'static str>>,
) -> impl IntoView {
    let sankey = expect_context::<Sankey>();
    sankey.link.set(LinkStyle { stroke, stroke_opacity, faded_opacity, use_gradient, get_node_color, get_link_color, get_link_pattern });
}

/// Turns on the panel that follows the pointer over a node or a link.
#[component]
pub fn SankeyTooltip(
    /// What the panel calls the value.
    #[prop(default = "Value")]
    value_label: &'static str,
    #[prop(optional)] format_value: Option<fn(f64) -> String>,
) -> impl IntoView {
    let frame = use_frame();
    let sankey = expect_context::<Sankey>();
    frame.tooltip.set(true);
    sankey.tip.set((value_label, format_value));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nodes_go_in_columns_and_stay_inside_the_box_without_overlapping() {
        let data = SankeyData { nodes: vec!["Search", "Social", "Landing", "Pricing", "Signup", "Left"], links: vec![(0, 2, 60.0), (1, 2, 40.0), (2, 3, 70.0), (2, 5, 30.0), (3, 4, 45.0), (3, 5, 25.0)] };
        let (boxes, ribbons) = sankey_layout(&data, 600.0, 300.0, 12.0, 14.0);
        assert_eq!(boxes.iter().map(|b| b.column).collect::<Vec<_>>(), vec![0, 0, 1, 2, 3, 3]);
        assert!(boxes.iter().all(|b| b.y >= -1e-6 && b.y + b.height <= 300.0 + 1e-6), "{boxes:?}");
        // The two sources share a column and don't overlap.
        let (a, b) = (boxes[0], boxes[1]);
        assert!(a.y + a.height <= b.y + 1e-6 || b.y + b.height <= a.y + 1e-6);
        // A node is as tall as what flows through it, and its links fill it.
        assert!((boxes[2].height - ribbons[0].width - ribbons[1].width).abs() < 1e-6);
        assert_eq!(ribbons.len(), 6);
    }
}
