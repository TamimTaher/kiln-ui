//! A panel that opens beside the button that pressed it, for a short note or
//! a quick edit. The browser's Popover API opens it, closes it on Escape or a
//! press outside, and CSS anchor positioning places it.

use super::button::{Button, Size, Variant};
use super::class::merge;
use super::dialog::scoped;
use leptos::html;
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use std::sync::atomic::{AtomicUsize, Ordering};

pub use super::hover_card::Side;

static NEXT_ID: AtomicUsize = AtomicUsize::new(0);

fn next_id() -> String {
    format!("popover-{}", NEXT_ID.fetch_add(1, Ordering::Relaxed))
}

/// Which edge of the trigger the panel lines up with. `Start` and `End`
/// follow the reading direction.
#[derive(Clone, Copy, Default, PartialEq)]
pub enum Align {
    #[default]
    Start,
    Center,
    End,
}

/// Whether `el` lays out right to left.
pub(super) fn is_rtl(el: &web_sys::Element) -> bool {
    window()
        .get_computed_style(el)
        .ok()
        .flatten()
        .and_then(|s| s.get_property_value("direction").ok())
        .is_some_and(|d| d == "rtl")
}

/// `side` and `align` as physical edges: `InlineStart` and `InlineEnd`
/// become left or right, and along a top or bottom edge the start of the
/// line is on the right in right-to-left text.
pub(super) fn physical(side: Side, align: Align, rtl: bool) -> (Side, Align) {
    let side = match (side, rtl) {
        (Side::InlineStart, false) | (Side::InlineEnd, true) => Side::Left,
        (Side::InlineStart, true) | (Side::InlineEnd, false) => Side::Right,
        (side, _) => side,
    };
    let align = match (align, rtl && matches!(side, Side::Top | Side::Bottom)) {
        (Align::Start, true) => Align::End,
        (Align::End, true) => Align::Start,
        (align, _) => align,
    };
    (side, align)
}

/// The anchor-positioning area for a physical side and alignment.
pub(super) fn area(side: Side, align: Align) -> &'static str {
    match (side, align) {
        (Side::Top, Align::Start) => "[position-area:top_span-right]",
        (Side::Top, Align::End) => "[position-area:top_span-left]",
        (Side::Top, _) => "[position-area:top]",
        (Side::Left, Align::Start) => "[position-area:left_span-bottom]",
        (Side::Left, Align::End) => "[position-area:left_span-top]",
        (Side::Left, _) => "[position-area:left]",
        (Side::Right, Align::Start) => "[position-area:right_span-bottom]",
        (Side::Right, Align::End) => "[position-area:right_span-top]",
        (Side::Right, _) => "[position-area:right]",
        (_, Align::Start) => "[position-area:bottom_span-right]",
        (_, Align::End) => "[position-area:bottom_span-left]",
        _ => "[position-area:bottom]",
    }
}

/// A 4px gap on the side facing the anchor.
pub(super) fn gap(side: Side) -> &'static str {
    match side {
        Side::Top => "mb-1",
        Side::Left => "mr-1",
        Side::Right => "ml-1",
        _ => "mt-1",
    }
}

#[derive(Clone, Copy)]
struct PopoverCtx {
    open: RwSignal<bool>,
    id: StoredValue<String>,
    animated: bool,
    /// Whether a PopoverTitle and a PopoverDescription are inside.
    named: StoredValue<(bool, bool)>,
}

impl PopoverCtx {
    fn part(self, part: &str) -> String {
        format!("{}-{part}", self.id.get_value())
    }
}

/// Holds whether the popover is open.
#[component]
pub fn Popover(
    /// Whether it is open, when you keep that.
    #[prop(optional, into)]
    open: Option<RwSignal<bool>>,
    /// Opts into a spring-like scale and fade.
    #[prop(optional)] animated: bool,
    children: Children,
) -> impl IntoView {
    let ctx = PopoverCtx {
        open: open.unwrap_or_else(|| RwSignal::new(false)),
        id: StoredValue::new(next_id()),
        named: StoredValue::new((false, false)),
        animated,
    };
    scoped(move || provide_context(ctx), children)
}

/// The button that opens the popover, or closes it when open.
#[component]
pub fn PopoverTrigger(
    #[prop(default = Variant::Outline)] variant: Variant,
    #[prop(optional)] size: Size,
    #[prop(optional, into)] class: String,
    children: Children,
) -> impl IntoView {
    let ctx = expect_context::<PopoverCtx>();
    let id = ctx.id.get_value();
    view! {
        <Button
            variant=variant
            size=size
            class=class
            attr:data-slot="popover-trigger"
            attr:popovertarget=id.clone()
            attr:aria-haspopup="dialog"
            attr:aria-expanded=move || ctx.open.get().to_string()
            attr:style=format!("anchor-name: --{id}")
        >
            {children()}
        </Button>
    }
}

/// The panel, placed against the trigger and flipped to the other side when
/// it would leave the screen. Focus moves to its first field as it opens.
#[component]
pub fn PopoverContent(
    #[prop(optional)] side: Side,
    #[prop(default = Align::Center)] align: Align,
    #[prop(optional, into)] class: String,
    children: Children,
) -> impl IntoView {
    let ctx = expect_context::<PopoverCtx>();
    let id = ctx.id.get_value();
    let node = NodeRef::<html::Div>::new();
    // `InlineStart`, `InlineEnd` and the alignment become physical as it opens.
    let placed = RwSignal::new((side, align));
    Effect::new(move |_| {
        let want = ctx.open.get();
        let Some(el) = node.get() else { return };
        if el.matches(":popover-open").unwrap_or(false) != want {
            let _ = if want { el.show_popover() } else { el.hide_popover() };
        }
    });
    let toggle = move |_| {
        let Some(el) = node.try_get_untracked().flatten() else { return };
        let is_open = el.matches(":popover-open").unwrap_or(false);
        let _ = ctx.open.try_set(is_open);
        if !is_open {
            return;
        }
        placed.set(physical(side, align, is_rtl(&el)));
        let field = el
            .query_selector("input:not([disabled]), select, textarea, button:not([disabled]), [href], [tabindex]:not([tabindex='-1'])")
            .ok()
            .flatten()
            .and_then(|f| f.dyn_into::<web_sys::HtmlElement>().ok());
        let _ = match field {
            Some(field) => field.focus(),
            None => el.focus(),
        };
    };
    // Tabbing past the last field leaves the panel, and closes it.
    let focusout = move |ev: web_sys::FocusEvent| {
        let (Some(el), Some(to)) = (node.try_get_untracked().flatten(), ev.related_target()) else { return };
        let Ok(to) = to.dyn_into::<web_sys::Element>() else { return };
        let trigger = ctx.id.try_get_value().is_some_and(|id| to.get_attribute("popovertarget").as_deref() == Some(&id));
        if !el.contains(Some(&to)) && !trigger {
            let _ = ctx.open.try_set(false);
        }
    };
    let class = move || {
        let (side, align) = placed.get();
        let flip = match side {
            Side::Left | Side::Right => "[position-try-fallbacks:flip-inline]",
            _ => "[position-try-fallbacks:flip-block]",
        };
        merge(
            &format!(
                "z-50 m-0 w-72 max-w-[calc(100vw-2rem)] flex-col gap-2.5 overflow-visible rounded-lg border-0 bg-card p-2.5 text-sm text-foreground shadow-md ring-1 ring-foreground/10 outline-hidden [&:popover-open]:flex {} {} {flip}",
                gap(side),
                area(side, align),
            ),
            &class,
        )
    };
    let body = children();
    let (titled, described) = ctx.named.get_value();
    view! {
        <div
            node_ref=node
            id=id.clone()
            popover="auto"
            role="dialog"
            tabindex="-1"
            data-slot="popover-content"
            data-overlay-motion=ctx.animated.then_some("spring")
            aria-labelledby=titled.then(|| ctx.part("title"))
            aria-describedby=described.then(|| ctx.part("description"))
            data-side=move || match placed.get().0 {
                Side::Top => "top",
                Side::Left => "left",
                Side::Right => "right",
                _ => "bottom",
            }
            style=format!("position-anchor: --{id}")
            class=class
            on:toggle=toggle
            on:focusout=focusout
        >
            {body}
        </div>
    }
}

/// Stacks a title over its description.
#[component]
pub fn PopoverHeader(#[prop(optional, into)] class: String, children: Children) -> impl IntoView {
    view! { <div data-slot="popover-header" class=merge("flex flex-col gap-0.5 text-sm", &class)>{children()}</div> }
}

/// The popover's name, an `<h2>`.
#[component]
pub fn PopoverTitle(#[prop(optional, into)] class: String, children: Children) -> impl IntoView {
    let ctx = expect_context::<PopoverCtx>();
    ctx.named.update_value(|n| n.0 = true);
    view! {
        <h2 id=ctx.part("title") data-slot="popover-title" class=merge("font-medium", &class)>
            {children()}
        </h2>
    }
}

/// A line under the title, announced as the popover's description.
#[component]
pub fn PopoverDescription(#[prop(optional, into)] class: String, children: Children) -> impl IntoView {
    let ctx = expect_context::<PopoverCtx>();
    ctx.named.update_value(|n| n.1 = true);
    view! {
        <p id=ctx.part("description") data-slot="popover-description" class=merge("text-muted-foreground", &class)>
            {children()}
        </p>
    }
}

/// A button that closes the popover.
#[component]
pub fn PopoverClose(
    #[prop(default = Variant::Outline)] variant: Variant,
    #[prop(optional)] size: Size,
    #[prop(optional, into)] class: String,
    children: Children,
) -> impl IntoView {
    let ctx = expect_context::<PopoverCtx>();
    view! {
        <Button
            variant=variant
            size=size
            class=class
            attr:data-slot="popover-close"
            on:click=move |_| ctx.open.set(false)
        >
            {children()}
        </Button>
    }
}

// ---------------------------------------------------------------------------
// PopoverButton: the trigger and panel in one, which Menu builds on.

/// The id of the panel a child of `PopoverButton` sits in. A child can close
/// it with `attr:popovertarget` set to this id and
/// `attr:popovertargetaction="hide"`.
#[derive(Clone)]
pub struct PopoverId(pub String);

// Opens below the trigger, and above it when there is no room.
const PANEL: &str = "m-0 mt-1.5 rounded-lg border border-border bg-background text-sm \
    text-foreground shadow-lg [position-try-fallbacks:flip-block]";

/// A trigger and its panel in one component, with no script: a second press,
/// a press elsewhere or Escape closes it. `Menu` is built on it.
#[component]
pub fn PopoverButton(
    /// Names the trigger and the panel for screen readers.
    #[prop(into)]
    label: String,
    /// What the trigger button shows.
    #[prop(into)]
    trigger: ViewFn,
    #[prop(default = Variant::Outline)] variant: Variant,
    #[prop(default = Size::Icon)] size: Size,
    #[prop(optional)] align: Align,
    #[prop(default = "dialog")] role: &'static str,
    /// Classes for the panel: its width and padding. `p-3` when left out.
    #[prop(into, default = "p-3".to_string())]
    class: String,
    children: Children,
) -> impl IntoView {
    let id = next_id();
    let anchor = format!("--{id}");
    provide_context(PopoverId(id.clone()));
    let area = match align {
        Align::Start => "[position-area:bottom_span-right]",
        Align::Center => "[position-area:bottom]",
        Align::End => "[position-area:bottom_span-left]",
    };
    view! {
        <Button
            variant=variant
            size=size
            attr:aria-label=label.clone()
            attr:popovertarget=id.clone()
            attr:style=format!("anchor-name: {anchor}")
        >
            {trigger.run()}
        </Button>
        <div
            popover="auto"
            id=id
            role=role
            aria-label=label
            style=format!("position-anchor: {anchor}")
            class=format!("{PANEL} {area} {class}")
        >
            {children()}
        </div>
    }
}
