//! Makes a whole card lead to one page through one real link, while the
//! buttons and links inside keep their own clicks.

use super::class::merge;
use leptos::prelude::*;

/// The card's box. Other links inside it rise above the overlay's layer.
#[component]
pub fn LinkBox(#[prop(optional, into)] class: String, children: Children) -> impl IntoView {
    view! {
        <div
            data-slot="link-box"
            class=merge("relative [&_a[href]:not([data-slot=link-overlay])]:relative [&_a[href]:not([data-slot=link-overlay])]:z-1", &class)
        >
            {children()}
        </div>
    }
}

/// The card's one link, usually its title. A layer stretched from it covers
/// the LinkBox, so a click anywhere on the card follows it; focus and the
/// accessible name stay with the title.
#[component]
pub fn LinkOverlay(#[prop(into)] href: String, #[prop(optional, into)] class: String, children: Children) -> impl IntoView {
    view! {
        <a
            href=href
            data-slot="link-overlay"
            class=merge(
                "static -mx-1 -my-0.5 rounded-md border border-transparent px-1 py-0.5 outline-none before:absolute before:inset-0 before:z-0 before:block before:size-full before:content-[''] focus-visible:border-primary focus-visible:ring-[3px] focus-visible:ring-ring/30",
                &class,
            )
        >
            {children()}
        </a>
    }
}
