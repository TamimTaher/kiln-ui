//! A phone app's tab bar: three to five sections along the bottom of the
//! screen, clear of the home indicator.

use super::class::merge;
use super::dialog::scoped;
use super::dropdown_menu::next_id;
use super::popover::is_rtl;
use leptos::html;
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;

#[derive(Clone, Copy)]
struct NavCtx {
    value: RwSignal<String>,
    manual: bool,
    id: StoredValue<String>,
}

impl NavCtx {
    fn part(self, part: &str, value: &str) -> String {
        format!("{}-{part}-{value}", self.id.get_value())
    }
}

/// Holds the open section.
#[component]
pub fn BottomNavigation(
    /// The open section's value, when you keep it.
    #[prop(optional, into)]
    value: Option<RwSignal<String>>,
    #[prop(optional, into)] default_value: String,
    /// The arrow keys only move focus; Enter opens a section.
    #[prop(optional)]
    manual: bool,
    #[prop(optional, into)] class: String,
    children: Children,
) -> impl IntoView {
    let ctx = NavCtx { value: value.unwrap_or_else(|| RwSignal::new(default_value)), manual, id: StoredValue::new(next_id("bottom-nav")) };
    view! {
        <div data-slot="bottom-navigation" class=merge("min-h-[calc(var(--spacing)*14+env(safe-area-inset-bottom,0px))] w-full", &class)>
            {scoped(move || provide_context(ctx), children)}
        </div>
    }
}

/// The bar, fixed to the bottom of the screen. Pass `class="static"` to keep
/// it in the flow, as inside a frame.
#[component]
pub fn BottomNavigationList(
    #[prop(into, default = "Main".to_string())] label: String,
    #[prop(optional, into)] class: String,
    children: Children,
) -> impl IntoView {
    let ctx = expect_context::<NavCtx>();
    let node = NodeRef::<html::Div>::new();
    let keydown = move |ev: web_sys::KeyboardEvent| {
        let Some(list) = node.get_untracked() else { return };
        let Ok(found) = list.query_selector_all("[role='tab']:not([data-disabled])") else { return };
        let items: Vec<web_sys::HtmlElement> = (0..found.length()).filter_map(|i| found.item(i)?.dyn_into().ok()).collect();
        let Some(at) = items.iter().position(|t| document().active_element().as_ref() == Some(t)) else { return };
        let (next, prev) = if is_rtl(&list) { ("ArrowLeft", "ArrowRight") } else { ("ArrowRight", "ArrowLeft") };
        let last = items.len() - 1;
        let to = match ev.key().as_str() {
            k if k == next => if at == last { 0 } else { at + 1 },
            k if k == prev => if at == 0 { last } else { at - 1 },
            "Home" => 0,
            "End" => last,
            _ => return,
        };
        ev.prevent_default();
        let item = &items[to];
        let _ = item.focus();
        if !ctx.manual {
            if let Some(value) = item.get_attribute("data-value") {
                ctx.value.set(value);
            }
        }
    };
    view! {
        <div
            node_ref=node
            role="tablist"
            aria-label=label
            data-slot="bottom-navigation-list"
            class=merge(
                "fixed inset-x-0 bottom-0 z-10 flex min-h-14 w-full shrink-0 items-center justify-around border-t border-border bg-background/60 pb-[env(safe-area-inset-bottom,0px)] backdrop-blur-sm",
                &class,
            )
            on:keydown=keydown
        >
            {children()}
        </div>
    }
}

/// One section's button, an icon over a short label. With `href` it is a
/// link that also opens the section.
#[component]
pub fn BottomNavigationItem(
    #[prop(into)] value: String,
    #[prop(optional)] disabled: bool,
    #[prop(optional, into)] href: Option<String>,
    #[prop(optional, into)] class: String,
    children: Children,
) -> impl IntoView {
    let ctx = expect_context::<NavCtx>();
    let value = StoredValue::new(value);
    let selected = move || ctx.value.with(|v| value.with_value(|mine| v == mine));
    let class = merge(
        "relative flex min-w-0 flex-1 cursor-pointer flex-col items-center justify-center gap-0.5 p-2 text-muted-foreground hover:text-foreground aria-selected:text-primary focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring focus-visible:ring-offset-2 focus-visible:ring-offset-background data-disabled:pointer-events-none data-disabled:opacity-64 [&_svg]:pointer-events-none [&_svg]:size-5 [&_svg]:shrink-0 has-data-[slot=bottom-navigation-item-label]:[&_svg]:size-4 pointer-coarse:after:absolute pointer-coarse:after:size-full pointer-coarse:after:min-h-11 pointer-coarse:after:min-w-11",
        &class,
    );
    let open = move |_| {
        if !disabled {
            ctx.value.set(value.get_value());
        }
    };
    let v = value.get_value();
    match href {
        Some(href) => view! {
            <a
                href=href
                role="tab"
                id=ctx.part("tab", &v)
                aria-controls=ctx.part("panel", &v)
                aria-selected=move || selected().to_string()
                tabindex=move || if selected() { "0" } else { "-1" }
                data-slot="bottom-navigation-item"
                data-value=v.clone()
                data-selected=move || selected().then_some("")
                data-disabled=disabled.then_some("")
                class=class
                on:click=open
            >
                {children()}
            </a>
        }
        .into_any(),
        None => view! {
            <button
                type="button"
                role="tab"
                id=ctx.part("tab", &v)
                aria-controls=ctx.part("panel", &v)
                aria-selected=move || selected().to_string()
                tabindex=move || if selected() && !disabled { "0" } else { "-1" }
                disabled=disabled
                data-slot="bottom-navigation-item"
                data-value=v.clone()
                data-selected=move || selected().then_some("")
                data-disabled=disabled.then_some("")
                class=class
                on:click=open
            >
                {children()}
            </button>
        }
        .into_any(),
    }
}

/// The item's icon, hidden from screen readers.
#[component]
pub fn BottomNavigationItemIcon(#[prop(optional, into)] class: String, children: Children) -> impl IntoView {
    view! {
        <span aria-hidden="true" data-slot="bottom-navigation-item-icon" class=merge("flex items-center justify-center", &class)>
            {children()}
        </span>
    }
}

/// The item's label, under its icon.
#[component]
pub fn BottomNavigationItemLabel(#[prop(optional, into)] class: String, children: Children) -> impl IntoView {
    view! { <span data-slot="bottom-navigation-item-label" class=merge("truncate text-xs font-medium", &class)>{children()}</span> }
}

/// One section's content, shown while its item is selected.
#[component]
pub fn BottomNavigationContent(#[prop(into)] value: String, #[prop(optional, into)] class: String, children: Children) -> impl IntoView {
    let ctx = expect_context::<NavCtx>();
    let value = StoredValue::new(value);
    let v = value.get_value();
    view! {
        <div
            role="tabpanel"
            id=ctx.part("panel", &v)
            aria-labelledby=ctx.part("tab", &v)
            hidden=move || ctx.value.with(|cur| value.with_value(|mine| cur != mine))
            data-slot="bottom-navigation-content"
            class=merge("min-h-0 flex-1 outline-none", &class)
        >
            {children()}
        </div>
    }
}
