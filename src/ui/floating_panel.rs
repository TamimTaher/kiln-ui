//! A small window over the page that people drag by its header, resize from
//! any edge or corner, and minimize or maximize, while the page under it
//! keeps working.

use super::button::{Button, Size, Variant};
use super::icon::Icon;
use leptos::ev;
use leptos::html;
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use std::sync::atomic::{AtomicUsize, Ordering};

static NEXT_ID: AtomicUsize = AtomicUsize::new(0);

const MINUS: &str = "M5 12h14";
const MAXIMIZE: &str = "M8 3H5a2 2 0 0 0-2 2v3M21 8V5a2 2 0 0 0-2-2h-3M3 16v3a2 2 0 0 0 2 2h3M16 21h3a2 2 0 0 0 2-2v-3";
const MINIMIZE: &str = "M8 3v3a2 2 0 0 1-2 2H3M21 8h-3a2 2 0 0 1-2-2V3M3 16h3a2 2 0 0 1 2 2v3M16 21v-3a2 2 0 0 1 2-2h3";

/// What the panel is showing: its own size, only its header, or the whole
/// boundary.
#[derive(Clone, Copy, Default, PartialEq)]
pub enum Stage {
    #[default]
    Default,
    Minimized,
    Maximized,
}

#[derive(Clone, Copy)]
struct PanelCtx {
    open: RwSignal<bool>,
    /// Top left corner, in viewport pixels. `None` until it first opens.
    position: RwSignal<Option<(f64, f64)>>,
    size: RwSignal<(f64, f64)>,
    stage: RwSignal<Stage>,
    /// Closing puts back what you don't keep: the size it opened at and a
    /// centered spot.
    reset: Option<(f64, f64)>,
    keeps_position: bool,
    min: (f64, f64),
    resizable: bool,
    draggable: bool,
    close_on_escape: bool,
    allow_overflow: bool,
    boundary: Option<NodeRef<html::Div>>,
    id: StoredValue<String>,
}

impl PanelCtx {
    /// The area it stays in and fills when maximized: the boundary element,
    /// or the window.
    fn bounds(self) -> (f64, f64, f64, f64) {
        if let Some(el) = self.boundary.and_then(|b| b.get_untracked()) {
            let r = el.get_bounding_client_rect();
            return (r.x(), r.y(), r.width(), r.height());
        }
        let w = window().inner_width().ok().and_then(|v| v.as_f64()).unwrap_or(0.0);
        let h = window().inner_height().ok().and_then(|v| v.as_f64()).unwrap_or(0.0);
        (0.0, 0.0, w, h)
    }

    /// Keeps the panel inside its bounds unless it may overflow them.
    fn place(self, (x, y): (f64, f64)) -> (f64, f64) {
        if self.allow_overflow {
            return (x, y);
        }
        let (bx, by, bw, bh) = self.bounds();
        let (w, h) = self.size.get_untracked();
        (x.clamp(bx, (bx + bw - w).max(bx)), y.clamp(by, (by + bh - h).max(by)))
    }
}

/// Holds the panel's state. Size and position can be kept by you.
#[component]
pub fn FloatingPanel(
    /// Whether it is open, when you keep that.
    #[prop(optional, into)]
    open: Option<RwSignal<bool>>,
    /// Its top left corner, when you keep that. `None` opens it centered.
    #[prop(optional, into)]
    position: Option<RwSignal<Option<(f64, f64)>>>,
    /// Its width and height, when you keep that.
    #[prop(optional, into)]
    size: Option<RwSignal<(f64, f64)>>,
    /// The size it opens at when you don't keep it.
    #[prop(default = (320.0, 240.0))]
    default_size: (f64, f64),
    /// The smallest a drag on an edge makes it.
    #[prop(default = (160.0, 80.0))]
    min_size: (f64, f64),
    /// The edges and corners resize it, and it can be minimized and maximized.
    #[prop(default = true)]
    resizable: bool,
    /// The header moves it.
    #[prop(default = true)]
    draggable: bool,
    /// Escape closes it.
    #[prop(optional)]
    close_on_escape: bool,
    /// Off, a drag stops at the edges of its bounds.
    #[prop(default = true)]
    allow_overflow: bool,
    /// The element it stays in and fills when maximized, instead of the window.
    #[prop(optional, into)]
    boundary: Option<NodeRef<html::Div>>,
    children: Children,
) -> impl IntoView {
    provide_context(PanelCtx {
        open: open.unwrap_or_else(|| RwSignal::new(false)),
        reset: size.is_none().then_some(default_size),
        keeps_position: position.is_some(),
        position: position.unwrap_or_else(|| RwSignal::new(None)),
        size: size.unwrap_or_else(|| RwSignal::new(default_size)),
        stage: RwSignal::new(Stage::Default),
        min: min_size,
        resizable,
        draggable,
        close_on_escape,
        allow_overflow,
        boundary,
        id: StoredValue::new(format!("floating-panel-{}", NEXT_ID.fetch_add(1, Ordering::Relaxed))),
    });
    children()
}

/// The button that opens and closes the panel.
#[component]
pub fn FloatingPanelTrigger(
    #[prop(default = Variant::Outline)] variant: Variant,
    #[prop(optional, into)] class: String,
    children: Children,
) -> impl IntoView {
    let panel = expect_context::<PanelCtx>();
    view! {
        <Button
            variant=variant
            class=class
            attr:aria-expanded=move || panel.open.get().to_string()
            attr:aria-controls=panel.id.get_value()
            attr:data-slot="floating-panel-trigger"
            attr:data-state=move || if panel.open.get() { "open" } else { "closed" }
            on:click=move |_| panel.open.update(|open| *open = !*open)
        >
            {children()}
        </Button>
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Edge {
    N,
    E,
    S,
    W,
    NE,
    SE,
    SW,
    NW,
}

#[derive(Clone, Copy)]
struct Gesture {
    pointer: i32,
    /// `None` moves the panel; an edge resizes it.
    edge: Option<Edge>,
    start: (f64, f64),
    position: (f64, f64),
    size: (f64, f64),
}

/// The window, a non-modal `dialog` named by FloatingPanelTitle. It sits in
/// the top layer, above the page.
#[component]
pub fn FloatingPanelContent(#[prop(optional, into)] class: String, children: Children) -> impl IntoView {
    let panel = expect_context::<PanelCtx>();
    let node = NodeRef::<html::Div>::new();
    let gesture = StoredValue::new(None::<Gesture>);
    let dragging = RwSignal::new(false);
    // Focus goes back where it was when the panel opened.
    let back = StoredValue::new_local(None::<web_sys::HtmlElement>);
    provide_context(PanelParts { gesture, dragging });

    Effect::new(move |_| {
        let open = panel.open.get();
        let Some(el) = node.get() else { return };
        if open && !el.matches(":popover-open").unwrap_or(false) {
            back.set_value(document().active_element().and_then(|e| e.dyn_into::<web_sys::HtmlElement>().ok()));
            if panel.position.get_untracked().is_none() {
                let (bx, by, bw, bh) = panel.bounds();
                let (w, h) = panel.size.get_untracked();
                panel.position.set(Some(((bx + (bw - w) / 2.0).round(), (by + (bh - h) / 2.0).round())));
            }
            let _ = el.show_popover();
            let _ = el.focus();
        } else if !open && el.matches(":popover-open").unwrap_or(false) {
            let _ = el.hide_popover();
            panel.stage.set(Stage::Default);
            if let Some(size) = panel.reset {
                panel.size.set(size);
            }
            if !panel.keeps_position {
                panel.position.set(None);
            }
            if let Some(back) = back.get_value() {
                let _ = back.focus();
            }
        }
    });

    let keydown = move |ev: ev::KeyboardEvent| {
        if ev.key() == "Escape" {
            // Escape during a drag or a resize puts it back as it was.
            if let Some(g) = gesture.get_value() {
                gesture.set_value(None);
                dragging.set(false);
                panel.position.set(Some(g.position));
                panel.size.set(g.size);
            } else if panel.close_on_escape {
                panel.open.set(false);
            }
            return;
        }
        // The arrow keys move the panel while it has focus itself.
        let on_panel = ev.target().zip(ev.current_target()).is_some_and(|(t, c)| t == c);
        if !on_panel || !panel.draggable || panel.stage.get_untracked() != Stage::Default {
            return;
        }
        let step = if ev.shift_key() { 10.0 } else { 1.0 };
        let (dx, dy) = match ev.key().as_str() {
            "ArrowLeft" => (-step, 0.0),
            "ArrowRight" => (step, 0.0),
            "ArrowUp" => (0.0, -step),
            "ArrowDown" => (0.0, step),
            _ => return,
        };
        ev.prevent_default();
        if let Some((x, y)) = panel.position.get_untracked() {
            panel.position.set(Some(panel.place((x + dx, y + dy))));
        }
    };

    let style = move || {
        let stage = panel.stage.get();
        let (x, y, w, h) = match stage {
            Stage::Maximized => panel.bounds(),
            _ => {
                let (x, y) = panel.position.get().unwrap_or_default();
                let (w, h) = panel.size.get();
                (x, y, w, h)
            }
        };
        let height = if stage == Stage::Minimized { "auto".to_string() } else { format!("{h}px") };
        format!("left: {x}px; top: {y}px; width: {w}px; height: {height}")
    };
    let edges = [
        (Edge::N, "inset-x-3 -top-[3px] h-1.5 cursor-ns-resize"),
        (Edge::S, "inset-x-3 -bottom-[3px] h-1.5 cursor-ns-resize"),
        (Edge::E, "inset-y-3 -right-[3px] w-1.5 cursor-ew-resize"),
        (Edge::W, "inset-y-3 -left-[3px] w-1.5 cursor-ew-resize"),
        (Edge::NE, "-right-1.5 -top-1.5 size-3 cursor-nesw-resize"),
        (Edge::SE, "-right-1.5 -bottom-1.5 size-3 cursor-nwse-resize"),
        (Edge::SW, "-left-1.5 -bottom-1.5 size-3 cursor-nesw-resize"),
        (Edge::NW, "-left-1.5 -top-1.5 size-3 cursor-nwse-resize"),
    ];

    view! {
        <div
            node_ref=node
            id=panel.id.get_value()
            popover="manual"
            role="dialog"
            tabindex="0"
            aria-labelledby=format!("{}-title", panel.id.get_value())
            data-slot="floating-panel-content"
            data-state=move || if panel.open.get() { "open" } else { "closed" }
            data-minimized=move || (panel.stage.get() == Stage::Minimized).then_some("")
            data-maximized=move || (panel.stage.get() == Stage::Maximized).then_some("")
            data-staged=move || (panel.stage.get() != Stage::Default).then_some("")
            data-dragging=move || dragging.get().then_some("")
            class=format!(
                "group/floating-panel m-0 min-h-0 flex-col overflow-visible rounded-[18px] border border-border bg-card p-0 text-foreground shadow-lg/5 outline-none [--space:--spacing(4)] inset-auto focus-visible:ring-3 focus-visible:ring-ring/50 [&:popover-open]:flex {class}",
            )
            style=style
            on:keydown=keydown
        >
            {children()}
            {panel
                .resizable
                .then(|| {
                    edges
                        .into_iter()
                        .map(|(edge, place)| {
                            view! {
                                <div
                                    data-slot="floating-panel-resize-trigger"
                                    class=format!("absolute z-10 touch-none group-data-staged/floating-panel:hidden {place}")
                                    on:pointerdown=move |ev| begin(ev, Some(edge), panel, gesture, dragging)
                                    on:pointermove=move |ev| follow(ev, panel, gesture)
                                    on:pointerup=move |_| end(gesture, dragging)
                                    on:pointercancel=move |_| end(gesture, dragging)
                                />
                            }
                        })
                        .collect_view()
                })}
        </div>
    }
}

#[derive(Clone, Copy)]
struct PanelParts {
    gesture: StoredValue<Option<Gesture>>,
    dragging: RwSignal<bool>,
}

fn begin(ev: ev::PointerEvent, edge: Option<Edge>, panel: PanelCtx, gesture: StoredValue<Option<Gesture>>, dragging: RwSignal<bool>) {
    if ev.button() != 0 || panel.stage.get_untracked() != Stage::Default {
        return;
    }
    let Some(position) = panel.position.get_untracked() else { return };
    ev.prevent_default();
    if let Some(target) = ev.target().and_then(|t| t.dyn_into::<web_sys::Element>().ok()) {
        let _ = target.set_pointer_capture(ev.pointer_id());
    }
    let start = (f64::from(ev.client_x()), f64::from(ev.client_y()));
    gesture.set_value(Some(Gesture { pointer: ev.pointer_id(), edge, start, position, size: panel.size.get_untracked() }));
    dragging.set(true);
}

fn follow(ev: ev::PointerEvent, panel: PanelCtx, gesture: StoredValue<Option<Gesture>>) {
    let Some(g) = gesture.get_value().filter(|g| g.pointer == ev.pointer_id()) else { return };
    let dx = f64::from(ev.client_x()) - g.start.0;
    let dy = f64::from(ev.client_y()) - g.start.1;
    let Some(edge) = g.edge else {
        panel.position.set(Some(panel.place((g.position.0 + dx, g.position.1 + dy))));
        return;
    };
    let (x0, y0) = g.position;
    let (w0, h0) = g.size;
    let (min_w, min_h) = panel.min;
    let east = matches!(edge, Edge::E | Edge::NE | Edge::SE);
    let west = matches!(edge, Edge::W | Edge::NW | Edge::SW);
    let south = matches!(edge, Edge::S | Edge::SE | Edge::SW);
    let north = matches!(edge, Edge::N | Edge::NE | Edge::NW);
    let w = if east { w0 + dx } else if west { w0 - dx } else { w0 }.max(min_w);
    let h = if south { h0 + dy } else if north { h0 - dy } else { h0 }.max(min_h);
    // The opposite edge stays put.
    let x = if west { x0 + w0 - w } else { x0 };
    let y = if north { y0 + h0 - h } else { y0 };
    panel.size.set((w, h));
    panel.position.set(Some((x, y)));
}

fn end(gesture: StoredValue<Option<Gesture>>, dragging: RwSignal<bool>) {
    gesture.set_value(None);
    dragging.set(false);
}

/// The title bar. Drag it to move the panel; a double click maximizes or
/// restores it.
#[component]
pub fn FloatingPanelHeader(#[prop(optional, into)] class: String, children: Children) -> impl IntoView {
    let panel = expect_context::<PanelCtx>();
    let parts = expect_context::<PanelParts>();
    // Presses on its buttons aren't drags.
    let on_control = |ev: &ev::PointerEvent| {
        ev.target()
            .and_then(|t| t.dyn_into::<web_sys::Element>().ok())
            .and_then(|t| t.closest("button, input, select, a").ok().flatten())
            .is_some()
    };
    view! {
        <div
            data-slot="floating-panel-header"
            class=format!(
                "relative flex min-w-0 shrink-0 touch-none select-none items-center gap-2 overflow-hidden rounded-t-[17px] border-b border-border bg-muted/48 px-(--space) py-[calc(var(--space)*0.5)] group-data-minimized/floating-panel:rounded-b-[17px] group-data-minimized/floating-panel:border-b-0 [&_svg]:pointer-events-none [&_svg]:shrink-0 [&_svg:not([class*='size-'])]:size-4 {class}",
            )
            on:pointerdown=move |ev| {
                if panel.draggable && !on_control(&ev) {
                    begin(ev, None, panel, parts.gesture, parts.dragging);
                }
            }
            on:pointermove=move |ev| follow(ev, panel, parts.gesture)
            on:pointerup=move |_| end(parts.gesture, parts.dragging)
            on:pointercancel=move |_| end(parts.gesture, parts.dragging)
            on:dblclick=move |ev| {
                if panel.resizable && ev.target().zip(ev.current_target()).is_some_and(|(t, c)| t == c || on_title(&t)) {
                    panel.stage.update(|s| *s = if *s == Stage::Maximized { Stage::Default } else { Stage::Maximized });
                }
            }
        >
            {children()}
        </div>
    }
}

fn on_title(target: &web_sys::EventTarget) -> bool {
    target.dyn_ref::<web_sys::Element>()
        .and_then(|t| t.closest("[data-slot=floating-panel-title]").ok().flatten())
        .is_some()
}

/// The panel's name, an `<h2>`.
#[component]
pub fn FloatingPanelTitle(#[prop(optional, into)] class: String, children: Children) -> impl IntoView {
    let panel = expect_context::<PanelCtx>();
    view! {
        <h2
            id=format!("{}-title", panel.id.get_value())
            data-slot="floating-panel-title"
            class=format!("flex min-w-0 flex-1 items-center gap-2 truncate whitespace-nowrap text-sm font-medium leading-none {class}")
        >
            {children()}
        </h2>
    }
}

/// The buttons at the end of the header.
#[component]
pub fn FloatingPanelControl(#[prop(optional, into)] class: String, children: Children) -> impl IntoView {
    view! { <div data-slot="floating-panel-control" class=format!("ms-auto flex items-center gap-2 {class}")>{children()}</div> }
}

fn stage_button(label: &'static str, to: Stage, variant: Variant, shown: fn(Stage) -> bool, icon: fn(Stage) -> &'static str) -> impl IntoView {
    let panel = expect_context::<PanelCtx>();
    move || {
        let stage = panel.stage.get();
        (panel.resizable && shown(stage)).then(|| {
            view! {
                <Button variant=variant size=Size::IconXs attr:aria-label=label on:click=move |_| panel.stage.set(to)>
                    <Icon d=icon(stage) />
                </Button>
            }
        })
    }
}

/// Shrinks the panel to its header. Hidden while it is minimized or
/// maximized, and when it isn't `resizable`.
#[component]
pub fn FloatingPanelMinimize() -> impl IntoView {
    stage_button("Minimize", Stage::Minimized, Variant::Ghost, |s| s == Stage::Default, |_| MINUS)
}

/// Fills the bounds with the panel.
#[component]
pub fn FloatingPanelMaximize() -> impl IntoView {
    stage_button("Maximize", Stage::Maximized, Variant::Ghost, |s| s == Stage::Default, |_| MAXIMIZE)
}

/// Puts a minimized or maximized panel back to its own size.
#[component]
pub fn FloatingPanelRestore() -> impl IntoView {
    let icon = |s| if s == Stage::Maximized { MINIMIZE } else { MAXIMIZE };
    stage_button("Restore", Stage::Default, Variant::Outline, |s| s != Stage::Default, icon)
}

/// Closes the panel. Named Close Window unless you give it a label.
#[component]
pub fn FloatingPanelClose(
    #[prop(default = "Close Window".into(), into)] label: String,
    #[prop(optional)] variant: Variant,
    #[prop(default = Size::IconXs)] size: Size,
    children: Children,
) -> impl IntoView {
    let panel = expect_context::<PanelCtx>();
    view! {
        <Button
            variant=variant
            size=size
            attr:aria-label=label
            attr:data-slot="floating-panel-close-trigger"
            on:click=move |_| panel.open.set(false)
        >
            {children()}
        </Button>
    }
}

/// The content, scrolling when it runs past the panel's height.
#[component]
pub fn FloatingPanelBody(#[prop(optional, into)] class: String, children: Children) -> impl IntoView {
    view! {
        <div
            data-slot="floating-panel-body"
            class=format!(
                "flex min-h-0 flex-1 flex-col gap-4 overflow-auto p-(--space) group-data-minimized/floating-panel:hidden {class}",
            )
        >
            {children()}
        </div>
    }
}

/// The buttons along the bottom, on a muted strip.
#[component]
pub fn FloatingPanelFooter(#[prop(optional, into)] class: String, children: Children) -> impl IntoView {
    view! {
        <div
            data-slot="floating-panel-footer"
            class=format!(
                "flex shrink-0 flex-col-reverse gap-2 rounded-b-[17px] border-t border-border bg-muted/48 px-(--space) py-4 group-data-minimized/floating-panel:hidden sm:flex-row sm:justify-end {class}",
            )
        >
            {children()}
        </div>
    }
}
