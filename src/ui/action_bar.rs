//! A bar that floats at the bottom of the screen while something is
//! selected, with the count and the actions that apply to all of it.

use super::button::{Button, Size, Variant};
use super::class::merge;
use leptos::ev;
use leptos::html;
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;

/// Where on the bottom edge the bar sits.
#[derive(Clone, Copy, Default, PartialEq)]
pub enum Placement {
    BottomStart,
    #[default]
    Bottom,
    BottomEnd,
}

#[derive(Clone, Copy)]
struct ActionBarCtx {
    open: RwSignal<bool>,
    placement: Signal<Placement>,
    gutter: Signal<String>,
}

/// Holds whether the bar is open. Escape anywhere on the page closes it,
/// unless a dialog is open over it.
#[component]
pub fn ActionBar(
    /// Whether it is open, when you keep that: a selection, say.
    #[prop(optional, into)]
    open: Option<RwSignal<bool>>,
    #[prop(default = true)] close_on_escape: bool,
    #[prop(optional, into)] placement: MaybeProp<Placement>,
    /// The space between the bar and the bottom edge, `16px` when left out.
    #[prop(optional, into)]
    gutter: MaybeProp<String>,
    children: Children,
) -> impl IntoView {
    let ctx = ActionBarCtx {
        open: open.unwrap_or_else(|| RwSignal::new(false)),
        placement: Signal::derive(move || placement.get().unwrap_or_default()),
        gutter: Signal::derive(move || gutter.get().unwrap_or_else(|| "16px".into())),
    };
    if close_on_escape {
        let escape = window_event_listener(ev::keydown, move |ev| {
            // A dialog opened from the bar takes the key first.
            let dialog = document().query_selector("dialog:modal").ok().flatten();
            if ev.key() == "Escape" && !ev.default_prevented() && dialog.is_none() && ctx.open.get_untracked() {
                ev.prevent_default();
                ctx.open.set(false);
            }
        });
        on_cleanup(move || escape.remove());
    }
    provide_context(ctx);
    children()
}

/// A button that opens the bar, for a bar people open on purpose.
#[component]
pub fn ActionBarTrigger(
    #[prop(default = Variant::Outline)] variant: Variant,
    #[prop(optional, into)] class: String,
    children: Children,
) -> impl IntoView {
    let bar = expect_context::<ActionBarCtx>();
    view! {
        <Button
            variant=variant
            class=class
            attr:aria-expanded=move || bar.open.get().to_string()
            attr:data-slot="action-bar-trigger"
            on:click=move |_| bar.open.set(true)
        >
            {children()}
        </Button>
    }
}

// The controls the arrow keys move between.
const TOOLBAR_ITEMS: &str = "button:not(:disabled), a[href], input:not(:disabled), select:not(:disabled), textarea:not(:disabled), [tabindex]:not([tabindex='-1'])";

/// The bar, a `toolbar`. Give it an `aria-label` that says what its actions
/// apply to. It sits in the top layer, above the page.
#[component]
pub fn ActionBarContent(#[prop(optional, into)] class: String, children: Children) -> impl IntoView {
    let bar = expect_context::<ActionBarCtx>();
    let node = NodeRef::<html::Div>::new();
    Effect::new(move |_| {
        let open = bar.open.get();
        let Some(el) = node.get() else { return };
        let _ = if open { el.show_popover() } else { el.hide_popover() };
    });
    // Left and Right move through the controls and around the ends, Home and
    // End jump to the first and the last. Tab still stops on each one.
    let keydown = move |ev: ev::KeyboardEvent| {
        let Some(target) = ev.target().and_then(|t| t.dyn_into::<web_sys::HtmlElement>().ok()) else { return };
        let Some(bar) = ev.current_target().and_then(|t| t.dyn_into::<web_sys::Element>().ok()) else { return };
        if target.closest("input, select, textarea, [contenteditable]").ok().flatten().is_some() {
            return;
        }
        let Ok(list) = bar.query_selector_all(TOOLBAR_ITEMS) else { return };
        let items: Vec<web_sys::HtmlElement> = (0..list.length()).filter_map(|i| list.get(i)?.dyn_into().ok()).collect();
        let Some(at) = items.iter().position(|item| *item == target) else { return };
        let rtl = window().get_computed_style(&bar).ok().flatten().and_then(|s| s.get_property_value("direction").ok()).as_deref() == Some("rtl");
        let forward: isize = if rtl { -1 } else { 1 };
        let len = items.len() as isize;
        let to = match ev.key().as_str() {
            "ArrowRight" => at as isize + forward,
            "ArrowLeft" => at as isize - forward,
            "Home" => 0,
            "End" => len - 1,
            _ => return,
        };
        ev.prevent_default();
        let _ = items[to.rem_euclid(len) as usize].focus();
    };
    let justify = move || match bar.placement.get() {
        Placement::BottomStart => "justify-start",
        Placement::Bottom => "justify-center",
        Placement::BottomEnd => "justify-end",
    };
    view! {
        <div
            node_ref=node
            popover="manual"
            data-slot="action-bar-positioner"
            class=move || {
                format!(
                    "pointer-events-none inset-x-0 top-auto bottom-0 m-0 h-auto w-auto overflow-visible border-0 bg-transparent p-0 px-4 pb-[calc(var(--gutter)+env(safe-area-inset-bottom,0px))] text-foreground [&:popover-open]:flex {}",
                    justify(),
                )
            }
            style=move || format!("--gutter: {}", bar.gutter.get())
        >
            <div
                role="toolbar"
                data-slot="action-bar-content"
                class=merge(
                    "pointer-events-auto flex w-fit items-center gap-1 rounded-[14px] border border-border bg-card px-[calc(var(--space)+2px)] py-(--space) text-foreground shadow-lg/5 [--space:--spacing(2)]",
                    &class,
                )
                on:keydown=keydown
            >
                {children()}
            </div>
        </div>
    }
}

/// The count, announced to screen readers as it changes.
#[component]
pub fn ActionBarValue(
    #[prop(into)] count: Signal<usize>,
    /// Shown instead of the count.
    #[prop(optional, into)]
    label: Option<String>,
    #[prop(optional, into)] class: String,
) -> impl IntoView {
    view! {
        <span
            role="status"
            data-slot="action-bar-value"
            class=format!(
                "inline-flex h-5 shrink-0 items-center justify-center rounded-full bg-secondary px-2 text-sm font-medium tabular-nums text-secondary-foreground {class}",
            )
        >
            {move || label.clone().unwrap_or_else(|| count.get().to_string())}
        </span>
    }
}

/// A short upright line between parts of the bar.
#[component]
pub fn ActionBarSeparator(#[prop(optional, into)] class: String) -> impl IntoView {
    view! {
        <div
            role="separator"
            aria-orientation="vertical"
            data-slot="action-bar-separator"
            class=format!("mx-1 h-4 w-px shrink-0 bg-border {class}")
        />
    }
}

/// The actions.
#[component]
pub fn ActionBarBody(#[prop(optional, into)] class: String, children: Children) -> impl IntoView {
    view! {
        <div
            data-slot="action-bar-body"
            class=format!("flex items-center gap-1 [&_[data-slot=action-bar-separator]]:h-2 {class}")
        >
            {children()}
        </div>
    }
}

/// An icon button named Close that closes the bar, as Escape does.
#[component]
pub fn ActionBarClose(#[prop(optional, into)] class: String, children: Children) -> impl IntoView {
    let bar = expect_context::<ActionBarCtx>();
    view! {
        <Button
            variant=Variant::Ghost
            size=Size::Icon
            class=format!("opacity-64 hover:opacity-100 {class}")
            attr:aria-label="Close"
            attr:data-slot="action-bar-close"
            on:click=move |_| bar.open.set(false)
        >
            {children()}
        </Button>
    }
}
