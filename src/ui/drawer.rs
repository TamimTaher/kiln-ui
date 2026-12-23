//! A panel that slides in from an edge and follows a drag: pull it back
//! toward its edge and it closes. It runs on the browser's `<dialog>`, like
//! the Dialog.

use super::class::merge;
use super::dialog::{scoped, DialogCtx};
use leptos::ev;
use leptos::html;
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;

pub use super::dialog::{DialogClose as DrawerClose, DialogTrigger as DrawerTrigger};

/// The way a swipe closes the drawer, so `Down` is a drawer at the bottom.
#[allow(dead_code)] // A library enum: an app is not expected to use every side.
#[derive(Clone, Copy, Default, PartialEq)]
pub enum SwipeDirection {
    Up,
    #[default]
    Down,
    Left,
    Right,
}

impl SwipeDirection {
    fn vertical(self) -> bool {
        matches!(self, Self::Up | Self::Down)
    }

    /// 1 when closing moves toward larger screen coordinates.
    fn sign(self) -> f64 {
        if matches!(self, Self::Down | Self::Right) {
            1.0
        } else {
            -1.0
        }
    }

    fn as_str(self) -> &'static str {
        match self {
            Self::Up => "up",
            Self::Down => "down",
            Self::Left => "left",
            Self::Right => "right",
        }
    }
}

/// A height a bottom drawer rests at.
#[allow(dead_code)]
#[derive(Clone, Copy, PartialEq)]
pub enum SnapPoint {
    /// A share of the screen's height, up to 1.
    Share(f64),
    Px(f64),
    Rem(f64),
}

impl SnapPoint {
    fn px(self, screen: f64, rem: f64) -> f64 {
        match self {
            Self::Share(share) => share * screen,
            Self::Px(px) => px,
            Self::Rem(value) => value * rem,
        }
    }
}

#[derive(Clone, Copy)]
struct DrawerCtx {
    direction: Signal<SwipeDirection>,
    handle: Signal<bool>,
    modal: bool,
    trap_focus: bool,
    dismissible: bool,
    snap_points: StoredValue<Vec<SnapPoint>>,
    snap_point: Option<RwSignal<SnapPoint>>,
    on_snap_point_change: Option<Callback<SnapPoint>>,
    /// Open drawers stacked in front of this one.
    nested: RwSignal<u32>,
    /// `nested` of each drawer this one was opened from.
    ancestors: StoredValue<Vec<RwSignal<u32>>>,
}

/// Holds the drawer's state. A drawer placed inside another one opens in
/// front of it, and the one behind steps back while it is open.
#[component]
pub fn Drawer(
    /// Whether it is open, when you keep that.
    #[prop(optional, into)]
    open: Option<RwSignal<bool>>,
    /// Opts into spring-like entry, quick exit and backdrop motion.
    #[prop(optional)] animated: bool,
    /// The edge it closes toward, which is also the edge it sits on.
    #[prop(optional, into)]
    swipe_direction: MaybeProp<SwipeDirection>,
    /// The bar along the inner edge, a hint that it can be dragged.
    #[prop(optional, into)]
    show_swipe_handle: MaybeProp<bool>,
    /// Off, the page behind stays usable and nothing dims it.
    #[prop(default = true)]
    modal: bool,
    /// Cycle Tab inside a non-modal drawer while it has focus.
    #[prop(optional)]
    trap_focus: bool,
    /// Keep the drawer open when someone presses outside it.
    #[prop(optional)]
    disable_pointer_dismissal: bool,
    /// Heights a vertical drawer rests at, starting at the first by default.
    #[prop(optional)]
    snap_points: Vec<SnapPoint>,
    /// Share the active point with controls that can resize the drawer.
    #[prop(optional)]
    snap_point: Option<RwSignal<SnapPoint>>,
    /// Runs when a swipe settles at a different snap point.
    #[prop(optional)]
    on_snap_point_change: Option<Callback<SnapPoint>>,
    children: Children,
) -> impl IntoView {
    let parent = use_context::<DrawerCtx>();
    let mut ancestors = parent.map(|p| p.ancestors.get_value()).unwrap_or_default();
    ancestors.extend(parent.map(|p| p.nested));
    let dialog = DialogCtx { animated, ..DialogCtx::new(open) };
    let drawer = DrawerCtx {
        direction: Signal::derive(move || swipe_direction.get().unwrap_or_default()),
        handle: Signal::derive(move || show_swipe_handle.get().unwrap_or(false)),
        modal,
        trap_focus,
        dismissible: !disable_pointer_dismissal,
        snap_points: StoredValue::new(snap_points.into_iter().filter(|p| {
            let value = p.px(1.0, 1.0);
            value.is_finite() && value > 0.0
        }).collect()),
        snap_point,
        on_snap_point_change,
        nested: RwSignal::new(0),
        ancestors: StoredValue::new(ancestors),
    };
    let registered = StoredValue::new(false);
    Effect::new(move |_| {
        let open = dialog.open.get();
        if registered.get_value() != open {
            registered.set_value(open);
            for nested in drawer.ancestors.get_value() {
                nested.update(|n| *n = if open { *n + 1 } else { n.saturating_sub(1) });
            }
        }
    });
    on_cleanup(move || {
        if registered.try_get_value().unwrap_or(false) {
            for nested in drawer.ancestors.try_get_value().unwrap_or_default() {
                nested.try_update(|n| *n = n.saturating_sub(1));
            }
        }
    });
    scoped(
        move || {
            provide_context(dialog);
            provide_context(drawer);
        },
        children,
    )
}

#[derive(Clone, Copy)]
struct Drag {
    pointer: i32,
    start: f64,
    across: f64,
    from: f64,
    moving: bool,
    /// The last two (time, offset) samples, for the speed at release.
    last: (f64, f64),
    prev: (f64, f64),
}

#[derive(Clone, Copy)]
struct SnapGeometry {
    screen: f64,
    cap: f64,
    minimum: f64,
    rem: f64,
}

/// The panel. Drag it toward its edge to close it, or between its snap
/// points.
#[component]
pub fn DrawerContent(#[prop(optional, into)] class: String, children: Children) -> impl IntoView {
    let dialog = expect_context::<DialogCtx>();
    let drawer = expect_context::<DrawerCtx>();
    let node = NodeRef::<html::Dialog>::new();
    let first_point = drawer.snap_points.with_value(|points| points.first().copied());
    let active = RwSignal::new(first_point);
    let drag_offset = RwSignal::new(None::<f64>);
    let drag = StoredValue::new(None::<Drag>);
    let backdrop_press = StoredValue::new(None::<i32>);
    let previous_focus = StoredValue::new(None::<web_sys::Element>);
    let geometry = RwSignal::new(SnapGeometry { screen: 0.0, cap: 0.0, minimum: 0.0, rem: 16.0 });
    let has_snaps = move || first_point.is_some() && drawer.direction.get().vertical();

    let measure = move || {
        let Some(el) = node.get_untracked() else { return };
        let screen = window().inner_height().ok().and_then(|height| height.as_f64()).unwrap_or_default();
        let rem = document().document_element()
            .and_then(|root| window().get_computed_style(&root).ok().flatten())
            .and_then(|style| css_pixels(&style.get_property_value("font-size").ok()?))
            .unwrap_or(16.0);
        let cap = window().get_computed_style(&el).ok().flatten()
            .and_then(|style| css_pixels(&style.get_property_value("max-height").ok()?))
            .unwrap_or(screen)
            .clamp(0.0, screen);
        let chrome_height = |selector: &str| {
            el.query_selector(selector).ok().flatten()
                .and_then(|node| node.dyn_into::<web_sys::HtmlElement>().ok())
                .map_or(0.0, |node| f64::from(node.offset_height()))
        };
        let direct_header = ":scope > [data-slot=drawer-content] > [data-slot=drawer-header]";
        let direct_footer = ":scope > [data-slot=drawer-content] > [data-slot=drawer-footer]";
        let handle = ":scope > [data-slot=drawer-swipe-handle]";
        // Leave space for the fixed controls and at least a line of the scrollable body.
        let minimum = (chrome_height(direct_header) + chrome_height(direct_footer)
            + chrome_height(handle) + 2.5 * rem).min(cap);
        geometry.set(SnapGeometry { screen, cap, minimum, rem });
    };
    let resize = window_event_listener(ev::resize, move |_| {
        if first_point.is_some() && dialog.open.get_untracked() {
            measure();
        }
    });
    on_cleanup(move || resize.remove());

    let extent = move || {
        if has_snaps() {
            return geometry.get().cap;
        }
        let Some(el) = node.get_untracked() else { return 0.0 };
        f64::from(if drawer.direction.get_untracked().vertical() { el.offset_height() } else { el.offset_width() })
    };
    let rests = move || {
        let SnapGeometry { screen, cap, minimum, rem } = geometry.get();
        drawer.snap_points.with_value(|points| points.iter()
            .map(|point| (*point, cap - point.px(screen, rem).clamp(minimum, cap)))
            .collect::<Vec<_>>())
    };
    let current_offset = move || {
        if !has_snaps() {
            return 0.0;
        }
        let point = drawer.snap_point.map(|snap| snap.get()).or_else(|| active.get());
        let rests = rests();
        rests.iter().find(|(snap, _)| Some(*snap) == point)
            .or_else(|| rests.first())
            .map_or(0.0, |(_, offset)| *offset)
    };
    let expanded = move || {
        has_snaps() && {
            let current = current_offset();
            rests().iter().all(|(_, offset)| current <= *offset)
        }
    };

    Effect::new(move |_| {
        let open = dialog.open.get();
        let Some(el) = node.get() else { return };
        let showing = el.open() || el.matches(":popover-open").unwrap_or(false);
        if open && !showing {
            if drawer.modal {
                let _ = el.show_modal();
            } else {
                previous_focus.set_value(document().active_element());
                let _ = el.show_popover();
            }
            if has_snaps() {
                measure();
            }
            let options = web_sys::FocusOptions::new();
            options.set_prevent_scroll(true);
            let _ = el.focus_with_options(&options);
        } else if !open {
            if el.open() {
                el.close();
            } else if showing {
                let focus_inside = document().active_element().is_some_and(|focused| el.contains(Some(&focused)));
                let _ = el.hide_popover();
                if focus_inside {
                    if let Some(trigger) = previous_focus.get_value().and_then(|node| node.dyn_into::<web_sys::HtmlElement>().ok()) {
                        let _ = trigger.focus();
                    }
                }
            }
            active.set(first_point);
            drag.set_value(None);
            drag_offset.set(None);
            backdrop_press.set_value(None);
        }
    });

    let coordinates = move |ev: &ev::PointerEvent| {
        let (x, y) = (f64::from(ev.client_x()), f64::from(ev.client_y()));
        if drawer.direction.get_untracked().vertical() { (y, x) } else { (x, y) }
    };
    let outside = move |ev: &ev::PointerEvent| {
        let Some(el) = node.get_untracked() else { return false };
        let bounds = el.get_bounding_client_rect();
        let (x, y) = (f64::from(ev.client_x()), f64::from(ev.client_y()));
        x < bounds.left() || x >= bounds.right() || y < bounds.top() || y >= bounds.bottom()
    };
    let target = |ev: &ev::PointerEvent| ev.target().and_then(|target| target.dyn_into::<web_sys::Element>().ok());

    let press = move |ev: ev::PointerEvent| {
        let Some(target) = target(&ev) else { return };
        let Some(el) = node.get_untracked() else { return };
        if ev.button() != 0 || !ev.is_primary() || drag.get_value().is_some() {
            return;
        }
        if closest(&target, "[data-slot=drawer-popup]").as_ref() != Some(el.as_ref()) {
            return;
        }
        if outside(&ev) {
            if drawer.modal && drawer.dismissible && !web_sys::js_sys::Reflect::has(&el, &"closedBy".into()).unwrap_or(false) {
                backdrop_press.set_value(Some(ev.pointer_id()));
            }
            return;
        }
        let controls = "button, a, input, textarea, select, [contenteditable], [data-no-drawer-swipe]";
        let grip = "[data-slot=drawer-swipe-handle], [data-slot=drawer-header]";
        if closest(&target, controls).is_some()
            || (ev.pointer_type() == "touch" && drawer.direction.get_untracked().vertical() && closest(&target, grip).is_none())
        {
            return;
        }
        let (start, across) = coordinates(&ev);
        let from = current_offset();
        let at = (ev.time_stamp(), from);
        drag.set_value(Some(Drag { pointer: ev.pointer_id(), start, across, from, moving: false, last: at, prev: at }));
    };
    let pull = move |ev: ev::PointerEvent| {
        let Some(mut state) = drag.get_value().filter(|state| state.pointer == ev.pointer_id()) else { return };
        let (along, across) = coordinates(&ev);
        let moved = (along - state.start) * drawer.direction.get_untracked().sign();
        if !state.moving {
            let change = (across - state.across).abs();
            if change > moved.abs() && change >= 6.0 {
                drag.set_value(None);
                return;
            }
            if moved.abs() < 6.0 {
                return;
            }
            state.moving = true;
            if let Some(el) = node.get_untracked() {
                let _ = el.set_pointer_capture(state.pointer);
            }
        }
        let to = (state.from + moved).clamp(0.0, extent());
        state.prev = state.last;
        state.last = (ev.time_stamp(), to);
        drag.set_value(Some(state));
        drag_offset.set(Some(to));
    };
    let release = move |ev: ev::PointerEvent| {
        let pressed = backdrop_press.get_value();
        backdrop_press.set_value(None);
        if drawer.modal && pressed == Some(ev.pointer_id()) && outside(&ev) {
            dialog.open.set(false);
        }
        let Some(state) = drag.get_value().filter(|state| state.pointer == ev.pointer_id()) else { return };
        drag.set_value(None);
        let Some(offset) = drag_offset.get_untracked() else { return };
        let elapsed = (ev.time_stamp() - state.prev.0).max(1.0);
        let speed = ((state.last.1 - state.prev.1) / elapsed).clamp(-2.0, 2.0);
        let aim = offset + speed * 120.0;
        let points = has_snaps().then(rests).unwrap_or_default();
        let best = points.iter().copied().min_by(|a, b| (a.1 - aim).abs().total_cmp(&(b.1 - aim).abs()));
        let closed = extent();
        if (closed - aim).abs() < best.map_or(aim.abs(), |(_, rest)| (rest - aim).abs()) || aim >= closed {
            dialog.open.set(false);
        } else if let Some((point, rest)) = best {
            if rest != current_offset() {
                active.set(Some(point));
                if let Some(snap) = drawer.snap_point {
                    snap.set(point);
                }
                if let Some(callback) = drawer.on_snap_point_change {
                    callback.run(point);
                }
            }
        }
        drag_offset.set(None);
    };
    let cancel = move |ev: ev::PointerEvent| {
        if backdrop_press.get_value() == Some(ev.pointer_id()) {
            backdrop_press.set_value(None);
        }
        if drag.get_value().is_some_and(|state| state.pointer == ev.pointer_id()) {
            drag.set_value(None);
            drag_offset.set(None);
        }
    };
    if !drawer.modal && drawer.dismissible {
        // The manual popover's backdrop does not intercept the underlying page.
        let down = window_event_listener(ev::pointerdown, move |ev| {
            backdrop_press.set_value((dialog.open.get_untracked() && ev.button() == 0 && outside(&ev)).then(|| ev.pointer_id()));
        });
        let up = window_event_listener(ev::pointerup, move |ev| {
            let press = backdrop_press.get_value();
            backdrop_press.set_value(None);
            if press == Some(ev.pointer_id()) && outside(&ev) {
                dialog.open.set(false);
            }
        });
        let cancel = window_event_listener(ev::pointercancel, move |_| backdrop_press.set_value(None));
        on_cleanup(move || {
            down.remove();
            up.remove();
            cancel.remove();
        });
    }
    let key = move |ev: ev::KeyboardEvent| {
        if drawer.modal || ev.default_prevented() {
            return;
        }
        let Some(el) = node.get_untracked() else { return };
        let within = ev.target()
            .and_then(|target| target.dyn_into::<web_sys::Element>().ok())
            .and_then(|target| closest(&target, "[data-slot=drawer-popup]"));
        if within.as_ref() != Some(el.as_ref()) {
            return;
        }
        if ev.key() == "Escape" {
            ev.stop_propagation();
            dialog.open.set(false);
        } else if drawer.trap_focus && ev.key() == "Tab" {
            wrap_tab(&el, &ev);
        }
    };

    let panel_style = move || {
        let direction = drawer.direction.get();
        let nested = f64::from(drawer.nested.get());
        let axis = if direction.vertical() { "Y" } else { "X" };
        let offset = drag_offset.get().unwrap_or_else(current_offset);
        let (distance, height) = if has_snaps() {
            let SnapGeometry { cap, minimum, .. } = geometry.get();
            let requested = cap - offset;
            ((minimum - requested).max(0.0), format!("{}px", requested.max(minimum)))
        } else {
            (offset, "auto".to_owned())
        };
        format!(
            "--drawer-snap-height:{height}; transform: translate{axis}(calc({} * ({distance}px - {nested}rem - {}%))) scale({})",
            direction.sign(), 5.0 * nested, (1.0 - 0.05 * nested).max(0.6),
        )
    };
    let panel_class = move || {
        let place = match drawer.direction.get() {
            SwipeDirection::Down => "inset-x-[var(--drawer-inset,0px)] top-auto bottom-[var(--drawer-inset,0px)] w-auto origin-bottom flex-col rounded-t-[14px] border-t motion-safe:starting:translate-y-full",
            SwipeDirection::Up => "inset-x-[var(--drawer-inset,0px)] top-[var(--drawer-inset,0px)] bottom-auto w-auto origin-top flex-col rounded-b-[14px] border-b motion-safe:starting:-translate-y-full",
            SwipeDirection::Right => "inset-y-[var(--drawer-inset,0px)] left-auto right-[var(--drawer-inset,0px)] h-auto max-h-none w-3/4 origin-right flex-row rounded-l-[14px] border-l sm:max-w-96 touch-pan-y motion-safe:starting:translate-x-full",
            SwipeDirection::Left => "inset-y-[var(--drawer-inset,0px)] left-[var(--drawer-inset,0px)] right-auto h-auto max-h-none w-3/4 origin-left flex-row rounded-r-[14px] border-r sm:max-w-96 touch-pan-y motion-safe:starting:-translate-x-full",
        };
        let height = if drawer.direction.get().vertical() {
            if has_snaps() {
                "h-(--drawer-snap-height) max-h-[max(0px,calc(100dvh-6rem-var(--drawer-inset,0px)))]"
            } else {
                "h-auto max-h-[max(0px,calc(100dvh-6rem-var(--drawer-inset,0px)))]"
            }
        } else {
            ""
        };
        let overlay = if drawer.modal {
            "backdrop:bg-black/10 backdrop:backdrop-blur-xs backdrop:overflow-hidden backdrop:overscroll-contain"
        } else {
            "backdrop:pointer-events-none"
        };
        let transition = if dialog.animated {
            ""
        } else {
            "motion-safe:transition-[translate,transform,height] motion-safe:duration-200 data-swiping:transition-none"
        };
        merge(
            &format!("group/drawer fixed z-50 m-0 min-h-0 open:flex max-w-none overflow-hidden overscroll-contain border-border bg-card p-0 text-sm text-foreground outline-none {transition} data-nested-open:brightness-95 {overlay} {place} {height}"),
            &class,
        )
    };

    view! {
        <dialog
            node_ref=node
            tabindex="-1"
            popover=(!drawer.modal).then_some("manual")
            closedby=(drawer.modal).then_some(if drawer.dismissible { "any" } else { "closerequest" })
            aria-labelledby=dialog.part("title")
            aria-describedby=dialog.part("description")
            data-slot="drawer-popup"
            data-overlay-motion=dialog.animated.then_some("drawer")
            data-swipe-direction=move || drawer.direction.get().as_str()
            data-swipe-axis=move || if drawer.direction.get().vertical() { "y" } else { "x" }
            data-snap-points=move || has_snaps().then_some("")
            data-expanded=move || expanded().then_some("")
            data-swiping=move || drag_offset.get().is_some().then_some("")
            data-nested-open=move || (drawer.nested.get() > 0).then_some("")
            data-nested-drawer-open=move || (drawer.nested.get() > 0).then_some("")
            class=panel_class
            style=panel_style
            on:close=move |_| {
                if node.try_get_untracked().flatten().is_some_and(|el| !el.open()) {
                    dialog.open.set(false);
                }
            }
            on:keydown=key
            on:pointerdown=press
            on:pointermove=pull
            on:pointerup=release
            on:pointercancel=cancel
            on:lostpointercapture=move |ev: ev::PointerEvent| {
                // Touch initially captures on the grip; moving capture to the panel is intentional.
                if ev.target() == ev.current_target() {
                    cancel(ev);
                }
            }
        >
            {move || drawer.handle.get().then(|| view! { <DrawerSwipeHandle /> })}
            <div data-slot="drawer-content" class="flex min-h-0 min-w-0 flex-1 flex-col overflow-y-auto overscroll-contain rounded-[inherit] group-data-swiping/drawer:select-none group-data-nested-open/drawer:opacity-0">
                {children()}
            </div>
        </dialog>
    }
}

fn css_pixels(value: &str) -> Option<f64> {
    value.strip_suffix("px")?.parse().ok()
}

fn closest(el: &web_sys::Element, selector: &str) -> Option<web_sys::Element> {
    el.closest(selector).ok().flatten()
}

fn wrap_tab(el: &web_sys::HtmlDialogElement, event: &ev::KeyboardEvent) {
    let selector = "a[href], button, input, select, textarea, summary, [tabindex], [contenteditable=true]";
    let Ok(nodes) = el.query_selector_all(selector) else { return };
    let mut focusable: Vec<_> = (0..nodes.length()).filter_map(|index| {
        let node = nodes.item(index)?.dyn_into::<web_sys::HtmlElement>().ok()?;
        let visible = node.offset_width() > 0 || node.offset_height() > 0;
        let enabled = !node.matches(":disabled").unwrap_or(true);
        (visible && enabled && node.tab_index() >= 0).then_some(node)
    }).collect();
    focusable.sort_by_key(|node| match node.tab_index() { 0 => i32::MAX, order => order });
    let Some(active) = document().active_element() else { return };
    let edge = if event.shift_key() { focusable.first() } else { focusable.last() };
    if focusable.is_empty() || active == *el.as_ref() || edge.is_some_and(|node| active == *node.as_ref()) {
        event.prevent_default();
        if let Some(next) = if event.shift_key() { focusable.last() } else { focusable.first() } {
            let _ = next.focus();
        }
    }
}

/// A grip that can be composed separately when the automatic handle is off.
#[component]
pub fn DrawerSwipeHandle() -> impl IntoView {
    let drawer = expect_context::<DrawerCtx>();
    let position = move || match drawer.direction.get() {
        SwipeDirection::Down => "h-7 w-full items-center justify-center after:h-1 after:w-24",
        SwipeDirection::Up => "order-last h-7 w-full items-center justify-center after:h-1 after:w-24",
        SwipeDirection::Right => "w-7 items-center justify-center after:h-24 after:w-1 rtl:order-last",
        SwipeDirection::Left => "order-last w-7 items-center justify-center after:h-24 after:w-1 rtl:order-first",
    };
    view! {
        <div aria-hidden="true" data-slot="drawer-swipe-handle"
            class=move || format!("relative z-10 flex shrink-0 touch-none cursor-grab active:cursor-grabbing after:block after:rounded-full after:bg-muted-foreground/40 group-data-nested-open/drawer:opacity-0 {}", position())
        />
    }
}

/// A scrollable middle with the header and footer kept in view.
#[component]
pub fn DrawerBody(#[prop(optional, into)] class: String, children: Children) -> impl IntoView {
    view! {
        <div data-slot="drawer-body" class=merge("min-h-0 min-w-0 flex-1 overflow-y-auto overscroll-contain px-4 py-3", &class)>{children()}</div>
    }
}

/// The title and description. Centered on a phone when the drawer is at the
/// top or bottom.
#[component]
pub fn DrawerHeader(#[prop(optional, into)] class: String, children: Children) -> impl IntoView {
    view! {
        <div
            data-slot="drawer-header"
            class=format!("flex shrink-0 flex-col gap-1 px-4 pt-4 text-start group-data-[swipe-axis=y]/drawer:touch-pan-x group-data-[swipe-axis=y]/drawer:max-md:text-center group-data-[swipe-direction=up]/drawer:pt-[max(1rem,env(safe-area-inset-top))] {class}")
        >
            {children()}
        </div>
    }
}

/// The drawer's name, an `<h2>`.
#[component]
pub fn DrawerTitle(#[prop(optional, into)] class: String, children: Children) -> impl IntoView {
    let dialog = expect_context::<DialogCtx>();
    view! { <h2 id=dialog.part("title") data-slot="drawer-title" class=format!("text-base font-medium text-foreground {class}")>{children()}</h2> }
}

/// A line under the title, announced with it.
#[component]
pub fn DrawerDescription(#[prop(optional, into)] class: String, children: Children) -> impl IntoView {
    let dialog = expect_context::<DialogCtx>();
    view! { <p id=dialog.part("description") data-slot="drawer-description" class=format!("text-balance text-sm text-muted-foreground {class}")>{children()}</p> }
}

/// The buttons, at the bottom.
#[component]
pub fn DrawerFooter(#[prop(optional, into)] class: String, children: Children) -> impl IntoView {
    view! { <div data-slot="drawer-footer" class=format!("mt-auto flex shrink-0 flex-col gap-2 px-4 py-3 group-data-[swipe-direction=down]/drawer:pb-[max(0.75rem,env(safe-area-inset-bottom))] {class}")>{children()}</div> }
}

/// Whether the window is narrower than 768 pixels, kept current as it
/// resizes: a drawer at the bottom on a phone, at the side on a desktop.
pub fn use_is_mobile() -> Signal<bool> {
    let narrow = || window().inner_width().ok().and_then(|w| w.as_f64()).is_some_and(|w| w < 768.0);
    let mobile = RwSignal::new(narrow());
    let resize = window_event_listener(ev::resize, move |_| mobile.set(narrow()));
    on_cleanup(move || resize.remove());
    mobile.into()
}
