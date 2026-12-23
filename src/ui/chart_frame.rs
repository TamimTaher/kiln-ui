//! The frame of every chart that isn't cartesian: pies, gauges, funnels,
//! diagrams and maps. It measures its box, holds the rows, shows the panel
//! a hovered shape asks for, and shares one hovered index with a legend.

// The docs site doesn't use every part of the kit.
#![allow(dead_code)]

use super::charts::{chart_style, next_id, tooltip_panel, Row, Status, TooltipRow, PANEL};
use super::class::merge;
use leptos::children::ViewFn;
use leptos::html::Div;
use leptos::prelude::*;
use leptos::wasm_bindgen::{closure::Closure, JsCast};
use std::sync::Arc;

/// What the panel shows, and where: a point in the chart's box.
#[derive(Clone, PartialEq, Debug)]
pub struct Tip {
    pub x: f64,
    pub y: f64,
    pub title: String,
    pub rows: Vec<TooltipRow>,
}

/// The frame, as the shapes inside it see it.
#[derive(Clone, Copy)]
pub struct Frame {
    pub id: usize,
    rows: Memo<Arc<Vec<Row>>>,
    size: RwSignal<(f64, f64)>,
    root: NodeRef<Div>,
    overlays: RwSignal<Vec<(usize, ViewFn)>>,
    /// The panel to show, if any.
    pub tip: RwSignal<Option<Tip>>,
    /// The hovered item: a slice, a series, a stage. A legend shares it.
    pub hover: RwSignal<Option<usize>>,
    /// Whether a `ChartTooltip` inside the chart asked for the panel.
    pub tooltip: RwSignal<bool>,
    pub status: Signal<Status>,
}

/// The frame this part sits in.
pub fn use_frame() -> Frame {
    expect_context::<Frame>()
}

impl Frame {
    pub fn rows(&self) -> Arc<Vec<Row>> {
        self.rows.get()
    }
    /// The chart's width and height.
    pub fn size(&self) -> (f64, f64) {
        self.size.get()
    }
    pub fn loading(&self) -> bool {
        self.status.get() == Status::Loading
    }
    /// A pointer event's place in the chart's box.
    pub fn place(&self, ev: &leptos::ev::PointerEvent) -> (f64, f64) {
        self.root.get_untracked().map(|el| el.get_bounding_client_rect()).map_or((0.0, 0.0), |rect| (ev.client_x() as f64 - rect.left(), ev.client_y() as f64 - rect.top()))
    }
    /// Shows the panel at a pointer event and marks item `index` hovered.
    pub fn show(&self, ev: &leptos::ev::PointerEvent, index: usize, title: impl Into<String>, rows: Vec<TooltipRow>) {
        let (x, y) = self.place(ev);
        self.tip.set(Some(Tip { x, y, title: title.into(), rows }));
        if self.hover.get_untracked() != Some(index) {
            self.hover.set(Some(index));
        }
    }
    /// Hides the panel and clears the hovered item.
    pub fn hide(&self) {
        self.tip.set(None);
        self.hover.set(None);
    }
    /// The opacity of item `index` while another one is hovered.
    pub fn dim(&self, index: usize, faded: f64) -> f64 {
        if self.hover.get().is_some_and(|hovered| hovered != index) { faded } else { 1.0 }
    }
    /// Puts HTML over the chart: a center label, a badge.
    pub fn overlay(&self, view: impl Into<ViewFn>) {
        let (overlays, id) = (self.overlays, next_id());
        overlays.update(|all| all.push((id, view.into())));
        on_cleanup(move || {
            overlays.try_update(|all| all.retain(|(owner, _)| *owner != id));
        });
    }
}

/// The hovered index a `ChartLegendHoverProvider` shares between a chart
/// and a legend.
#[derive(Clone, Copy)]
pub struct LegendHover(pub RwSignal<Option<usize>>);

/// Gives the charts and legends inside it one hovered index: hovering a
/// legend row lights that item in the chart, and the other way round.
#[component]
pub fn ChartLegendHoverProvider(
    /// The shared index, to read or set it yourself.
    #[prop(optional)]
    hover: Option<RwSignal<Option<usize>>>,
    children: Children,
) -> impl IntoView {
    super::charts::isolated(move || {
    provide_context(LegendHover(hover.unwrap_or_else(|| RwSignal::new(None))));
    children()
    })
}

/// A list of names with their colors, beside or under a chart.
#[component]
pub fn ChartLegend(
    /// Each row's label and color, in the chart's order.
    items: Vec<(String, String)>,
    /// A value to print after each label.
    #[prop(optional)]
    values: Vec<String>,
    /// An icon in place of the color swatch, by legend item index.
    #[prop(optional)]
    icon: Option<Callback<usize, AnyView>>,
    /// One row per line instead of a wrapping row.
    #[prop(optional)]
    vertical: bool,
    #[prop(optional, into)] class: String,
) -> impl IntoView {
    let hover = use_context::<LegendHover>().map(|shared| shared.0);
    view! {
        <ul data-slot="chart-legend" class=merge(if vertical { "flex flex-col gap-1.5 text-sm" } else { "flex flex-wrap justify-center gap-x-4 gap-y-1.5 text-sm" }, &class)>
            {items
                .into_iter()
                .enumerate()
                .map(|(i, (label, color))| {
                    let value = values.get(i).cloned();
                    view! {
                        <li
                            class="flex cursor-default items-center gap-2 transition-opacity"
                            style:opacity=move || if hover.and_then(|hover| hover.get()).is_some_and(|hovered| hovered != i) { "0.4" } else { "1" }
                            on:pointerenter=move |_| {
                                if let Some(hover) = hover {
                                    hover.set(Some(i));
                                }
                            }
                            on:pointerleave=move |_| {
                                if let Some(hover) = hover {
                                    hover.set(None);
                                }
                            }
                        >
                            {if let Some(icon) = icon {
                                view! { <span aria-hidden="true" class="size-4 shrink-0" style:color=color>{icon.run(i)}</span> }.into_any()
                            } else {
                                view! { <span aria-hidden="true" class="size-2.5 shrink-0 rounded-[3px]" style=format!("background:{color}")></span> }.into_any()
                            }}
                            <span class="text-muted-foreground">{label}</span>
                            {value.map(|value| view! { <span class="ml-auto pl-3 font-medium tabular-nums">{value}</span> })}
                        </li>
                    }
                })
                .collect_view()}
        </ul>
    }
}

/// The root of a chart that isn't cartesian. `PieChart`, `FunnelChart`,
/// `SankeyChart` and the rest are this component under their own names.
#[component]
pub fn ChartFrame(
    /// The rows, for the charts that read rows.
    #[prop(default = Signal::stored(Vec::new()), into)]
    data: Signal<Vec<Row>>,
    /// `Status::Loading` turns the shapes into a skeleton.
    #[prop(default = Signal::stored(Status::Ready), into)]
    status: Signal<Status>,
    /// How long the entrance takes, in milliseconds; 0 skips it.
    #[prop(default = 900.0)]
    animation_duration: f64,
    /// The chart's shape, unless `style` gives it a height.
    #[prop(default = "2 / 1")]
    aspect_ratio: &'static str,
    #[prop(optional, into)] class: String,
    #[prop(optional, into)] style: String,
    /// A line of text over the loading skeleton.
    #[prop(optional, into)]
    loading_label: String,
    #[prop(optional, into)] aria_label: String,
    #[prop(optional, into)] aria_description: String,
    /// The hovered item, to read or to set from outside.
    #[prop(optional_no_strip, into)]
    hover_index: Option<RwSignal<Option<usize>>>,
    #[prop(optional_no_strip, into)] on_hover_change: Option<Callback<Option<usize>>>,
    children: Children,
) -> impl IntoView {
    super::charts::isolated(move || {
    let id = next_id();
    chart_style();
    let rows = Memo::new(move |_| {
        let mut rows = data.get();
        rows.iter_mut().enumerate().for_each(|(i, row)| {
            if row.x.is_nan() {
                row.x = i as f64;
            }
        });
        Arc::new(rows)
    });
    let size = RwSignal::new((640.0, 320.0));
    let root = NodeRef::<Div>::new();
    let hover = hover_index.or_else(|| use_context::<LegendHover>().map(|shared| shared.0)).unwrap_or_else(|| RwSignal::new(None));
    if let Some(changed) = on_hover_change {
        Effect::new(move |_| changed.run(hover.get()));
    }
    let frame = Frame { id, rows, size, root, overlays: RwSignal::new(Vec::new()), tip: RwSignal::new(None), hover, tooltip: RwSignal::new(false), status };
    provide_context(frame);
    Effect::new(move |_| {
        let Some(el) = root.get() else { return };
        let measure = {
            let el = el.clone();
            move || {
                // The layout size, not the drawn one: under a CSS `zoom` or a transform the two differ.
                let (width, height) = (f64::from(el.client_width()), f64::from(el.client_height()));
                if width > 0.0 {
                    let _ = size.try_set((width, height));
                }
            }
        };
        measure();
        let callback = Closure::<dyn Fn()>::new(measure);
        if let Ok(observer) = web_sys::ResizeObserver::new(callback.as_ref().unchecked_ref()) {
            observer.observe(&el);
            let observer = StoredValue::new_local(observer);
            on_cleanup(move || observer.with_value(|o| o.disconnect()));
        }
        callback.forget();
    });
    let label = if aria_label.is_empty() { "Chart".to_string() } else { aria_label };
    let sized = style.contains("height");
    view! {
        <div
            node_ref=root
            data-slot="chart"
            data-status=move || if status.get() == Status::Loading { "loading" } else { "ready" }
            role="img"
            aria-label=label
            aria-description=(!aria_description.is_empty()).then_some(aria_description)
            class=merge("relative w-full select-none text-xs", &class)
            style=format!("{}--chart-duration:{animation_duration}ms;{style}", if sized { String::new() } else { format!("aspect-ratio:{aspect_ratio};") })
            on:pointerleave=move |_| frame.hide()
        >
            <svg class="absolute inset-0 size-full overflow-visible" aria-hidden="true">{children()}</svg>
            <div class="pointer-events-none absolute inset-0">
                {move || frame.overlays.get().into_iter().map(|(_, view)| view.run()).collect_view()}
                {move || {
                    let tip = frame.tip.get().filter(|_| frame.tooltip.get() && !frame.loading())?;
                    let flip = tip.x > frame.size.get().0 * 0.6;
                    Some(
                        view! {
                            <div
                                data-slot="chart-tooltip"
                                class=PANEL
                                style=format!("left:{:.1}px;top:{:.1}px;transform:{}", tip.x, tip.y, if flip { "translate(calc(-100% - 14px), -50%)" } else { "translate(14px, -50%)" })
                            >
                                {tooltip_panel(tip.title, tip.rows)}
                            </div>
                        },
                    )
                }}
            </div>
            {(!loading_label.is_empty())
                .then(|| {
                    view! {
                        <Show when=move || status.get() == Status::Loading>
                            <p class="pointer-events-none absolute inset-0 flex items-center justify-center text-sm text-muted-foreground">{loading_label.clone()}</p>
                        </Show>
                    }
                })}
        </div>
    }
    })
}

/// The shapes a loading chart pulses in place of its marks.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Skeleton {
    Circle,
    Ring,
    Bars,
    Rows,
    Blocks,
}

/// A loading chart's skeleton, sized to its box.
pub fn skeleton(kind: Skeleton, width: f64, height: f64) -> AnyView {
    let ink = "var(--muted-foreground)";
    let radius = (width.min(height) / 2.0 - 12.0).max(8.0);
    let (cx, cy) = (width / 2.0, height / 2.0);
    match kind {
        Skeleton::Circle => view! { <circle class="chart-pulse" cx=cx cy=cy r=radius fill=ink fill-opacity="0.3" /> }.into_any(),
        Skeleton::Ring => view! { <circle class="chart-pulse" cx=cx cy=cy r=radius * 0.82 fill="none" stroke=ink stroke-opacity="0.3" stroke-width=radius * 0.32 /> }.into_any(),
        Skeleton::Bars => view! {
            <g class="chart-pulse">
                {(0..8)
                    .map(|i| {
                        let share = 0.3 + 0.55 * ((i as f64 * 1.9).sin() * 0.5 + 0.5);
                        let slot = width / 8.0;
                        view! { <rect x=slot * i as f64 + slot * 0.2 y=height * (1.0 - share) width=slot * 0.6 height=height * share rx="4" fill=ink fill-opacity="0.3" /> }
                    })
                    .collect_view()}
            </g>
        }
        .into_any(),
        Skeleton::Rows => view! {
            <g class="chart-pulse">
                {(0..6)
                    .map(|i| {
                        let share = 0.35 + 0.6 * ((i as f64 * 2.3).cos() * 0.5 + 0.5);
                        let slot = height / 6.0;
                        view! { <rect x="0" y=slot * i as f64 + slot * 0.2 width=width * share height=slot * 0.6 rx="4" fill=ink fill-opacity="0.3" /> }
                    })
                    .collect_view()}
            </g>
        }
        .into_any(),
        Skeleton::Blocks => view! {
            <g class="chart-pulse">
                {[(0.0, 0.0, 0.56, 0.62), (0.58, 0.0, 0.42, 0.38), (0.58, 0.4, 0.42, 0.6), (0.0, 0.64, 0.3, 0.36), (0.32, 0.64, 0.24, 0.36)]
                    .into_iter()
                    .map(|(x, y, w, h)| view! { <rect x=x * width y=y * height width=(w * width - 4.0).max(1.0) height=(h * height - 4.0).max(1.0) rx="6" fill=ink fill-opacity="0.3" /> })
                    .collect_view()}
            </g>
        }
        .into_any(),
    }
}

// ---------------------------------------------------------------- items and arcs

/// One item of a chart that takes a list rather than rows: a slice, a
/// ring, a stage.
#[derive(Clone, PartialEq, Debug, Default)]
pub struct Datum {
    pub label: String,
    pub value: f64,
    /// What fills the item's track, for a ring.
    pub max: f64,
    /// A color or `url(#id)`. Left empty, the item takes the next theme color.
    pub color: String,
    /// The value as text, when the number alone won't do: "12.4k".
    pub display: String,
}

impl Datum {
    pub fn new(label: impl Into<String>, value: f64) -> Self {
        Self { label: label.into(), value, ..Self::default() }
    }
    pub fn max(mut self, max: f64) -> Self {
        self.max = max;
        self
    }
    pub fn color(mut self, color: impl Into<String>) -> Self {
        self.color = color.into();
        self
    }
    pub fn display(mut self, display: impl Into<String>) -> Self {
        self.display = display.into();
        self
    }
    /// Its own color, or the theme's for its place in the list.
    pub fn paint(&self, index: usize) -> String {
        if self.color.is_empty() { palette(index) } else { self.color.clone() }
    }
}

/// The theme's chart colors in turn.
pub fn palette(index: usize) -> String {
    format!("var(--chart-{})", index % 5 + 1)
}

/// A point on a circle. Angles are radians, clockwise from 12 o'clock.
pub fn polar(cx: f64, cy: f64, radius: f64, angle: f64) -> (f64, f64) {
    (cx + radius * angle.sin(), cy - radius * angle.cos())
}

/// The path of an arc of a circle, to stroke.
pub fn arc_line(cx: f64, cy: f64, radius: f64, from: f64, to: f64) -> String {
    let sweep = (to - from).clamp(-std::f64::consts::TAU + 1e-4, std::f64::consts::TAU - 1e-4);
    let ((x1, y1), (x2, y2)) = (polar(cx, cy, radius, from), polar(cx, cy, radius, from + sweep));
    format!("M{x1:.2},{y1:.2}A{radius:.2},{radius:.2} 0 {} {} {x2:.2},{y2:.2}", u8::from(sweep.abs() > std::f64::consts::PI), u8::from(sweep > 0.0))
}

/// The path of a slice of a ring, to fill: from `inner` to `outer` radius,
/// between two angles. An `inner` of 0 gives a wedge.
pub fn arc_slice(cx: f64, cy: f64, inner: f64, outer: f64, from: f64, to: f64) -> String {
    let sweep = (to - from).clamp(0.0, std::f64::consts::TAU - 1e-4);
    let (to, large) = (from + sweep, u8::from(sweep > std::f64::consts::PI));
    let ((ax, ay), (bx, by)) = (polar(cx, cy, outer, from), polar(cx, cy, outer, to));
    if inner <= 0.01 {
        return format!("M{cx:.2},{cy:.2}L{ax:.2},{ay:.2}A{outer:.2},{outer:.2} 0 {large} 1 {bx:.2},{by:.2}Z");
    }
    let ((dx, dy), (ex, ey)) = (polar(cx, cy, inner, to), polar(cx, cy, inner, from));
    format!("M{ax:.2},{ay:.2}A{outer:.2},{outer:.2} 0 {large} 1 {bx:.2},{by:.2}L{dx:.2},{dy:.2}A{inner:.2},{inner:.2} 0 {large} 0 {ex:.2},{ey:.2}Z")
}

/// The center and radius of the largest arc from `from` to `to` that fits
/// a box, with `pad` pixels kept free around it. A half circle gets the
/// whole width rather than half of it.
pub fn fit_arc(from: f64, to: f64, width: f64, height: f64, pad: f64) -> (f64, f64, f64) {
    use std::f64::consts::{FRAC_PI_2, TAU};
    // The arc's box on a unit circle: its ends, the center, and every quarter point it passes.
    let mut points = vec![(0.0, 0.0), (from.sin(), -from.cos()), (to.sin(), -to.cos())];
    let mut quarter = (from / FRAC_PI_2).ceil() * FRAC_PI_2;
    while quarter <= to.min(from + TAU) {
        points.push((quarter.sin(), -quarter.cos()));
        quarter += FRAC_PI_2;
    }
    let (left, right, top, bottom) = points.iter().fold((0.0f64, 0.0f64, 0.0f64, 0.0f64), |(l, r, t, b), (x, y)| (l.min(*x), r.max(*x), t.min(*y), b.max(*y)));
    let radius = ((width - pad * 2.0) / (right - left).max(1e-6)).min((height - pad * 2.0) / (bottom - top).max(1e-6)).max(1.0);
    (width / 2.0 - (left + right) / 2.0 * radius, height / 2.0 - (top + bottom) / 2.0 * radius, radius)
}

/// A number that glides to `target` over `duration` milliseconds whenever
/// it changes, and jumps there with reduced motion.
pub fn eased(target: Signal<f64>, duration: f64) -> ReadSignal<f64> {
    let shown = RwSignal::new(target.get_untracked());
    let turn = StoredValue::new(0u32);
    fn step(shown: RwSignal<f64>, turn: StoredValue<u32>, mine: u32, from: f64, to: f64, start: f64, duration: f64) {
        if turn.try_get_value() != Some(mine) {
            return;
        }
        let t = ((web_sys::js_sys::Date::now() - start) / duration).clamp(0.0, 1.0);
        if shown.try_set(from + (to - from) * (1.0 - (1.0 - t).powi(3))).is_none() && t < 1.0 {
            request_animation_frame(move || step(shown, turn, mine, from, to, start, duration));
        }
    }
    Effect::new(move |earlier: Option<()>| {
        let to = target.get();
        let mine = turn.get_value() + 1;
        turn.set_value(mine);
        if earlier.is_none() || duration <= 0.0 || super::charts::reduced_motion() {
            shown.set(to);
        } else {
            step(shown, turn, mine, shown.get_untracked(), to, web_sys::js_sys::Date::now(), duration);
        }
    });
    shown.read_only()
}

/// One node of a hierarchy: a leaf with a value, or a branch whose size is
/// what its leaves add up to.
#[derive(Clone, PartialEq, Debug, Default)]
pub struct TreeNode {
    pub name: String,
    pub value: f64,
    /// A color or `url(#id)` for this node and everything under it.
    pub color: String,
    pub children: Vec<TreeNode>,
}

impl TreeNode {
    pub fn leaf(name: impl Into<String>, value: f64) -> Self {
        Self { name: name.into(), value, ..Self::default() }
    }
    pub fn branch(name: impl Into<String>, children: Vec<TreeNode>) -> Self {
        Self { name: name.into(), children, ..Self::default() }
    }
    pub fn color(mut self, color: impl Into<String>) -> Self {
        self.color = color.into();
        self
    }
    /// A leaf's value, or the sum of a branch's leaves.
    pub fn total(&self) -> f64 {
        if self.children.is_empty() { self.value.max(0.0) } else { self.children.iter().map(TreeNode::total).sum() }
    }
    /// The node at a path of child indices from this one.
    pub fn at(&self, path: &[usize]) -> Option<&TreeNode> {
        path.iter().try_fold(self, |node, index| node.children.get(*index))
    }
    /// The names along a path of child indices, this node's first.
    pub fn names(&self, path: &[usize]) -> Vec<String> {
        let mut names = vec![self.name.clone()];
        let mut node = self;
        for index in path {
            let Some(child) = node.children.get(*index) else { break };
            names.push(child.name.clone());
            node = child;
        }
        names
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::f64::consts::{FRAC_PI_2, TAU};

    #[test]
    fn a_half_circle_gets_the_whole_width() {
        // The top half, from 9 o'clock to 3 o'clock, in a box twice as wide as tall.
        let (cx, cy, radius) = fit_arc(-FRAC_PI_2, FRAC_PI_2, 400.0, 200.0, 0.0);
        assert!((radius - 200.0).abs() < 1e-6 && (cx - 200.0).abs() < 1e-6 && (cy - 200.0).abs() < 1e-6, "{cx} {cy} {radius}");
        // A full turn is held by the shorter side.
        let (_, _, radius) = fit_arc(0.0, TAU, 400.0, 200.0, 10.0);
        assert!((radius - 90.0).abs() < 1e-6);
    }

    #[test]
    fn polar_starts_at_twelve_and_runs_clockwise() {
        let (x, y) = polar(0.0, 0.0, 10.0, FRAC_PI_2);
        assert!((x - 10.0).abs() < 1e-9 && y.abs() < 1e-9);
    }
}
