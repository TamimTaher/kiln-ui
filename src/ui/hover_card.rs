//! A card that opens while the pointer rests on a link, such as the profile
//! behind a username, and stays up while the pointer moves into it.

use super::button::{Button, Variant};
use super::class::merge;
use leptos::ev;
use leptos::html;
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;

static NEXT_ID: AtomicUsize = AtomicUsize::new(0);

/// The side of the trigger the card opens on. `InlineStart` and `InlineEnd`
/// follow the reading direction.
#[derive(Clone, Copy, Default, PartialEq)]
pub enum Side {
    Top,
    #[default]
    Bottom,
    Left,
    Right,
    InlineStart,
    InlineEnd,
}

/// The axes on which an overlay follows the pointer over its trigger.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum CursorFollow {
    #[default]
    Off,
    Both,
    X,
    Y,
}

impl CursorFollow {
    pub(super) fn attr(self) -> Option<&'static str> {
        match self {
            Self::Off => None,
            Self::Both => Some("both"),
            Self::X => Some("x"),
            Self::Y => Some("y"),
        }
    }

    pub(super) fn apply(self, (x, y): (f64, f64)) -> (f64, f64) {
        match self {
            Self::Off => (0.0, 0.0),
            Self::Both => (x, y),
            Self::X => (x, 0.0),
            Self::Y => (0.0, y),
        }
    }
}

#[derive(Clone, Copy)]
struct HoverCardCtx {
    open: RwSignal<bool>,
    id: StoredValue<String>,
    timer: StoredValue<Option<TimeoutHandle>>,
    /// The trigger's open and close delays, in milliseconds.
    delays: StoredValue<(u64, u64)>,
    animated: bool,
    cursor_follow: Signal<CursorFollow>,
    offset: RwSignal<(f64, f64)>,
}

pub(super) fn pointer_offset(event: &ev::PointerEvent) -> Option<(f64, f64)> {
    if event.pointer_type() == "touch" {
        return None;
    }
    let target = event.current_target()?.dyn_into::<web_sys::Element>().ok()?;
    let rect = target.get_bounding_client_rect();
    Some((
        (f64::from(event.client_x()) - rect.left() - rect.width() / 2.0) * 0.5,
        (f64::from(event.client_y()) - rect.top() - rect.height() / 2.0) * 0.5,
    ))
}

impl HoverCardCtx {
    /// Opens or closes the card after `ms`, dropping any change still
    /// waiting.
    fn after(self, ms: u64, open: bool) {
        if let Some(timer) = self.timer.get_value() {
            timer.clear();
        }
        let timer = set_timeout_with_handle(move || self.open.set(open), Duration::from_millis(ms)).ok();
        self.timer.set_value(timer);
    }

    fn hold(self) {
        if let Some(timer) = self.timer.get_value() {
            timer.clear();
        }
    }
}

/// Holds whether the card is open. Escape closes it.
#[component]
pub fn HoverCard(
    /// Whether it is open, when you keep that.
    #[prop(optional, into)]
    open: Option<RwSignal<bool>>,
    /// Opts into the anchored scale and fade.
    #[prop(optional)] animated: bool,
    /// Lets the card lean toward the pointer as it crosses the trigger.
    #[prop(optional)] follow_cursor: bool,
    /// Selects which axes follow the pointer. Overrides `follow_cursor` when supplied.
    #[prop(optional, into)] cursor_follow: MaybeProp<CursorFollow>,
    children: Children,
) -> impl IntoView {
    let card = HoverCardCtx {
        open: open.unwrap_or_else(|| RwSignal::new(false)),
        id: StoredValue::new(format!("hover-card-{}", NEXT_ID.fetch_add(1, Ordering::Relaxed))),
        timer: StoredValue::new(None),
        delays: StoredValue::new((600, 300)),
        animated,
        cursor_follow: Signal::derive(move || cursor_follow.get().unwrap_or(if follow_cursor { CursorFollow::Both } else { CursorFollow::Off })),
        offset: RwSignal::new((0.0, 0.0)),
    };
    let escape = window_event_listener(ev::keydown, move |ev| {
        if ev.key() == "Escape" && card.open.get_untracked() {
            card.hold();
            card.open.set(false);
        }
    });
    on_cleanup(move || escape.remove());
    provide_context(card);
    children()
}

/// The link the card previews. It is an `<a>`, or a Button when you give it
/// a `variant`. Pointer rest or keyboard focus opens the card after `delay`.
#[component]
pub fn HoverCardTrigger(
    #[prop(optional, into)] href: Option<String>,
    /// Draws it as a Button with this look instead of a link.
    #[prop(optional)]
    variant: Option<Variant>,
    /// Milliseconds before it opens.
    #[prop(default = 600)]
    delay: u64,
    /// Milliseconds before it closes once the pointer leaves.
    #[prop(default = 300)]
    close_delay: u64,
    #[prop(optional, into)] class: String,
    children: Children,
) -> impl IntoView {
    let card = expect_context::<HoverCardCtx>();
    card.delays.set_value((delay, close_delay));
    let anchor = format!("anchor-name: --{}", card.id.get_value());
    // Touch has no hover: a tap follows the link.
    let enter = move |ev: ev::PointerEvent| {
        if ev.pointer_type() != "touch" {
            card.after(delay, true);
        }
    };
    let follow = move |event: ev::PointerEvent| {
        if card.cursor_follow.get_untracked() != CursorFollow::Off {
            if let Some(offset) = pointer_offset(&event) {
                card.offset.set(offset);
            }
        }
    };
    let leave = move |_: ev::PointerEvent| {
        card.offset.set((0.0, 0.0));
        card.after(close_delay, false);
    };
    match variant {
        Some(variant) => view! {
            <Button
                variant=variant
                class=class
                attr:data-slot="hover-card-trigger"
                attr:style=anchor
                on:pointerenter=enter
                on:pointermove=follow
                on:pointerleave=leave
                on:focus=move |_| card.after(delay, true)
                on:blur=move |_| card.after(0, false)
            >
                {children()}
            </Button>
        }
        .into_any(),
        None => view! {
            <a
                href=href
                data-slot="hover-card-trigger"
                class=class
                style=anchor
                on:pointerenter=enter
                on:pointermove=follow
                on:pointerleave=leave
                on:focus=move |_| card.after(delay, true)
                on:blur=move |_| card.after(0, false)
            >
                {children()}
            </a>
        }
        .into_any(),
    }
}

/// The card, placed against the trigger and flipped when it would leave the
/// screen. It sits in the top layer, above the page.
#[component]
pub fn HoverCardContent(
    #[prop(optional)] side: Side,
    #[prop(optional, into)] class: String,
    children: Children,
) -> impl IntoView {
    let card = expect_context::<HoverCardCtx>();
    let node = NodeRef::<html::Div>::new();
    // `InlineStart` and `InlineEnd` become a physical side as it opens.
    let placed = RwSignal::new(side);
    Effect::new(move |_| {
        let open = card.open.get();
        let Some(el) = node.get() else { return };
        if open {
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
        } else {
            let _ = el.hide_popover();
        }
    });
    let class = move || {
        let place = match placed.get() {
            Side::Top => "mb-1 [position-area:top] [position-try-fallbacks:flip-block]",
            Side::Left => "mr-1 [position-area:left] [position-try-fallbacks:flip-inline]",
            Side::Right => "ml-1 [position-area:right] [position-try-fallbacks:flip-inline]",
            _ => "mt-1 [position-area:bottom] [position-try-fallbacks:flip-block]",
        };
        merge(
            &format!(
                "z-50 m-0 w-64 max-w-[min(18rem,calc(100vw-2rem))] overflow-visible rounded-[10px] border-0 bg-card p-2.5 text-sm text-foreground shadow-md ring-1 ring-foreground/10 outline-hidden {place}",
            ),
            &class,
        )
    };
    view! {
        <div
            node_ref=node
            popover="manual"
            data-slot="hover-card-content"
            data-overlay-motion=card.animated.then_some("spring")
            data-overlay-follow=move || card.cursor_follow.get().attr()
            data-side=move || match placed.get() {
                Side::Top => "top",
                Side::Left => "left",
                Side::Right => "right",
                _ => "bottom",
            }
            class=class
            style=move || {
                let (x, y) = card.cursor_follow.get().apply(card.offset.get());
                format!("position-anchor: --{}; --overlay-follow: {x}px {y}px", card.id.get_value())
            }
            on:pointerenter=move |_| card.hold()
            on:pointerleave=move |_| card.after(card.delays.get_value().1, false)
        >
            {children()}
        </div>
    }
}
