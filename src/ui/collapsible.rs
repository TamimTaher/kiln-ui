//! A button that shows or hides one section, such as an order's details or a
//! form's advanced fields.

use super::button::{Button, Size, Variant};
use super::class::merge;
use super::dialog::scoped;
use super::dropdown_menu::next_id;
use leptos::prelude::*;

#[derive(Clone, Copy)]
struct CollapsibleCtx {
    open: RwSignal<bool>,
    on_open_change: Option<Callback<bool>>,
    id: StoredValue<String>,
    disabled: bool,
    animated: bool,
    duration_ms: u32,
}

/// Holds whether the section is open. While it is, the element carries
/// `data-open`, so a class such as `data-open:bg-muted` can follow it.
#[component]
pub fn Collapsible(
    /// Whether it is open, when you keep that.
    #[prop(optional, into)]
    open: Option<RwSignal<bool>>,
    /// Called with the new state when the trigger is activated.
    #[prop(optional, into)]
    on_open_change: Option<Callback<bool>>,
    /// Whether it starts open, when you don't keep `open`.
    #[prop(optional)]
    default_open: bool,
    #[prop(optional)] disabled: bool,
    /// Animates the panel while keeping its children mounted.
    #[prop(optional)] animated: bool,
    /// Duration of an animated expansion or collapse.
    #[prop(default = 350)] duration_ms: u32,
    #[prop(optional, into)] class: String,
    children: Children,
) -> impl IntoView {
    let ctx = CollapsibleCtx {
        open: open.unwrap_or_else(|| RwSignal::new(default_open)),
        on_open_change,
        id: StoredValue::new(next_id("collapsible")),
        disabled,
        animated,
        duration_ms,
    };
    view! {
        <div
            data-slot="collapsible"
            data-open=move || ctx.open.get().then_some("")
            data-closed=move || (!ctx.open.get()).then_some("")
            data-disabled=ctx.disabled.then_some("")
            class=merge("group/collapsible min-w-0", &class)
        >
            {scoped(move || provide_context(ctx), children)}
        </div>
    }
}

/// The button that opens and closes the section: a plain `<button>`, or a
/// Button when you give it a `variant`. Name it: an icon alone needs
/// `attr:aria-label` or hidden text.
#[component]
pub fn CollapsibleTrigger(
    #[prop(optional)] variant: Option<Variant>,
    #[prop(optional)] size: Size,
    #[prop(optional, into)] class: String,
    children: Children,
) -> impl IntoView {
    let ctx = expect_context::<CollapsibleCtx>();
    let content = format!("{}-content", ctx.id.get_value());
    let expanded = move || ctx.open.get().to_string();
    let panel_open = move || ctx.open.get().then_some("");
    let toggle = move |ev: leptos::ev::MouseEvent| {
        if ctx.disabled || ev.default_prevented() {
            return;
        }
        let open = !ctx.open.get_untracked();
        ctx.open.set(open);
        if let Some(on_open_change) = ctx.on_open_change {
            on_open_change.run(open);
        }
    };
    match variant {
        Some(variant) => view! {
            <Button
                variant=variant
                size=size
                class=class
                disabled=ctx.disabled
                attr:data-slot="collapsible-trigger"
                attr:data-panel-open=panel_open
                attr:aria-expanded=expanded
                attr:aria-controls=content
                on:click=toggle
            >
                {children()}
            </Button>
        }
        .into_any(),
        None => view! {
            <button
                type="button"
                data-slot="collapsible-trigger"
                data-panel-open=panel_open
                aria-expanded=expanded
                aria-controls=content
                disabled=ctx.disabled
                class=merge("rounded-sm focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-ring disabled:opacity-50", &class)
                on:click=toggle
            >
                {children()}
            </button>
        }
        .into_any(),
    }
}

/// The section, hidden while closed. It stays in the page, so fields inside
/// keep their values and stay in their form.
#[component]
pub fn CollapsibleContent(#[prop(optional, into)] class: String, children: Children) -> impl IntoView {
    let ctx = expect_context::<CollapsibleCtx>();
    let content = children();
    let root_class = if ctx.animated {
        "grid min-w-0 grid-rows-[0fr] overflow-hidden opacity-0 data-open:grid-rows-[1fr] data-open:opacity-100 motion-safe:blur-[2px] motion-safe:data-open:blur-none motion-safe:transition-[grid-template-rows,opacity,filter] motion-safe:duration-(--collapsible-duration) motion-safe:ease-out".to_string()
    } else { merge("min-w-0", &class) };
    view! {
        <div
            id=format!("{}-content", ctx.id.get_value())
            data-slot="collapsible-content"
            data-animated=ctx.animated.then_some("")
            data-open=move || ctx.open.get().then_some("")
            data-closed=move || (!ctx.open.get()).then_some("")
            hidden=move || !ctx.animated && !ctx.open.get()
            inert=move || ctx.animated && !ctx.open.get()
            style:--collapsible-duration=ctx.animated.then(|| format!("{}ms", ctx.duration_ms))
            class=root_class
        >
            {if ctx.animated {
                view! { <div class="min-h-0 overflow-hidden"><div class=class>{content}</div></div> }.into_any()
            } else { content.into_any() }}
        </div>
    }
}
