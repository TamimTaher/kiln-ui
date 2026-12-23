//! A sunburst chart: budgets, disk usage and other hierarchies as nested
//! rings you can drill into. Click a branch to zoom in, and the center or
//! a breadcrumb takes you back out.

// The docs site doesn't use every prop.
#![allow(dead_code)]

use super::chart_frame::{arc_slice, palette, polar, skeleton, use_frame, ChartFrame, Frame, Skeleton, TreeNode};
use super::charts::{format_number, Status, TooltipRow};
use leptos::prelude::*;
use std::f64::consts::TAU;

/// One arc of the rings, as laid out for the whole tree.
#[derive(Clone, PartialEq, Debug)]
pub struct SunburstArc {
    /// The names on the path from the root's children, joined with " / ".
    pub id: String,
    pub path: Vec<usize>,
    pub name: String,
    pub value: f64,
    /// How many levels below the root: 1 for its children.
    pub depth: usize,
    /// Where it starts and ends, as shares of the full circle.
    pub from: f64,
    pub to: f64,
    /// The top-level branch it belongs to.
    pub branch: usize,
    pub color: String,
    pub has_children: bool,
}

/// Lays the tree out as arcs, parents before their children. An arc's
/// index in this list is what `SunburstSegment` and `hovered_index` use.
pub fn build_arcs(root: &TreeNode) -> Vec<SunburstArc> {
    fn walk(node: &TreeNode, path: &[usize], names: &[String], from: f64, to: f64, branch: usize, inherited: &str, out: &mut Vec<SunburstArc>) {
        let total = node.total().max(1e-12);
        let mut at = from;
        for (i, child) in node.children.iter().enumerate() {
            let span = (to - from) * child.total() / total;
            let (mut here, mut trail) = (path.to_vec(), names.to_vec());
            here.push(i);
            trail.push(child.name.clone());
            let branch = if path.is_empty() { i } else { branch };
            // A node's color is its own, or the nearest ancestor's that has one.
            let own = if child.color.is_empty() { inherited } else { child.color.as_str() };
            out.push(SunburstArc { id: trail.join(" / "), path: here.clone(), name: child.name.clone(), value: child.total(), depth: here.len(), from: at, to: at + span, branch, color: own.to_string(), has_children: !child.children.is_empty() });
            walk(child, &here, &trail, at, at + span, branch, own, out);
            at += span;
        }
    }
    let mut out = Vec::new();
    walk(root, &[], &[], 0.0, 1.0, 0, "", &mut out);
    out
}

#[derive(Clone, PartialEq, Debug)]
struct SegmentStyle {
    index: usize,
    color: Option<String>,
    fill: Option<String>,
    fill_opacity: Option<f64>,
}

#[derive(Clone, Copy)]
struct Sunburst {
    data: Signal<TreeNode>,
    arcs: Memo<Vec<SunburstArc>>,
    focus: RwSignal<String>,
    styles: RwSignal<Vec<SegmentStyle>>,
    hover_pop: f64,
    padding: f64,
    center: RwSignal<bool>,
    labels: RwSignal<Option<f64>>,
}

impl Sunburst {
    /// The focused arc, if the rings are zoomed into one.
    fn focused(&self) -> Option<SunburstArc> {
        let id = self.focus.get();
        self.arcs.with(|arcs| arcs.iter().find(|arc| arc.id == id).cloned())
    }
    /// The center, the hole's radius and the width of one ring.
    fn layout(&self, frame: Frame) -> (f64, f64, f64, f64) {
        let (width, height) = frame.size();
        let outer = (width.min(height) / 2.0 - self.padding - self.hover_pop).max(10.0);
        let base = self.focused().map_or(0, |arc| arc.depth);
        let levels = self.arcs.with(|arcs| arcs.iter().map(|arc| arc.depth).max().unwrap_or(1)).saturating_sub(base).max(1);
        let hole = (outer * 0.22).max(18.0);
        (width / 2.0, height / 2.0, hole, (outer - hole) / levels as f64)
    }
    /// Zooms out one level.
    fn up(&self) {
        let parent = self.focused().map(|arc| arc.id.rsplit_once(" / ").map_or(String::new(), |(parent, _)| parent.to_string()));
        self.focus.set(parent.unwrap_or_default());
    }
}

/// The root of a sunburst chart: it lays the tree out as rings and handles
/// hover and zoom.
#[component]
pub fn SunburstChart(
    /// One tree. Each node has a name and either a value or children.
    #[prop(into)]
    data: Signal<TreeNode>,
    /// The id of the branch zoomed into, to hold in your own state: its
    /// names from the root's children joined with " / ". Empty is the top.
    #[prop(optional)]
    focus_id: Option<RwSignal<String>>,
    #[prop(optional)] on_focus_change: Option<Callback<String>>,
    /// The hovered arc, as its index in `build_arcs`.
    #[prop(optional)]
    hovered_index: Option<RwSignal<Option<usize>>>,
    #[prop(optional)] on_hover_change: Option<Callback<Option<usize>>>,
    /// How far a hovered arc and the ones on its path grow outward, in pixels.
    #[prop(default = 8.0)]
    hover_pop: f64,
    #[prop(default = 6.0)] padding: f64,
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
    let focus = focus_id.unwrap_or_else(|| RwSignal::new(String::new()));
    if let Some(changed) = on_focus_change {
        Effect::new(move |_| changed.run(focus.get()));
    }
    let sunburst = Sunburst { data, arcs: Memo::new(move |_| data.with(build_arcs)), focus, styles: RwSignal::new(Vec::new()), hover_pop, padding, center: RwSignal::new(false), labels: RwSignal::new(None) };
    provide_context(sunburst);
    // Escape zooms back out a level.
    let escape = window_event_listener(leptos::ev::keydown, move |ev| {
        if ev.key() == "Escape" && !sunburst.focus.get_untracked().is_empty() {
            sunburst.up();
        }
    });
    on_cleanup(move || escape.remove());
    view! {
        <ChartFrame
            status=status
            loading_label=loading_label
            animation_duration=animation_duration
            aspect_ratio=aspect_ratio
            class=class
            style=style
            aria_label=if aria_label.is_empty() { "Sunburst chart".to_string() } else { aria_label }
            aria_description=aria_description
            hover_index=hovered_index
            on_hover_change=on_hover_change
        >
            {children.map(|children| children())}
            <SunburstRings />
        </ChartFrame>
    }
    })
}

#[component]
fn SunburstRings() -> impl IntoView {
    let frame = use_frame();
    let sun = expect_context::<Sunburst>();
    view! {
        <g data-slot="sunburst-rings" class="chart-fade">
            {move || {
                let (width, height) = frame.size();
                if frame.loading() {
                    return skeleton(Skeleton::Ring, width, height);
                }
                let (cx, cy, hole, ring) = sun.layout(frame);
                let (arcs, styles, focused) = (sun.arcs.get(), sun.styles.get(), sun.focused());
                let (base, start, span, prefix) = focused.as_ref().map_or((0, 0.0, 1.0, String::new()), |arc| (arc.depth, arc.from, (arc.to - arc.from).max(1e-9), format!("{} / ", arc.id)));
                let whole = sun.data.with(TreeNode::total).max(1e-9);
                let ids: Vec<String> = arcs.iter().map(|arc| arc.id.clone()).collect();
                let ids = StoredValue::new(ids);
                // An arc lights with the hovered one when it is on the hovered arc's path, or under it.
                let related = move |i: usize| match frame.hover.get() {
                    None => true,
                    Some(hovered) => ids.with_value(|ids| match (ids.get(i), ids.get(hovered)) {
                        (Some(mine), Some(theirs)) => mine == theirs || theirs.starts_with(&format!("{mine} / ")) || mine.starts_with(&format!("{theirs} / ")),
                        _ => false,
                    }),
                };
                let on_path = move |i: usize| frame.hover.get().is_some_and(|hovered| ids.with_value(|ids| matches!((ids.get(i), ids.get(hovered)), (Some(mine), Some(theirs)) if mine == theirs || theirs.starts_with(&format!("{mine} / ")))));
                let shapes = arcs
                    .iter()
                    .enumerate()
                    .filter(|(_, arc)| arc.depth > base && (focused.is_none() || arc.id.starts_with(&prefix)))
                    .map(|(i, arc)| {
                        let (from, to) = ((arc.from - start) / span * TAU, (arc.to - start) / span * TAU);
                        let level = (arc.depth - base - 1) as f64;
                        let (inner, outer) = (hole + ring * level + 1.0, hole + ring * (level + 1.0));
                        let style = styles.iter().find(|style| style.index == i);
                        let color = style.and_then(|style| style.color.clone()).unwrap_or_else(|| if arc.color.is_empty() { palette(arc.branch) } else { arc.color.clone() });
                        let fill = style.and_then(|style| style.fill.clone()).unwrap_or_else(|| color.clone());
                        // Deeper rings are the same color, fainter.
                        let opacity = style.and_then(|style| style.fill_opacity).unwrap_or(if fill.starts_with("url(") { 1.0 } else { 1.0 / (1.0 + (arc.depth as f64 - 1.0) * 0.45) });
                        let gap = (0.008 / (level + 1.0)).min((to - from) / 4.0);
                        let (rest, popped) = (arc_slice(cx, cy, inner, outer, from + gap, to - gap), arc_slice(cx, cy, inner, outer + sun.hover_pop, from + gap, to - gap));
                        let rows = vec![TooltipRow { color: color.clone(), label: "Value".to_string(), value: format_number(arc.value) }, TooltipRow { color: "transparent".to_string(), label: "Share".to_string(), value: format!("{:.1}%", arc.value / whole * 100.0) }];
                        let (title, id, zooms) = (arc.id.clone(), arc.id.clone(), arc.has_children);
                        let text = sun.labels.get().filter(|_| (to - from) * (inner + outer) / 2.0 > 34.0 && ring > 18.0).map(|size| {
                            let (x, y) = polar(cx, cy, (inner + outer) / 2.0, (from + to) / 2.0);
                            let room = (((to - from) * (inner + outer) / 2.0) / (size * 0.58)) as usize;
                            let name: String = if arc.name.chars().count() > room { arc.name.chars().take(room.saturating_sub(1)).chain(std::iter::once('…')).collect() } else { arc.name.clone() };
                            view! { <text x=x y=y + size * 0.35 text-anchor="middle" font-size=size class="pointer-events-none fill-background font-medium">{name}</text> }
                        });
                        view! {
                            <g opacity=move || if related(i) { 1.0 } else { 0.25 }>
                                <path
                                    d=move || if on_path(i) { popped.clone() } else { rest.clone() }
                                    fill=fill
                                    fill-opacity=opacity
                                    class=if zooms { "cursor-zoom-in" } else { "" }
                                    on:pointermove=move |ev| frame.show(&ev, i, title.clone(), rows.clone())
                                    on:click=move |_| {
                                        if zooms {
                                            sun.focus.set(id.clone());
                                        }
                                    }
                                />
                                {text}
                            </g>
                        }
                    })
                    .collect_view();
                let disc = sun.center.get().then(|| {
                    let zoomed = focused.is_some();
                    view! {
                        <circle
                            cx=cx
                            cy=cy
                            r=hole - 3.0
                            fill="var(--muted)"
                            fill-opacity=if zoomed { 0.9 } else { 0.4 }
                            stroke="var(--border)"
                            class=if zoomed { "cursor-zoom-out" } else { "" }
                            on:click=move |_| sun.up()
                        />
                        {zoomed.then(|| view! { <path d=format!("M{},{}l-5,5l5,5M{},{}h11", cx + 1.0, cy - 5.0, cx - 4.0, cy) fill="none" stroke="var(--foreground)" stroke-width="1.5" stroke-linecap="round" class="pointer-events-none" /> })}
                    }
                });
                view! { {shapes} {disc} }.into_any()
            }}
        </g>
    }
}

/// Changes one arc, by its index in `build_arcs`: its color, a pattern or
/// gradient fill, or its opacity.
#[component]
pub fn SunburstSegment(index: usize, #[prop(optional, into)] color: Option<String>, #[prop(optional, into)] fill: Option<String>, #[prop(optional)] fill_opacity: Option<f64>) -> impl IntoView {
    let sun = expect_context::<Sunburst>();
    sun.styles.update(|all| all.push(SegmentStyle { index, color, fill, fill_opacity }));
}

/// The disc in the middle that zooms back out a level.
#[component]
pub fn SunburstCenter() -> impl IntoView {
    let sun = expect_context::<Sunburst>();
    sun.center.set(true);
}

/// The names on the arcs that have room for one.
#[component]
pub fn SunburstLabels(#[prop(default = 11.0)] font_size: f64) -> impl IntoView {
    let sun = expect_context::<Sunburst>();
    sun.labels.set(Some(font_size));
}

/// The path to the branch zoomed into, as buttons that zoom back out to
/// each level. Place it inside the chart; it is drawn over its top left corner.
#[component]
pub fn SunburstBreadcrumb(
    /// What the top level is called.
    #[prop(default = "All")]
    root_label: &'static str,
) -> impl IntoView {
    let frame = use_frame();
    let sun = expect_context::<Sunburst>();
    frame.overlay(move || {
        view! {
            <nav data-slot="sunburst-breadcrumb" aria-label="Zoom" class="pointer-events-auto absolute left-0 top-0 flex flex-wrap items-center gap-1 text-[11px]">
                {move || {
                    let focus = sun.focus.get();
                    let names: Vec<String> = if focus.is_empty() { Vec::new() } else { focus.split(" / ").map(str::to_string).collect() };
                    let crumb = |label: String, to: String, last: bool| {
                        view! {
                            <button type="button" class=if last { "font-medium text-foreground" } else { "text-muted-foreground hover:text-foreground" } on:click=move |_| sun.focus.set(to.clone())>
                                {label}
                            </button>
                        }
                    };
                    let mut crumbs = vec![crumb(root_label.to_string(), String::new(), names.is_empty()).into_any()];
                    for end in 1..=names.len() {
                        crumbs.push(view! { <span class="text-muted-foreground">"/"</span> }.into_any());
                        crumbs.push(crumb(names[end - 1].clone(), names[..end].join(" / "), end == names.len()).into_any());
                    }
                    crumbs
                }}
            </nav>
        }
        .into_any()
    });
}

/// A line of help under the rings, gone once the reader has zoomed.
#[component]
pub fn SunburstHint(#[prop(default = "Click a segment to zoom in")] text: &'static str) -> impl IntoView {
    let frame = use_frame();
    let sun = expect_context::<Sunburst>();
    frame.overlay(move || {
        view! {
            <Show when=move || sun.focus.get().is_empty() && !frame.loading()>
                <p data-slot="sunburst-hint" class="absolute inset-x-0 bottom-0 text-center text-[11px] text-muted-foreground">{text}</p>
            </Show>
        }
        .into_any()
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn arcs_share_the_circle_by_value_and_children_stay_inside_their_parent() {
        let root = TreeNode::branch("Budget", vec![TreeNode::branch("Engineering", vec![TreeNode::leaf("Web", 30.0), TreeNode::leaf("Mobile", 10.0)]), TreeNode::leaf("Sales", 60.0)]);
        let arcs = build_arcs(&root);
        assert_eq!(arcs.len(), 4);
        assert_eq!(arcs[0].id, "Engineering");
        assert!((arcs[0].to - 0.4).abs() < 1e-9);
        assert_eq!(arcs[1].id, "Engineering / Web");
        assert!((arcs[1].to - 0.3).abs() < 1e-9 && arcs[1].depth == 2 && arcs[1].branch == 0);
        assert_eq!((arcs[3].from, arcs[3].to), (0.4, 1.0));
    }
}
