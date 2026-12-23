//! A tree chart: org charts, site maps and file trees, drawn as nodes and
//! links. Lay it out sideways, top down or in a circle, and click a branch
//! to fold it away.

// The docs site doesn't use every prop.
#![allow(dead_code)]

use super::chart_frame::{palette, polar, skeleton, use_frame, ChartFrame, Skeleton, TreeNode};
use super::charts::{format_number, Status, TooltipRow};
use leptos::prelude::*;
use std::f64::consts::TAU;

/// Where the root sits.
#[derive(Clone, Copy, PartialEq, Default, Debug)]
pub enum TreeLayout {
    /// The root on the left.
    #[default]
    Horizontal,
    /// The root at the top.
    Vertical,
    /// The root in the middle.
    Radial,
}

/// How deep the leaves sit.
#[derive(Clone, Copy, PartialEq, Default, Debug)]
pub enum TreeVariant {
    /// Every node at its own depth.
    #[default]
    Tidy,
    /// A dendrogram: every leaf at the same depth.
    Cluster,
}

/// One node as laid out: where it is across the tree and how deep, both
/// from 0 to 1.
#[derive(Clone, PartialEq, Debug)]
struct Placed {
    path: Vec<usize>,
    parent: Option<usize>,
    name: String,
    value: f64,
    children: usize,
    hidden: usize,
    branch: usize,
    across: f64,
    depth: f64,
}

/// A node's key in the folded list: the names from the root's children down, joined by "/".
fn key(root: &TreeNode, path: &[usize]) -> String {
    root.names(path)[1..].join("/")
}

fn count(node: &TreeNode) -> usize {
    node.children.iter().map(|child| 1 + count(child)).sum()
}

/// Lays the tree out: leaves evenly spaced across, each branch centered
/// over its children.
fn place(root: &TreeNode, folded: &[String], variant: TreeVariant) -> Vec<Placed> {
    fn walk(root: &TreeNode, node: &TreeNode, path: Vec<usize>, parent: Option<usize>, branch: usize, folded: &[String], out: &mut Vec<Placed>, leaves: &mut f64) -> usize {
        let index = out.len();
        let closed = !path.is_empty() && folded.contains(&key(root, &path));
        out.push(Placed { path: path.clone(), parent, name: node.name.clone(), value: node.total(), children: node.children.len(), hidden: if closed { count(node) } else { 0 }, branch, across: 0.0, depth: path.len() as f64 });
        if closed || node.children.is_empty() {
            out[index].across = *leaves;
            *leaves += 1.0;
            return index;
        }
        let kids: Vec<usize> = node
            .children
            .iter()
            .enumerate()
            .map(|(i, child)| {
                let mut next = path.clone();
                next.push(i);
                walk(root, child, next, Some(index), if path.is_empty() { i } else { branch }, folded, out, leaves)
            })
            .collect();
        out[index].across = kids.iter().map(|kid| out[*kid].across).sum::<f64>() / kids.len() as f64;
        index
    }
    let (mut out, mut leaves) = (Vec::new(), 0.0);
    walk(root, root, Vec::new(), None, 0, folded, &mut out, &mut leaves);
    let deepest = out.iter().map(|node| node.depth).fold(1.0, f64::max);
    let last = (leaves - 1.0).max(1.0);
    for node in &mut out {
        // In a dendrogram every node without shown children moves out to the last column.
        if variant == TreeVariant::Cluster && (node.children == 0 || node.hidden > 0) {
            node.depth = deepest;
        }
        node.across /= last;
        node.depth /= deepest;
    }
    out
}

#[derive(Clone, Copy)]
struct Tree {
    data: Signal<TreeNode>,
    folded: RwSignal<Vec<String>>,
    variant: TreeVariant,
    layout: TreeLayout,
    collapsible: bool,
    node_size: f64,
    colors: StoredValue<Vec<&'static str>>,
    format_value: Option<fn(f64) -> String>,
    value_label: &'static str,
    labels: RwSignal<Option<bool>>,
}

/// The root of a tree chart: it lays out the hierarchy, draws the dots and
/// curved links, and folds branches.
#[component]
pub fn TreeChart(
    /// The root. Each node has a name and optional children.
    #[prop(into)]
    data: Signal<TreeNode>,
    #[prop(optional)] variant: TreeVariant,
    #[prop(optional)] layout: TreeLayout,
    /// Whether a click on a branch folds its children away.
    #[prop(default = true)]
    collapsible: bool,
    /// The branches folded at first, by their path from the root's
    /// children: "Docs", or "Engineering/Platform" one level down.
    #[prop(optional)]
    default_collapsed: Vec<&'static str>,
    /// The dots' radius.
    #[prop(default = 4.5)]
    node_size: f64,
    /// A color per top-level branch, in place of the theme's.
    #[prop(optional)]
    colors: Vec<&'static str>,
    #[prop(optional)] format_value: Option<fn(f64) -> String>,
    /// What the tooltip calls the value.
    #[prop(default = "Value")]
    value_label: &'static str,
    #[prop(default = Signal::stored(Status::Ready), into)] status: Signal<Status>,
    #[prop(optional, into)] loading_label: String,
    #[prop(default = 900.0)] animation_duration: f64,
    /// The chart's shape. Left out, a radial tree is square and the others 16:9.
    #[prop(optional)]
    aspect_ratio: &'static str,
    #[prop(optional, into)] class: String,
    #[prop(optional, into)] style: String,
    #[prop(optional, into)] aria_label: String,
    #[prop(optional, into)] aria_description: String,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    super::charts::isolated(move || {
    provide_context(Tree {
        data,
        folded: RwSignal::new(default_collapsed.into_iter().map(str::to_string).collect()),
        variant,
        layout,
        collapsible,
        node_size,
        colors: StoredValue::new(colors),
        format_value,
        value_label,
        labels: RwSignal::new(None),
    });
    let shape = match (aspect_ratio, layout) {
        ("", TreeLayout::Radial) => "1 / 1",
        ("", _) => "16 / 9",
        (given, _) => given,
    };
    view! {
        <ChartFrame
            status=status
            loading_label=loading_label
            animation_duration=animation_duration
            aspect_ratio=shape
            class=class
            style=style
            aria_label=if aria_label.is_empty() { "Tree chart".to_string() } else { aria_label }
            aria_description=aria_description
        >
            {children.map(|children| children())}
            <TreeNodes />
        </ChartFrame>
    }
    })
}

#[component]
fn TreeNodes() -> impl IntoView {
    let frame = use_frame();
    let tree = expect_context::<Tree>();
    let print = move |value: f64| tree.format_value.map_or_else(|| format_number(value), |f| f(value));
    view! {
        <g data-slot="tree-nodes" class="chart-fade">
            {move || {
                let (width, height) = frame.size();
                if frame.loading() {
                    return skeleton(Skeleton::Rows, width, height);
                }
                let root = tree.data.get();
                let nodes = place(&root, &tree.folded.get(), tree.variant);
                let labels = tree.labels.get();
                // Room for the names: beside the last column, or around the circle.
                let room = if labels.is_some() { 84.0 } else { 14.0 };
                let at = |node: &Placed| match tree.layout {
                    TreeLayout::Horizontal => (14.0 + node.depth * (width - 28.0 - room), 14.0 + node.across * (height - 28.0)),
                    TreeLayout::Vertical => (20.0 + node.across * (width - 40.0), 16.0 + node.depth * (height - 32.0 - if labels.is_some() { 18.0 } else { 0.0 })),
                    TreeLayout::Radial => polar(width / 2.0, height / 2.0, node.depth * (width.min(height) / 2.0 - room.min(60.0)), node.across * TAU * (nodes.len() as f64 - 1.0) / nodes.len() as f64),
                };
                let color = |node: &Placed| if node.path.is_empty() { "var(--muted-foreground)".to_string() } else { tree.colors.with_value(|colors| if colors.is_empty() { palette(node.branch) } else { colors[node.branch % colors.len()].to_string() }) };
                let links = nodes
                    .iter()
                    .filter_map(|node| {
                        let parent = &nodes[node.parent?];
                        let ((x1, y1), (x2, y2)) = (at(parent), at(node));
                        let path = match tree.layout {
                            TreeLayout::Horizontal => format!("M{x1:.1},{y1:.1}C{:.1},{y1:.1} {:.1},{y2:.1} {x2:.1},{y2:.1}", (x1 + x2) / 2.0, (x1 + x2) / 2.0),
                            TreeLayout::Vertical => format!("M{x1:.1},{y1:.1}C{x1:.1},{:.1} {x2:.1},{:.1} {x2:.1},{y2:.1}", (y1 + y2) / 2.0, (y1 + y2) / 2.0),
                            TreeLayout::Radial => format!("M{x1:.1},{y1:.1}L{x2:.1},{y2:.1}"),
                        };
                        Some(view! { <path d=path fill="none" stroke=color(node) stroke-opacity="0.45" stroke-width="1.5" /> })
                    })
                    .collect_view();
                let dots = nodes
                    .iter()
                    .enumerate()
                    .map(|(i, node)| {
                        let (x, y) = at(node);
                        let paint = color(node);
                        let branch = node.children > 0 && !node.path.is_empty();
                        let folded = node.hidden > 0;
                        let id = key(&root, &node.path);
                        let title = if node.path.is_empty() { node.name.clone() } else { root.names(&node.path)[1..].join(" / ") };
                        let mut rows = vec![TooltipRow { color: paint.clone(), label: tree.value_label.to_string(), value: print(node.value) }];
                        if node.children > 0 {
                            rows.push(TooltipRow { color: "transparent".to_string(), label: "Children".to_string(), value: if folded { format!("{} ({} hidden)", node.children, node.hidden) } else { node.children.to_string() } });
                        }
                        let can_fold = tree.collapsible && branch;
                        let text = labels.map(|values| {
                            let name = if values && node.children == 0 { format!("{} · {}", node.name, print(node.value)) } else { node.name.clone() };
                            let (lx, ly, anchor) = match tree.layout {
                                TreeLayout::Horizontal if node.children == 0 || folded => (x + 9.0, y + 3.5, "start"),
                                TreeLayout::Horizontal => (x, y - 9.0, "middle"),
                                TreeLayout::Vertical if node.children == 0 || folded => (x, y + 16.0, "middle"),
                                TreeLayout::Vertical => (x + 9.0, y + 3.5, "start"),
                                TreeLayout::Radial if x >= width / 2.0 => (x + 8.0, y + 3.5, "start"),
                                TreeLayout::Radial => (x - 8.0, y + 3.5, "end"),
                            };
                            view! { <text x=lx y=ly text-anchor=anchor class="pointer-events-none fill-foreground text-[10px]">{name}</text> }
                        });
                        view! {
                            <g opacity=move || frame.dim(i, 0.4)>
                                <circle
                                    cx=x
                                    cy=y
                                    r=if folded { tree.node_size + 1.5 } else { tree.node_size }
                                    fill=if folded || node.children == 0 { paint.clone() } else { "var(--background)".to_string() }
                                    stroke=paint
                                    stroke-width="2"
                                    class=if can_fold { "cursor-pointer" } else { "" }
                                    tabindex=if can_fold { "0" } else { "-1" }
                                    on:pointermove=move |ev| frame.show(&ev, i, title.clone(), rows.clone())
                                    on:click={
                                        let id = id.clone();
                                        move |_| {
                                            if can_fold {
                                                tree.folded.update(|all| if let Some(at) = all.iter().position(|other| *other == id) { all.remove(at); } else { all.push(id.clone()); });
                                            }
                                        }
                                    }
                                    on:keydown=move |ev| {
                                        if can_fold && ev.key() == "Enter" {
                                            tree.folded.update(|all| if let Some(at) = all.iter().position(|other| *other == id) { all.remove(at); } else { all.push(id.clone()); });
                                        }
                                    }
                                />
                                {text}
                            </g>
                        }
                    })
                    .collect_view();
                view! { {links} {dots} }.into_any()
            }}
        </g>
    }
}

/// Each node's name beside its dot, with leaf values if you ask for them.
#[component]
pub fn TreeLabels(#[prop(optional)] show_values: bool) -> impl IntoView {
    let tree = expect_context::<Tree>();
    tree.labels.set(Some(show_values));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_branch_sits_over_its_children_and_folding_hides_them() {
        let root = TreeNode::branch("Root", vec![TreeNode::branch("A", vec![TreeNode::leaf("a1", 1.0), TreeNode::leaf("a2", 1.0)]), TreeNode::leaf("B", 3.0)]);
        let open = place(&root, &[], TreeVariant::Tidy);
        assert_eq!(open.len(), 5);
        // A is halfway between its two leaves, which are the first two of three.
        assert!((open[1].across - 0.25).abs() < 1e-9, "{}", open[1].across);
        let folded = place(&root, &["A".to_string()], TreeVariant::Tidy);
        assert_eq!(folded.len(), 3);
        assert_eq!(folded[1].hidden, 2);
        // In a dendrogram the leaf B moves out to the deepest column.
        let cluster = place(&root, &[], TreeVariant::Cluster);
        assert_eq!(cluster[4].depth, 1.0);
    }
}
