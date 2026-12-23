//! The "Skip to content" link keyboard users reach on their first Tab.

use super::class::merge;
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;

/// A link hidden until it has focus, then shown in the top start corner.
/// Following it moves focus to the SkipNavContent with the same `id`.
#[component]
pub fn SkipNavLink(
    #[prop(into, default = "skip-nav-content".to_string())] id: String,
    #[prop(optional, into)] class: String,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    let target = id.clone();
    // Focus the content directly, so a router can't swallow the jump.
    let jump = move |ev: web_sys::MouseEvent| {
        let Some(el) = document().get_element_by_id(&target).and_then(|e| e.dyn_into::<web_sys::HtmlElement>().ok()) else { return };
        ev.prevent_default();
        let _ = el.focus();
        el.scroll_into_view();
    };
    view! {
        <a
            href=format!("#{id}")
            data-slot="skip-nav-link"
            class=merge(
                "sr-only focus:not-sr-only focus:fixed focus:inset-s-4 focus:top-4 focus:z-9999 focus:rounded-lg focus:bg-primary focus:px-4 focus:py-2 focus:text-sm focus:text-primary-foreground focus:outline-none focus:ring-2 focus:ring-ring",
                &class,
            )
            on:click=jump
        >
            {match children {
                Some(children) => children(),
                None => "Skip to content".into_any(),
            }}
        </a>
    }
}

/// Where the skip link lands: focusable from the link, never a Tab stop.
#[component]
pub fn SkipNavContent(
    #[prop(into, default = "skip-nav-content".to_string())] id: String,
    #[prop(optional, into)] class: String,
    children: Children,
) -> impl IntoView {
    view! {
        <div id=id tabindex="-1" data-slot="skip-nav-content" class=merge("outline-none", &class)>
            {children()}
        </div>
    }
}
