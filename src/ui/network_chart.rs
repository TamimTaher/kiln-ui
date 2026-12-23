//! A network chart: service dependencies, review ties or any other graph,
//! laid out by a force simulation. Hover a node to light its neighbors,
//! and drag one to pin it in place.

// The docs site doesn't use every prop.
#![allow(dead_code)]

use super::chart_frame::{palette, skeleton, use_frame, ChartFrame, LegendHover, Skeleton};
use super::charts::{format_number, Status, TooltipRow};
use leptos::prelude::*;

/// One node. Its group colors it and its value sizes it.
#[derive(Clone, PartialEq, Debug)]
pub struct NetworkNode {
    pub id: &'static str,
    pub group: &'static str,
    pub value: f64,
}

/// One link between two node ids. Its value draws it thicker and pulls its
/// nodes closer.
#[derive(Clone, PartialEq, Debug)]
pub struct NetworkLink {
    pub source: &'static str,
    pub target: &'static str,
    pub value: f64,
}

/// A graph: its nodes and the links between them.
#[derive(Clone, PartialEq, Debug, Default)]
pub struct NetworkData {
    pub nodes: Vec<NetworkNode>,
    pub links: Vec<NetworkLink>,
}

impl NetworkData {
    /// Builds a graph from `(id, group, value)` and `(source, target, value)` lists.
    pub fn new(nodes: &[(&'static str, &'static str, f64)], links: &[(&'static str, &'static str, f64)]) -> Self {
        Self { nodes: nodes.iter().map(|(id, group, value)| NetworkNode { id, group, value: *value }).collect(), links: links.iter().map(|(source, target, value)| NetworkLink { source, target, value: *value }).collect() }
    }
    /// The groups, in order of first appearance.
    pub fn groups(&self) -> Vec<&'static str> {
        let mut groups = Vec::new();
        for node in &self.nodes {
            if !groups.contains(&node.group) {
                groups.push(node.group);
            }
        }
        groups
    }
    fn pairs(&self) -> Vec<(usize, usize, f64)> {
        self.links.iter().filter_map(|link| Some((self.nodes.iter().position(|node| node.id == link.source)?, self.nodes.iter().position(|node| node.id == link.target)?, link.value.max(0.1)))).collect()
    }
}

/// Runs the force layout for a number of steps from the places given:
/// links pull their ends to `distance`, every node pushes the others away,
/// and a weak pull keeps the graph around the origin. A pinned node stays
/// where it is. The same input always gives the same output.
pub fn simulate(mut at: Vec<(f64, f64)>, pairs: &[(usize, usize, f64)], distance: f64, repulsion: f64, pinned: Option<usize>, steps: usize) -> Vec<(f64, f64)> {
    let count = at.len();
    for step in 0..steps {
        // The pushes shrink as the layout settles.
        let heat = 1.0 - step as f64 / steps as f64;
        let mut push = vec![(0.0, 0.0); count];
        for a in 0..count {
            for b in a + 1..count {
                let (dx, dy) = (at[a].0 - at[b].0, at[a].1 - at[b].1);
                let far = (dx * dx + dy * dy).max(0.01);
                let force = repulsion / far;
                let (fx, fy) = (dx / far.sqrt() * force, dy / far.sqrt() * force);
                push[a] = (push[a].0 + fx, push[a].1 + fy);
                push[b] = (push[b].0 - fx, push[b].1 - fy);
            }
        }
        for (a, b, weight) in pairs {
            let (dx, dy) = (at[*b].0 - at[*a].0, at[*b].1 - at[*a].1);
            let far = (dx * dx + dy * dy).sqrt().max(0.01);
            // A heavier link is a shorter, stiffer spring.
            let stretch = (far - distance / weight.sqrt()) / far * 0.08 * weight.sqrt().min(3.0);
            push[*a] = (push[*a].0 + dx * stretch, push[*a].1 + dy * stretch);
            push[*b] = (push[*b].0 - dx * stretch, push[*b].1 - dy * stretch);
        }
        for (i, place) in at.iter_mut().enumerate() {
            if pinned == Some(i) {
                continue;
            }
            let (fx, fy) = (push[i].0 - place.0 * 0.012, push[i].1 - place.1 * 0.012);
            let size = (fx * fx + fy * fy).sqrt();
            let most = 12.0 * heat + 0.2;
            let scale = if size > most { most / size } else { 1.0 };
            *place = (place.0 + fx * scale, place.1 + fy * scale);
        }
    }
    at
}

/// Where the nodes start: a spiral, so no two share a place.
fn spiral(count: usize, distance: f64) -> Vec<(f64, f64)> {
    (0..count)
        .map(|i| {
            let (radius, angle) = (distance * 0.6 * (i as f64 + 0.5).sqrt(), i as f64 * 2.399_963);
            (radius * angle.cos(), radius * angle.sin())
        })
        .collect()
}

#[derive(Clone, Copy)]
struct Network {
    data: Signal<NetworkData>,
    places: RwSignal<Vec<(f64, f64)>>,
    node_size: (f64, f64),
    colors: StoredValue<Vec<&'static str>>,
    format_value: Option<fn(f64) -> String>,
    value_label: &'static str,
    draggable: bool,
    link_distance: f64,
    repulsion: f64,
    labels: RwSignal<Option<f64>>,
    group_hover: Option<RwSignal<Option<usize>>>,
}

/// The root of a network chart: it runs the force layout, draws the nodes
/// and links, and handles hover and dragging.
#[component]
pub fn NetworkChart(
    #[prop(into)] data: Signal<NetworkData>,
    /// Whether a node can be dragged to a place and pinned there.
    #[prop(default = true)]
    draggable: bool,
    /// How far apart linked nodes settle, in pixels.
    #[prop(default = 46.0)]
    link_distance: f64,
    /// How hard every node pushes the others away.
    #[prop(default = 120.0)]
    repulsion: f64,
    /// The smallest and the largest dot radius.
    #[prop(default = (4.0, 13.0))]
    node_size: (f64, f64),
    /// A color per group, in place of the theme's.
    #[prop(optional)]
    colors: Vec<&'static str>,
    #[prop(optional)] format_value: Option<fn(f64) -> String>,
    /// What the tooltip calls a node's value.
    #[prop(default = "Value")]
    value_label: &'static str,
    /// Runs with the hovered node's group, as its index in order of first appearance.
    #[prop(optional)]
    on_hover_change: Option<Callback<Option<usize>>>,
    #[prop(default = Signal::stored(Status::Ready), into)] status: Signal<Status>,
    #[prop(optional, into)] loading_label: String,
    #[prop(default = 900.0)] animation_duration: f64,
    #[prop(default = "16 / 10")] aspect_ratio: &'static str,
    #[prop(optional, into)] class: String,
    #[prop(optional, into)] style: String,
    #[prop(optional, into)] aria_label: String,
    #[prop(optional, into)] aria_description: String,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    super::charts::isolated(move || {
    // The layout runs before the first draw, and again when the graph changes.
    let places = RwSignal::new(Vec::new());
    Effect::new(move |_| {
        let graph = data.get();
        places.set(simulate(spiral(graph.nodes.len(), link_distance), &graph.pairs(), link_distance, repulsion * 10.0, None, 320));
    });
    let group_hover = use_context::<LegendHover>().map(|shared| shared.0);
    let network = Network { data, places, node_size, colors: StoredValue::new(colors), format_value, value_label, draggable, link_distance, repulsion: repulsion * 10.0, labels: RwSignal::new(None), group_hover };
    provide_context(network);
    view! {
        <ChartFrame
            status=status
            loading_label=loading_label
            animation_duration=animation_duration
            aspect_ratio=aspect_ratio
            class=class
            style=style
            aria_label=if aria_label.is_empty() { "Network chart".to_string() } else { aria_label }
            aria_description=aria_description
        >
            {children.map(|children| children())}
            <NetworkGraph on_hover_change=on_hover_change />
        </ChartFrame>
    }
    })
}

#[component]
fn NetworkGraph(on_hover_change: Option<Callback<Option<usize>>>) -> impl IntoView {
    let frame = use_frame();
    let network = expect_context::<Network>();
    // The node being dragged, and the scale and offset the layout is drawn at.
    let held = StoredValue::new(None::<usize>);
    let view_box = StoredValue::new((1.0, 0.0, 0.0));
    let hover_group = move |group: Option<usize>| {
        if let Some(shared) = network.group_hover {
            if shared.get_untracked() != group {
                shared.set(group);
            }
        }
        if let Some(changed) = on_hover_change {
            changed.run(group);
        }
    };
    view! {
        <g
            data-slot="network-graph"
            class="chart-fade"
            on:pointermove=move |ev| {
                let Some(index) = held.get_value() else { return };
                let ((x, y), (scale, dx, dy)) = (frame.place(&ev), view_box.get_value());
                let graph = network.data.get_untracked();
                let mut places = network.places.get_untracked();
                if let Some(place) = places.get_mut(index) {
                    *place = ((x - dx) / scale, (y - dy) / scale);
                }
                // The rest of the graph settles again around the held node.
                network.places.set(simulate(places, &graph.pairs(), network.link_distance, network.repulsion, Some(index), 24));
            }
            on:pointerup=move |_| held.set_value(None)
            on:pointerleave=move |_| {
                held.set_value(None);
                hover_group(None);
            }
        >
            {move || {
                let (width, height) = frame.size();
                if frame.loading() {
                    return skeleton(Skeleton::Circle, width, height);
                }
                let (graph, places) = (network.data.get(), network.places.get());
                if places.len() != graph.nodes.len() {
                    return ().into_any();
                }
                let (low, high) = graph.nodes.iter().fold((f64::INFINITY, f64::NEG_INFINITY), |(low, high), node| (low.min(node.value), high.max(node.value)));
                let radius = |value: f64| network.node_size.0 + (value - low) / (high - low).max(1e-9) * (network.node_size.1 - network.node_size.0);
                // Fit the layout's box into the chart's, keeping its shape.
                let (x0, x1, y0, y1) = places.iter().fold((f64::INFINITY, f64::NEG_INFINITY, f64::INFINITY, f64::NEG_INFINITY), |(x0, x1, y0, y1), (x, y)| (x0.min(*x), x1.max(*x), y0.min(*y), y1.max(*y)));
                let pad = network.node_size.1 + 18.0;
                let scale = ((width - pad * 2.0) / (x1 - x0).max(1.0)).min((height - pad * 2.0) / (y1 - y0).max(1.0)).min(3.0);
                let (dx, dy) = (width / 2.0 - (x0 + x1) / 2.0 * scale, height / 2.0 - (y0 + y1) / 2.0 * scale);
                if held.get_value().is_none() {
                    view_box.set_value((scale, dx, dy));
                }
                let (scale, dx, dy) = view_box.get_value();
                let at = |i: usize| (places[i].0 * scale + dx, places[i].1 * scale + dy);
                let (groups, pairs) = (graph.groups(), graph.pairs());
                let color = |node: usize| {
                    let group = groups.iter().position(|group| *group == graph.nodes[node].group).unwrap_or(0);
                    network.colors.with_value(|colors| if colors.is_empty() { palette(group) } else { colors[group % colors.len()].to_string() })
                };
                let neighbors: Vec<Vec<usize>> = (0..graph.nodes.len()).map(|i| pairs.iter().filter_map(|(a, b, _)| if *a == i { Some(*b) } else if *b == i { Some(*a) } else { None }).collect()).collect();
                let near = StoredValue::new(neighbors.clone());
                // A node is lit when it is the hovered one, its neighbor, or in the group a legend picked.
                let lit = move |i: usize, group: usize| match (frame.hover.get(), network.group_hover.and_then(|shared| shared.get())) {
                    (Some(hovered), _) => hovered == i || near.with_value(|all| all[hovered].contains(&i)),
                    (None, Some(picked)) => picked == group,
                    (None, None) => true,
                };
                let lines = pairs
                    .iter()
                    .map(|(a, b, weight)| {
                        let ((x1, y1), (x2, y2), (a, b)) = (at(*a), at(*b), (*a, *b));
                        view! { <line x1=x1 y1=y1 x2=x2 y2=y2 stroke="var(--muted-foreground)" stroke-width=weight.sqrt().clamp(1.0, 4.0) stroke-opacity={move || match frame.hover.get() { Some(hovered) if hovered != a && hovered != b => 0.08, Some(_) => 0.8, None => 0.35 }} /> }
                    })
                    .collect_view();
                let minimum = network.labels.get();
                let dots = graph
                    .nodes
                    .iter()
                    .enumerate()
                    .map(|(i, node)| {
                        let ((x, y), r, paint) = (at(i), radius(node.value), color(i));
                        let group = groups.iter().position(|group| *group == node.group).unwrap_or(0);
                        let rows = vec![
                            TooltipRow { color: paint.clone(), label: "Group".to_string(), value: node.group.to_string() },
                            TooltipRow { color: "transparent".to_string(), label: network.value_label.to_string(), value: network.format_value.map_or_else(|| format_number(node.value), |f| f(node.value)) },
                            TooltipRow { color: "transparent".to_string(), label: "Links".to_string(), value: neighbors[i].len().to_string() },
                        ];
                        let title = node.id;
                        view! {
                            <g opacity=move || if lit(i, group) { 1.0 } else { 0.18 }>
                                <circle
                                    cx=x
                                    cy=y
                                    r=r
                                    fill=paint
                                    stroke="var(--background)"
                                    stroke-width="1.5"
                                    class=if network.draggable { "cursor-grab" } else { "" }
                                    on:pointermove=move |ev| {
                                        frame.show(&ev, i, title, rows.clone());
                                        hover_group(Some(group));
                                    }
                                    on:pointerdown=move |ev| {
                                        if network.draggable {
                                            ev.prevent_default();
                                            held.set_value(Some(i));
                                        }
                                    }
                                />
                                {minimum.filter(|least| r >= *least).map(|_| view! { <text x=x y=y - r - 4.0 text-anchor="middle" class="pointer-events-none fill-foreground text-[10px]">{node.id}</text> })}
                            </g>
                        }
                    })
                    .collect_view();
                view! { {lines} {dots} }.into_any()
            }}
        </g>
    }
}

/// Each node's name over its dot, or only the larger nodes' with
/// `min_radius`.
#[component]
pub fn NetworkLabels(
    /// The smallest dot that still gets its name.
    #[prop(optional)]
    min_radius: f64,
) -> impl IntoView {
    let network = expect_context::<Network>();
    network.labels.set(Some(min_radius));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_layout_is_the_same_every_time_and_keeps_linked_nodes_near() {
        let pairs = [(0, 1, 1.0), (1, 2, 1.0), (3, 4, 1.0)];
        let run = || simulate(spiral(5, 46.0), &pairs, 46.0, 1200.0, None, 320);
        let (first, second) = (run(), run());
        assert_eq!(first, second);
        let far = |a: usize, b: usize| ((first[a].0 - first[b].0).powi(2) + (first[a].1 - first[b].1).powi(2)).sqrt();
        // Linked nodes end up closer than unlinked ones.
        assert!(far(0, 1) < far(0, 4), "{} {}", far(0, 1), far(0, 4));
        assert!(first.iter().all(|(x, y)| x.is_finite() && y.is_finite()));
    }
}
