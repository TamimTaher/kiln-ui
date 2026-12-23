//! Panels that trade space when people drag the handle between them or
//! press an arrow key: a file tree beside an editor, a query over its
//! results. Sizes are percentages of the group.

use super::class::merge;
use leptos::ev;
use leptos::html::Div;
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;

#[derive(Clone, Copy, Default, PartialEq)]
pub enum ResizableOrientation {
    /// Panels side by side.
    #[default]
    Horizontal,
    /// Panels stacked.
    Vertical,
}

/// A panel's limits, in percent of the group.
#[derive(Clone, Copy)]
struct Limits {
    min: f64,
    max: f64,
    collapsible: bool,
}

#[derive(Clone, Copy)]
struct Group {
    vertical: bool,
    sizes: RwSignal<Vec<f64>>,
    limits: StoredValue<Vec<Limits>>,
    /// The size each collapsed panel had before, to expand back to.
    restore: StoredValue<Vec<f64>>,
    node: NodeRef<Div>,
}

impl Group {
    fn limit(&self, i: usize) -> Limits {
        self.limits.with_value(|l| l[i])
    }

    /// Moves the boundary after panel `i` by `delta` percent: panel `i`
    /// grows, panel `i + 1` shrinks, both kept inside their limits. A
    /// collapsible panel dragged under half its minimum snaps shut.
    fn shift(&self, i: usize, delta: f64) {
        let (a, b) = (self.limit(i), self.limit(i + 1));
        self.sizes.update(|sizes| {
            let total = sizes[i] + sizes[i + 1];
            let mut next = sizes[i] + delta;
            if a.collapsible && next < a.min {
                next = if next < a.min / 2.0 { 0.0 } else { a.min };
            } else {
                next = next.clamp(a.min, a.max);
            }
            let other = total - next;
            if other < b.min || other > b.max {
                next = total - other.clamp(b.min, b.max);
            }
            sizes[i] = next;
            sizes[i + 1] = total - next;
        });
    }

    fn set(&self, i: usize, size: f64) {
        let now = self.sizes.with_untracked(|s| s[i]);
        let neighbor = if i + 1 < self.sizes.with_untracked(Vec::len) { i } else { i - 1 };
        let delta = if neighbor == i { size - now } else { now - size };
        // Moving the shared boundary keeps the other panels as they are.
        self.sizes.update(|sizes| {
            sizes[i] = size;
            if neighbor == i {
                sizes[i + 1] -= delta;
            } else {
                sizes[i - 1] += delta;
            }
        });
    }

    fn collapse(&self, i: usize) {
        let now = self.sizes.with_untracked(|s| s[i]);
        if now > 0.0 && self.limit(i).collapsible {
            self.restore.update_value(|r| r[i] = now);
            self.set(i, 0.0);
        }
    }

    fn expand(&self, i: usize) {
        if self.sizes.with_untracked(|s| s[i]) == 0.0 {
            let back = self.restore.with_value(|r| r[i]).max(self.limit(i).min);
            self.set(i, back);
        }
    }
}

/// A group of panels with handles between them. Give a vertical group a
/// height, since it divides whatever height its container gives it.
#[component]
pub fn Resizable(
    #[prop(optional)] orientation: ResizableOrientation,
    #[prop(optional, into)] class: String,
    children: Children,
) -> impl IntoView {
    let vertical = orientation == ResizableOrientation::Vertical;
    let group = Group {
        vertical,
        sizes: RwSignal::new(Vec::new()),
        limits: StoredValue::new(Vec::new()),
        restore: StoredValue::new(Vec::new()),
        node: NodeRef::new(),
    };
    provide_context(group);
    view! {
        <div
            node_ref=group.node
            data-slot="resizable"
            data-orientation=if vertical { "vertical" } else { "horizontal" }
            class=merge(if vertical { "flex h-full w-full flex-col overflow-hidden" } else { "flex h-full w-full overflow-hidden" }, &class)
        >
            {children()}
        </div>
    }
}

/// Lets a page collapse or expand a panel, and read whether it's collapsed.
#[derive(Clone, Copy)]
pub struct PanelHandle(RwSignal<Option<(Group, usize)>>);

impl Default for PanelHandle {
    fn default() -> Self {
        Self::new()
    }
}

impl PanelHandle {
    pub fn new() -> Self {
        Self(RwSignal::new(None))
    }

    pub fn collapse(self) {
        if let Some((group, i)) = self.0.get_untracked() {
            group.collapse(i);
        }
    }

    pub fn expand(self) {
        if let Some((group, i)) = self.0.get_untracked() {
            group.expand(i);
        }
    }

    /// Reactive: true while the panel is shut.
    pub fn is_collapsed(self) -> bool {
        self.0.get().is_some_and(|(group, i)| group.sizes.with(|s| s.get(i).copied() == Some(0.0)))
    }
}

/// One panel. Sizes are percentages of the group. A collapsed panel goes
/// inert, so Tab skips what's hidden in it.
#[component]
pub fn ResizablePanel(
    /// Its starting share of the group, in percent.
    #[prop(optional)]
    default_size: Option<f64>,
    #[prop(default = 0.0)] min_size: f64,
    #[prop(default = 100.0)] max_size: f64,
    /// Snaps shut when dragged under half of `min_size`.
    #[prop(optional)]
    collapsible: bool,
    #[prop(optional)] handle: Option<PanelHandle>,
    #[prop(optional, into)] class: String,
    children: Children,
) -> impl IntoView {
    let group = expect_context::<Group>();
    let index = group.sizes.with_untracked(Vec::len);
    // A panel with no size shares what the others leave, settled below.
    group.sizes.update_untracked(|s| s.push(default_size.unwrap_or(f64::NAN)));
    group.limits.update_value(|l| l.push(Limits { min: min_size, max: max_size, collapsible }));
    group.restore.update_value(|r| r.push(default_size.unwrap_or(min_size)));
    Effect::new(move |_| {
        // Once every panel has registered, unsized ones split the rest.
        group.sizes.update(|sizes| {
            let missing = sizes.iter().filter(|s| s.is_nan()).count();
            if missing > 0 {
                let rest = 100.0 - sizes.iter().filter(|s| !s.is_nan()).sum::<f64>();
                for s in sizes.iter_mut().filter(|s| s.is_nan()) {
                    *s = rest / missing as f64;
                }
            }
        });
    });
    if let Some(handle) = handle {
        handle.0.set(Some((group, index)));
    }
    let size = move || group.sizes.with(|s| s.get(index).copied().unwrap_or(0.0));
    view! {
        <div
            data-slot="resizable-panel"
            data-collapsed=move || (size() == 0.0).then_some("")
            inert=move || size() == 0.0
            class=class
            style=move || format!("flex:{} 1 0px;overflow:hidden", size())
        >
            {children()}
        </div>
    }
}

/// The handle between two panels: a focusable separator. Name it with
/// `label` where a layout has more than one, such as Resize file tree.
#[component]
pub fn ResizableResizeTrigger(
    /// Draws a small grip on the line.
    #[prop(optional)]
    with_handle: bool,
    #[prop(into, default = "Resize".to_string())] label: String,
    #[prop(optional, into)] class: String,
) -> impl IntoView {
    let group = expect_context::<Group>();
    // It sits after the panels registered so far.
    let i = group.sizes.with_untracked(Vec::len).saturating_sub(1);
    let node = NodeRef::<Div>::new();
    let dragging = StoredValue::new(None::<(f64, f64)>);
    let rtl = move || {
        let dir = node.get_untracked().and_then(|el| el.closest("[dir]").ok().flatten()).and_then(|el| el.get_attribute("dir"));
        dir.as_deref() == Some("rtl")
    };
    // Screen direction: +1 moves the boundary right or down.
    let along = move |px: f64| {
        let sign = if !group.vertical && rtl() { -1.0 } else { 1.0 };
        let total = group.node.get_untracked().map_or(1.0, |g| {
            let r = g.get_bounding_client_rect();
            if group.vertical { r.height() } else { r.width() }
        });
        sign * px / total * 100.0
    };
    let down = move |ev: ev::PointerEvent| {
        ev.prevent_default();
        if let Some(el) = node.get_untracked() {
            let _ = el.set_pointer_capture(ev.pointer_id());
            let _ = el.focus();
        }
        let start = if group.vertical { ev.client_y() } else { ev.client_x() } as f64;
        dragging.set_value(Some((start, 0.0)));
    };
    let drag = move |ev: ev::PointerEvent| {
        if let Some((start, moved)) = dragging.get_value() {
            let at = if group.vertical { ev.client_y() } else { ev.client_x() } as f64;
            let total = along(at - start);
            group.shift(i, total - moved);
            dragging.set_value(Some((start, total)));
        }
    };
    let up = move |_| dragging.set_value(None);
    let key = move |ev: ev::KeyboardEvent| {
        let rtl = !group.vertical && rtl();
        // Keys move the boundary the way they point on screen.
        let step = |towards_end: bool| if towards_end != rtl { 5.0 } else { -5.0 };
        match (ev.key().as_str(), group.vertical) {
            ("ArrowRight", false) | ("ArrowDown", true) => group.shift(i, step(true)),
            ("ArrowLeft", false) | ("ArrowUp", true) => group.shift(i, step(false)),
            ("Home", _) => group.shift(i, if rtl { 100.0 } else { -100.0 }),
            ("End", _) => group.shift(i, if rtl { -100.0 } else { 100.0 }),
            ("Enter", _) => {
                if group.sizes.with_untracked(|s| s[i]) == 0.0 {
                    group.expand(i)
                } else {
                    group.collapse(i)
                }
            }
            ("F6", _) => {
                // The next handle in this group, or the previous with Shift.
                let Some(group_el) = group.node.get_untracked() else { return };
                let handles: Vec<web_sys::HtmlElement> = (0..group_el.children().length())
                    .filter_map(|n| group_el.children().item(n))
                    .filter(|el| el.get_attribute("data-slot").as_deref() == Some("resizable-resize-trigger"))
                    .filter_map(|el| el.dyn_into().ok())
                    .collect();
                let me = handles.iter().position(|h| node.get_untracked().is_some_and(|n| h == n.unchecked_ref::<web_sys::HtmlElement>()));
                if let Some(me) = me {
                    let next = if ev.shift_key() { (me + handles.len() - 1) % handles.len() } else { (me + 1) % handles.len() };
                    let _ = handles[next].focus();
                }
            }
            _ => return,
        }
        ev.prevent_default();
    };
    let limits = move || group.limits.with_value(|l| l.get(i).copied());
    view! {
        <div
            node_ref=node
            role="separator"
            tabindex="0"
            aria-label=label
            aria-orientation=if group.vertical { "horizontal" } else { "vertical" }
            aria-valuenow=move || group.sizes.with(|s| s.get(i).map(|v| v.round()))
            aria-valuemin=move || limits().map(|l| l.min)
            aria-valuemax=move || limits().map(|l| l.max)
            data-slot="resizable-resize-trigger"
            class=merge(
                "relative flex w-px touch-none select-none items-center justify-center bg-border ring-offset-background after:absolute after:inset-y-0 after:inset-s-1/2 after:w-1 after:-translate-x-1/2 focus-visible:outline-hidden focus-visible:ring-1 focus-visible:ring-ring focus-visible:ring-offset-1 aria-[orientation=horizontal]:h-px aria-[orientation=horizontal]:w-full aria-[orientation=horizontal]:after:inset-s-0 aria-[orientation=horizontal]:after:h-1 aria-[orientation=horizontal]:after:w-full aria-[orientation=horizontal]:after:translate-x-0 aria-[orientation=horizontal]:after:-translate-y-1/2 [&[aria-orientation=horizontal]>div]:rotate-90",
                &class,
            )
            style=if group.vertical { "cursor:row-resize" } else { "cursor:col-resize" }
            on:pointerdown=down
            on:pointermove=drag
            on:pointerup=up
            on:pointercancel=up
            on:keydown=key
        >
            {with_handle.then(|| view! {
                <div class="z-10 flex h-4 w-3 items-center justify-center rounded-[4px] border bg-border">
                    <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true" class="size-2.5">
                        <path d="M9 12h.01M9 5h.01M9 19h.01M15 12h.01M15 5h.01M15 19h.01" />
                    </svg>
                </div>
            })}
        </div>
    }
}
