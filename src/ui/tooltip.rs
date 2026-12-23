//! A short label beside a control, shown on hover and keyboard focus, for an
//! icon button whose action isn't written on screen.

use super::button::{Button, Size, Variant};
use super::class::merge;
use leptos::context::Provider;
use leptos::ev;
use leptos::html;
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use std::cell::Cell;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;

pub use super::hover_card::{CursorFollow, Side};

static NEXT_ID: AtomicUsize = AtomicUsize::new(0);

thread_local! {
    static LAST_ANIMATED_CLOSE: Cell<f64> = const { Cell::new(f64::NEG_INFINITY) };
}

#[derive(Clone, Copy)]
struct ActiveTooltip {
    open: RwSignal<bool>,
    node: NodeRef<html::Div>,
    timer: StoredValue<Option<TimeoutHandle>>,
}

#[derive(Clone, Copy)]
struct TooltipGroupCtx {
    id: StoredValue<String>,
    active: StoredValue<Option<ActiveTooltip>>,
    last_close: StoredValue<f64>,
    open_delay: Signal<u64>,
    close_delay: Signal<u64>,
    animate_arrow: Signal<bool>,
}

/// Gives neighboring animated tooltips shared timing and a moving surface.
#[component]
pub fn TooltipGroup(
    /// Time for the first hover to open its tooltip, in milliseconds.
    #[prop(into, default = Signal::stored(0))] open_delay: Signal<u64>,
    /// Time the visible tooltip waits for a neighbor, in milliseconds.
    #[prop(into, default = Signal::stored(300))] close_delay: Signal<u64>,
    /// The arrow glides with the surface when this is on.
    #[prop(into, default = Signal::stored(true))] animate_arrow: Signal<bool>,
    children: Children,
) -> impl IntoView {
    let group = TooltipGroupCtx {
        id: StoredValue::new(format!("tooltip-group-{}", NEXT_ID.fetch_add(1, Ordering::Relaxed))),
        active: StoredValue::new(None),
        last_close: StoredValue::new(f64::NEG_INFINITY),
        open_delay,
        close_delay,
        animate_arrow,
    };
    view! { <Provider value=group>{children()}</Provider> }
}

#[derive(Clone, Copy)]
struct TooltipBounds {
    x: f64,
    y: f64,
    width: f64,
    height: f64,
    arrow: Option<(f64, f64)>,
}

impl TooltipBounds {
    fn measure(el: &web_sys::HtmlElement) -> Self {
        let rect = el.get_bounding_client_rect();
        let arrow = el.query_selector("[data-slot=tooltip-arrow]").ok().flatten().map(|arrow| {
            let rect = arrow.get_bounding_client_rect();
            (rect.left(), rect.top())
        });
        Self { x: rect.left(), y: rect.top(), width: rect.width(), height: rect.height(), arrow }
    }

    fn handoff(self, el: &web_sys::HtmlElement) {
        let to = Self::measure(el);
        if to.width == 0.0 || to.height == 0.0 {
            return;
        }
        let (dx, dy) = (self.x - to.x, self.y - to.y);
        let center_x = dx + (self.width - to.width) / 2.0;
        let center_y = dy + (self.height - to.height) / 2.0;
        let (label_x, label_y) = if center_x.abs() >= center_y.abs() {
            (-center_x.signum() * 24.0, 0.0)
        } else {
            (0.0, -center_y.signum() * 24.0)
        };
        let style = el.style();
        let _ = style.set_property("--tooltip-surface-from", &format!("translate({dx}px, {dy}px) scale({}, {})", self.width / to.width, self.height / to.height));
        if let Some(((old_x, old_y), (new_x, new_y))) = self.arrow.zip(to.arrow) {
            let _ = style.set_property("--tooltip-arrow-from", &format!("translate({}px, {}px)", old_x - new_x, old_y - new_y));
        }
        let _ = style.set_property("--tooltip-label-from", &format!("translate({label_x}px, {label_y}px)"));
        let _ = el.set_attribute("data-tooltip-handoff", "running");
    }
}

#[derive(Clone, Copy)]
struct TooltipCtx {
    open: RwSignal<bool>,
    id: StoredValue<String>,
    timer: StoredValue<Option<TimeoutHandle>>,
    delay: u64,
    close_delay: u64,
    animated: bool,
    warm: RwSignal<bool>,
    cursor_follow: Signal<CursorFollow>,
    offset: RwSignal<(f64, f64)>,
    group: Option<TooltipGroupCtx>,
    node: NodeRef<html::Div>,
    handoff: StoredValue<Option<TooltipBounds>>,
}

impl TooltipCtx {
    fn is_warm(self) -> bool {
        if let Some(group) = self.group {
            return group.active.get_value().is_some()
                || web_sys::js_sys::Date::now() - group.last_close.get_value() < group.close_delay.get_untracked() as f64;
        }
        self.animated && LAST_ANIMATED_CLOSE.with(|last| web_sys::js_sys::Date::now() - last.get() < 300.0)
    }

    fn show(self, open: bool) {
        if self.open.get_untracked() != open {
            if open {
                if let Some(group) = self.group {
                    let from = group.active.get_value().and_then(|previous| {
                        if let Some(timer) = previous.timer.get_value() {
                            timer.clear();
                            previous.timer.set_value(None);
                        }
                        let rect = previous.node.get_untracked().and_then(|el| {
                            let rect = TooltipBounds::measure(el.as_ref());
                            (rect.width > 0.0 && rect.height > 0.0).then(|| {
                                let _ = el.set_attribute("data-tooltip-handoff-away", "");
                                rect
                            })
                        });
                        previous.open.set(false);
                        rect
                    });
                    self.handoff.set_value(from);
                    group.active.set_value(Some(ActiveTooltip { open: self.open, node: self.node, timer: self.timer }));
                } else {
                    self.warm.set(self.is_warm());
                }
            } else if let Some(group) = self.group {
                if group.active.get_value().is_some_and(|active| active.open == self.open) {
                    group.active.set_value(None);
                    group.last_close.set_value(web_sys::js_sys::Date::now());
                }
            } else if self.animated {
                LAST_ANIMATED_CLOSE.with(|last| last.set(web_sys::js_sys::Date::now()));
            }
            self.open.set(open);
        }
    }

    /// Opens or closes it after `ms`, dropping any change still waiting.
    fn after(self, ms: u64, open: bool) {
        if let Some(timer) = self.timer.get_value() {
            timer.clear();
        }
        if ms == 0 || (open && self.is_warm()) {
            self.timer.set_value(None);
            self.show(open);
            return;
        }
        let timer = set_timeout_with_handle(move || self.show(open), Duration::from_millis(ms)).ok();
        self.timer.set_value(timer);
    }

    fn hover_delay(self, open: bool) -> u64 {
        match self.group {
            Some(group) if open => group.open_delay.get_untracked(),
            Some(group) => group.close_delay.get_untracked(),
            None if open => self.delay,
            None => self.close_delay,
        }
    }
}

/// Holds whether the tooltip is open. Escape closes it.
#[component]
pub fn Tooltip(
    /// Whether it is open, when you keep that.
    #[prop(optional, into)]
    open: Option<RwSignal<bool>>,
    /// Milliseconds the pointer rests before it opens. Focus opens it at once.
    #[prop(optional)]
    delay: u64,
    /// Milliseconds before it closes once the pointer leaves.
    #[prop(optional)]
    close_delay: u64,
    /// Opts into anchored scale and fade. Nearby tooltips open immediately after the first.
    #[prop(optional)] animated: bool,
    /// Lets the tooltip lean toward the pointer over its trigger.
    #[prop(optional)] follow_cursor: bool,
    /// Selects which axes follow the pointer. Overrides `follow_cursor` when supplied.
    #[prop(optional, into)] cursor_follow: MaybeProp<CursorFollow>,
    children: Children,
) -> impl IntoView {
    let tip = TooltipCtx {
        open: open.unwrap_or_else(|| RwSignal::new(false)),
        id: StoredValue::new(format!("tooltip-{}", NEXT_ID.fetch_add(1, Ordering::Relaxed))),
        timer: StoredValue::new(None),
        delay,
        close_delay,
        animated,
        warm: RwSignal::new(false),
        cursor_follow: Signal::derive(move || cursor_follow.get().unwrap_or(if follow_cursor { CursorFollow::Both } else { CursorFollow::Off })),
        offset: RwSignal::new((0.0, 0.0)),
        group: if animated { use_context::<TooltipGroupCtx>() } else { None },
        node: NodeRef::new(),
        handoff: StoredValue::new(None),
    };
    let escape = window_event_listener(ev::keydown, move |ev| {
        if ev.key() == "Escape" && tip.open.get_untracked() {
            tip.after(0, false);
        }
    });
    on_cleanup(move || {
        escape.remove();
        if let Some(Some(timer)) = tip.timer.try_get_value() { timer.clear(); }
    });
    provide_context(tip);
    children()
}

/// The control the tooltip describes: a Button with `variant`, or without
/// one a focusable `<span>`, which suits a wrapper around a disabled button.
#[component]
pub fn TooltipTrigger(
    #[prop(optional)] variant: Option<Variant>,
    #[prop(optional)] size: Size,
    #[prop(optional, into)] class: String,
    children: Children,
) -> impl IntoView {
    let tip = expect_context::<TooltipCtx>();
    let anchor = format!("anchor-name: --{}", tip.id.get_value());
    let described = move || tip.open.get().then(|| tip.id.get_value());
    // Touch has no hover.
    let enter = move |ev: ev::PointerEvent| {
        if ev.pointer_type() != "touch" {
            tip.after(tip.hover_delay(true), true);
        }
    };
    let follow = move |event: ev::PointerEvent| {
        if tip.cursor_follow.get_untracked() != CursorFollow::Off {
            if let Some(offset) = super::hover_card::pointer_offset(&event) {
                tip.offset.set(offset);
            }
        }
    };
    let leave = move |_: ev::PointerEvent| {
        tip.offset.set((0.0, 0.0));
        tip.after(tip.hover_delay(false), false);
    };
    let group_id = tip.group.map(|group| group.id.get_value());
    let blur = move |event: ev::FocusEvent| {
        let adjacent = tip.group.is_some_and(|group| {
            event.related_target()
                .and_then(|target| target.dyn_into::<web_sys::Element>().ok())
                .and_then(|target| target.get_attribute("data-tooltip-group-trigger"))
                .is_some_and(|next| next == group.id.get_value())
        });
        tip.after(u64::from(adjacent), false);
    };
    match variant {
        Some(variant) => view! {
            <Button
                variant=variant
                size=size
                class=class
                attr:data-slot="tooltip-trigger"
                attr:data-tooltip-group-trigger=group_id
                attr:aria-describedby=described
                attr:style=anchor
                on:pointerenter=enter
                on:pointermove=follow
                on:pointerleave=leave
                on:focus=move |_| tip.after(0, true)
                on:blur=blur
                on:click=move |_| tip.after(0, false)
            >
                {children()}
            </Button>
        }
        .into_any(),
        None => view! {
            <span
                tabindex="0"
                data-slot="tooltip-trigger"
                data-tooltip-group-trigger=group_id
                aria-describedby=described
                class=format!("inline-flex rounded-control outline-none focus-visible:ring-3 focus-visible:ring-ring/50 {class}")
                style=anchor
                on:pointerenter=enter
                on:pointermove=follow
                on:pointerleave=leave
                on:focus=move |_| tip.after(0, true)
                on:blur=blur
            >
                {children()}
            </span>
        }
        .into_any(),
    }
}

/// The label, with an arrow toward the trigger. It sits in the top layer and
/// flips to the other side when there isn't room.
#[component]
pub fn TooltipContent(
    /// The side of the trigger it opens on, `Top` by default.
    #[prop(default = Side::Top)]
    side: Side,
    #[prop(optional, into)] class: String,
    children: Children,
) -> impl IntoView {
    let tip = expect_context::<TooltipCtx>();
    let node = tip.node;
    let placed = RwSignal::new(side);
    Effect::new(move |_| {
        let open = tip.open.get();
        let Some(el) = node.get() else { return };
        if open {
            let _ = el.remove_attribute("data-tooltip-handoff-away");
            let from = tip.handoff.get_value();
            if from.is_some() {
                let _ = el.set_attribute("data-tooltip-handoff", "pending");
            } else {
                let _ = el.remove_attribute("data-tooltip-handoff");
            }
            let rtl = window()
                .get_computed_style(&el)
                .ok()
                .flatten()
                .and_then(|s| s.get_property_value("direction").ok())
                .is_some_and(|d| d == "rtl");
            placed.set(match (side, rtl) {
                (Side::InlineStart, false) | (Side::InlineEnd, true) => Side::Left,
                (Side::InlineStart, true) | (Side::InlineEnd, false) => Side::Right,
                (side, _) => side,
            });
            let _ = el.show_popover();
            if let Some(from) = from {
                from.handoff(el.as_ref());
                tip.handoff.set_value(None);
            }
        } else {
            let _ = el.hide_popover();
        }
    });
    let class = move || {
        let place = match placed.get() {
            Side::Bottom => "mt-1 [position-area:bottom] [position-try-fallbacks:flip-block]",
            Side::Left => "mr-1 [position-area:left] [position-try-fallbacks:flip-inline]",
            Side::Right => "ml-1 [position-area:right] [position-try-fallbacks:flip-inline]",
            _ => "mb-1 [position-area:top] [position-try-fallbacks:flip-block]",
        };
        merge(
            &format!(
                "z-50 m-0 inline-flex w-fit max-w-xs items-center gap-1.5 overflow-visible rounded-[8px] border-0 bg-foreground px-3 py-1.5 text-xs text-background has-data-[slot=kbd]:pe-1.5 {place}",
            ),
            &class,
        )
    };
    let arrow = move || match placed.get() {
        Side::Bottom => "left-1/2 -top-[3px] -translate-x-1/2",
        Side::Left => "top-1/2 -right-[3px] -translate-y-1/2",
        Side::Right => "top-1/2 -left-[3px] -translate-y-1/2",
        _ => "left-1/2 -bottom-[3px] -translate-x-1/2",
    };
    view! {
        <div
            node_ref=node
            id=tip.id.get_value()
            popover="manual"
            role="tooltip"
            data-slot="tooltip-content"
            data-overlay-motion=tip.animated.then_some(if tip.group.is_some() { "tooltip-group" } else { "tooltip" })
            data-overlay-warm=move || tip.warm.get().then_some("")
            data-overlay-follow=move || tip.cursor_follow.get().attr()
            data-tooltip-arrow-motion=move || tip.group.filter(|group| group.animate_arrow.get()).map(|_| "")
            class=class
            style:position-anchor=format!("--{}", tip.id.get_value())
            style:--overlay-follow=move || {
                let (x, y) = tip.cursor_follow.get().apply(tip.offset.get());
                format!("{x}px {y}px")
            }
            on:animationend=move |ev: ev::AnimationEvent| {
                if ev.animation_name() == "kiln-tooltip-surface" {
                    if let Some(el) = node.get_untracked() {
                        let _ = el.remove_attribute("data-tooltip-handoff");
                    }
                }
            }
        >
            {if tip.group.is_some() {
                view! { <span data-slot="tooltip-label" class="inline-flex items-center gap-1.5">{children()}</span> }.into_any()
            } else {
                children()
            }}
            <div
                aria-hidden="true"
                data-slot="tooltip-arrow"
                class=move || format!("absolute -z-10 size-2.5 rotate-45 rounded-[2px] bg-foreground {}", arrow())
            />
        </div>
    }
}
