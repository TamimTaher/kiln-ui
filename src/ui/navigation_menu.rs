//! A site header's row of links, some opening a panel of related pages.

use super::class::merge;
use super::dialog::scoped;
use super::dropdown_menu::{next_id, overlay_handoff_from, overlay_handoff_to, OverlayBounds};
use super::icon::Icon;
use super::popover::is_rtl;
use leptos::html;
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use std::time::Duration;

const CHEVRON_DOWN: &str = "M6 9l6 6 6-6";

/// The look of a top-level trigger, for a plain link in the bar too.
pub const NAVIGATION_MENU_TRIGGER: &str = "group/navigation-menu-trigger inline-flex h-9 w-max items-center justify-center rounded-lg px-2.5 py-1.5 text-sm font-medium outline-none hover:bg-muted focus:bg-muted focus-visible:outline-1 focus-visible:ring-3 focus-visible:ring-ring/50 disabled:pointer-events-none disabled:opacity-50 data-open:bg-muted/50 data-open:hover:bg-muted data-open:focus:bg-muted";

#[derive(Clone, Copy)]
struct MenuCtx {
    /// The open item's id.
    open: RwSignal<Option<String>>,
    timer: StoredValue<Option<TimeoutHandle>>,
    animated: bool,
    handoff: StoredValue<Option<OverlayBounds>>,
}

impl MenuCtx {
    fn set_open(self, item: Option<String>) {
        if self.animated {
            let previous = self.open.get_untracked();
            let from = previous.filter(|old| item.as_ref().is_some_and(|next| old != next))
                .and_then(|old| document().get_element_by_id(&format!("{old}-content")))
                .and_then(|el| overlay_handoff_from(&el));
            self.handoff.set_value(from);
        }
        self.open.set(item);
    }

    /// Opens `item` (or closes, with `None`) after `ms`, dropping any change
    /// still waiting.
    fn after(self, ms: u64, item: Option<String>) {
        if let Some(t) = self.timer.get_value() {
            t.clear();
        }
        let timer = set_timeout_with_handle(move || self.set_open(item), Duration::from_millis(ms)).ok();
        self.timer.set_value(timer);
    }

    fn hold(self) {
        if let Some(t) = self.timer.get_value() {
            t.clear();
        }
    }
}

#[derive(Clone, Copy)]
struct ItemCtx(StoredValue<String>);

fn focusables(root: &web_sys::Element, selector: &str) -> Vec<web_sys::HtmlElement> {
    let Ok(list) = root.query_selector_all(selector) else { return Vec::new() };
    (0..list.length()).filter_map(|i| list.item(i)?.dyn_into::<web_sys::HtmlElement>().ok()).collect()
}

/// The `nav` landmark. Name it with `label` when the page has a second nav.
#[component]
pub fn NavigationMenu(
    #[prop(optional, into)] label: Option<String>,
    /// Opts into panel motion and staggered links.
    #[prop(optional)] animated: bool,
    #[prop(optional, into)] class: String,
    children: Children,
) -> impl IntoView {
    let ctx = MenuCtx { open: RwSignal::new(None), timer: StoredValue::new(None), animated, handoff: StoredValue::new(None) };
    let node = NodeRef::<html::Nav>::new();
    let escape = window_event_listener(leptos::ev::keydown, move |ev| {
        if ev.key() != "Escape" {
            return;
        }
        let Some(id) = ctx.open.get_untracked() else { return };
        ctx.open.set(None);
        if let Some(trigger) = document().get_element_by_id(&format!("{id}-trigger")).and_then(|t| t.dyn_into::<web_sys::HtmlElement>().ok()) {
            let _ = trigger.focus();
        }
    });
    on_cleanup(move || escape.remove());
    // The arrow keys move along the bar, stopping at its ends, or between
    // the links of an open panel.
    let keydown = move |ev: web_sys::KeyboardEvent| {
        let Some(nav) = node.get_untracked() else { return };
        let active = document().active_element();
        let key = ev.key();
        if let Some(panel) = active.as_ref().and_then(|a| a.closest("[data-slot='navigation-menu-content']").ok().flatten()) {
            let links = focusables(&panel, "a[href], button:not([disabled])");
            let Some(at) = links.iter().position(|l| active.as_ref() == Some(l)) else { return };
            let to = match key.as_str() {
                "ArrowDown" | "ArrowRight" => (at + 1).min(links.len() - 1),
                "ArrowUp" | "ArrowLeft" => at.saturating_sub(1),
                _ => return,
            };
            ev.prevent_default();
            let _ = links[to].focus();
            return;
        }
        let bar = focusables(&nav, "[data-slot='navigation-menu-list'] > li > button, [data-slot='navigation-menu-list'] > li > a");
        let Some(at) = bar.iter().position(|l| active.as_ref() == Some(l)) else { return };
        let (next, prev) = if is_rtl(&nav) { ("ArrowLeft", "ArrowRight") } else { ("ArrowRight", "ArrowLeft") };
        let to = match key.as_str() {
            k if k == next => (at + 1).min(bar.len() - 1),
            k if k == prev => at.saturating_sub(1),
            _ => return,
        };
        ev.prevent_default();
        let _ = bar[to].focus();
    };
    view! {
        <nav
            node_ref=node
            aria-label=label
            data-slot="navigation-menu"
            class=merge("group/navigation-menu relative flex max-w-max flex-1 items-center justify-center", &class)
            on:keydown=keydown
        >
            {scoped(move || provide_context(ctx), children)}
        </nav>
    }
}

/// The row of items.
#[component]
pub fn NavigationMenuList(#[prop(optional, into)] class: String, children: Children) -> impl IntoView {
    view! {
        <ul data-slot="navigation-menu-list" class=merge("group flex flex-1 list-none items-center justify-center gap-0", &class)>
            {children()}
        </ul>
    }
}

/// One item: a trigger with its panel, or a plain link.
#[component]
pub fn NavigationMenuItem(#[prop(optional, into)] class: String, children: Children) -> impl IntoView {
    let ctx = expect_context::<MenuCtx>();
    let item = ItemCtx(StoredValue::new(next_id("nav-menu")));
    let id = item.0.get_value();
    let mine = move || ctx.open.with(|o| item.0.with_value(|i| o.as_ref() == Some(i)));
    // Leaving the item closes its panel after a short pause, so the
    // pointer can cross the gap to the panel.
    let leave = move |ev: web_sys::PointerEvent| {
        if ev.pointer_type() != "touch" && mine() {
            ctx.after(200, None);
        }
    };
    let focusout = move |ev: web_sys::FocusEvent| {
        let Some(li) = ev.current_target().and_then(|t| t.dyn_into::<web_sys::Element>().ok()) else { return };
        let inside = ev.related_target().and_then(|t| t.dyn_into::<web_sys::Node>().ok()).is_some_and(|t| li.contains(Some(&t)));
        if !inside && mine() {
            ctx.open.set(None);
        }
    };
    view! {
        <li
            data-slot="navigation-menu-item"
            style=format!("anchor-name: --{id}")
            class=merge("relative", &class)
            on:pointerleave=leave
            on:pointerenter=move |_| {
                if mine() {
                    ctx.hold();
                }
            }
            on:focusout=focusout
        >
            {scoped(move || provide_context(item), children)}
        </li>
    }
}

/// Opens its item's panel: on hover after a short delay, on a press, or
/// with ArrowDown.
#[component]
pub fn NavigationMenuTrigger(#[prop(optional, into)] class: String, children: Children) -> impl IntoView {
    let ctx = expect_context::<MenuCtx>();
    let ItemCtx(id) = expect_context::<ItemCtx>();
    let open = move || ctx.open.with(|o| id.with_value(|i| o.as_ref() == Some(i)));
    let first_link = move || {
        let panel = document().get_element_by_id(&format!("{}-content", id.get_value()))?;
        focusables(&panel, "a[href], button:not([disabled])").into_iter().next()
    };
    view! {
        <button
            type="button"
            id=format!("{}-trigger", id.get_value())
            aria-expanded=move || open().to_string()
            aria-controls=format!("{}-content", id.get_value())
            data-slot="navigation-menu-trigger"
            data-open=move || open().then_some("")
            class=merge(&format!("{NAVIGATION_MENU_TRIGGER} group"), &class)
            on:pointerenter=move |ev: web_sys::PointerEvent| {
                if ev.pointer_type() != "touch" {
                    ctx.after(50, Some(id.get_value()));
                }
            }
            on:click=move |_| {
                ctx.hold();
                ctx.set_open(if open() { None } else { Some(id.get_value()) });
            }
            on:keydown=move |ev: web_sys::KeyboardEvent| {
                if ev.key() == "ArrowDown" {
                    ev.prevent_default();
                    ev.stop_propagation();
                    ctx.set_open(Some(id.get_value()));
                    request_animation_frame(move || {
                        if let Some(link) = first_link() {
                            let _ = link.focus();
                        }
                    });
                }
            }
        >
            {children()}
            " "
            <span class="relative top-px ms-1 flex group-data-open/navigation-menu-trigger:rotate-180 [&_svg]:size-3">
                <Icon d=CHEVRON_DOWN />
            </span>
        </button>
    }
}

/// The panel under a trigger, lined up with its start edge 8 pixels below.
#[component]
pub fn NavigationMenuContent(#[prop(optional, into)] class: String, children: Children) -> impl IntoView {
    let ctx = expect_context::<MenuCtx>();
    let ItemCtx(id) = expect_context::<ItemCtx>();
    let node = NodeRef::<html::Div>::new();
    Effect::new(move |_| {
        let want = ctx.open.with(|o| id.with_value(|i| o.as_ref() == Some(i)));
        let Some(el) = node.get() else { return };
        if el.matches(":popover-open").unwrap_or(false) != want {
            if want {
                let _ = el.remove_attribute("data-overlay-handoff-away");
                let from = ctx.handoff.get_value();
                if from.is_some() {
                    let _ = el.set_attribute("data-overlay-handoff", "pending");
                    let _ = el.set_attribute("data-overlay-handed-off", "");
                } else {
                    let _ = el.remove_attribute("data-overlay-handoff");
                    let _ = el.remove_attribute("data-overlay-handed-off");
                }
                let _ = el.show_popover();
                if let Some(from) = from {
                    overlay_handoff_to(el.as_ref(), from);
                    ctx.handoff.set_value(None);
                }
            } else {
                let _ = el.hide_popover();
            }
        }
    });
    view! {
        <div
            node_ref=node
            id=format!("{}-content", id.get_value())
            popover="manual"
            data-slot="navigation-menu-content"
            data-overlay-motion=ctx.animated.then_some("menu")
            style=format!("position-anchor: --{}", id.get_value())
            class=merge(
                "m-0 mt-2 h-auto w-auto max-w-[calc(100dvw-1rem)] overflow-hidden rounded-lg border-0 bg-card p-1 text-foreground shadow ring-1 ring-foreground/10 [position-area:bottom_span-right] rtl:[position-area:bottom_span-left] [position-try-fallbacks:flip-inline,bottom]",
                &class,
            )
            on:pointerenter=move |_| ctx.hold()
            on:pointerleave=move |_| ctx.after(200, None)
            on:animationend=move |event: leptos::ev::AnimationEvent| {
                if event.animation_name() == "kiln-overlay-handoff" {
                    if let Some(el) = node.get_untracked() {
                        let _ = el.remove_attribute("data-overlay-handoff");
                    }
                }
            }
            on:click=move |ev: web_sys::MouseEvent| {
                // Choosing a link closes the panel.
                let on_link = ev.target().and_then(|t| t.dyn_into::<web_sys::Element>().ok()).and_then(|t| t.closest("a[href]").ok().flatten()).is_some();
                if on_link {
                    ctx.open.set(None);
                }
            }
        >
            {children()}
        </div>
    }
}

/// A link, in a panel or straight in the bar. In the bar, pass
/// `NAVIGATION_MENU_TRIGGER` as its class.
#[component]
pub fn NavigationMenuLink(#[prop(into)] href: String, #[prop(optional, into)] class: String, children: Children) -> impl IntoView {
    view! {
        <a
            href=href
            data-slot="navigation-menu-link"
            data-overlay-row=""
            class=merge(
                "flex items-center gap-2 rounded-lg p-2 text-sm outline-none hover:bg-muted focus:bg-muted focus-visible:outline-1 focus-visible:ring-3 focus-visible:ring-ring/50 in-data-[slot=navigation-menu-content]:rounded-md [&_svg]:size-4",
                &class,
            )
        >
            {children()}
        </a>
    }
}
