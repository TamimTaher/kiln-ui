//! Another person's pointer: a colored arrow with a name tag, and a short
//! message when there is one, at a position you give it.

use super::class::merge;
use leptos::prelude::*;

/// Where another person is on the page. It doesn't follow your mouse: place
/// it where theirs is (`absolute` with `start-*` and `top-*`, or a style).
/// The pointer's tip is the top start corner, and in right-to-left text the
/// whole cursor mirrors.
#[component]
pub fn Cursor(
    /// The person's color, any CSS color: the pointer and the tag's fill. The
    /// tag's text turns dark or light to stay readable on it. The theme's
    /// primary when left out.
    #[prop(optional, into)]
    color: MaybeProp<String>,
    /// Inline style, such as a position that changes.
    #[prop(optional, into)]
    style: Signal<String>,
    #[prop(optional, into)] class: String,
    children: Children,
) -> impl IntoView {
    view! {
        <span
            class=merge("pointer-events-none relative inline-flex select-none flex-col items-start", &class)
            data-slot="cursor"
            style=move || format!("{}{}", color.get().map(|c| format!("--cursor-color:{c};")).unwrap_or_default(), style.get())
        >
            {children()}
        </span>
    }
}

/// The arrow, in the person's color. Hidden from assistive tech.
#[component]
pub fn CursorPointer(#[prop(optional, into)] class: String) -> impl IntoView {
    view! {
        <svg aria-hidden="true" class=merge("size-3.5 shrink-0 text-(--cursor-color,var(--primary)) rtl:-scale-x-100", &class) data-slot="cursor-pointer" fill="none" height="20" viewBox="0 0 20 20" width="20">
            <path d="M19.438 6.716 1.115.05A.832.832 0 0 0 .05 1.116L6.712 19.45a.834.834 0 0 0 1.557.025l3.198-8 7.995-3.2a.833.833 0 0 0 0-1.559h-.024Z" fill="currentColor" />
        </svg>
    }
}

/// The tag beside the pointer, filled with the person's color.
#[component]
pub fn CursorBody(#[prop(optional, into)] class: String, children: Children) -> impl IntoView {
    view! {
        <span
            class=merge(
                // Dark text on a light color, light text on a dark one. With a
                // message, the corner by the pointer tightens and the name steps back.
                "relative ms-3.5 flex flex-col whitespace-nowrap rounded-[14px] bg-(--cursor-color,var(--primary)) py-1 ps-2.5 pe-3 text-xs text-[oklch(from_var(--cursor-color,var(--primary))_calc((0.65_-_l)_*_100)_0_0)] shadow-sm has-data-[slot=cursor-message]:rounded-ss-[6px] has-data-[slot=cursor-message]:*:data-[slot=cursor-name]:opacity-70",
                &class,
            )
            data-slot="cursor-body"
        >
            {children()}
        </span>
    }
}

/// The person's name.
#[component]
pub fn CursorName(#[prop(optional, into)] class: String, children: Children) -> impl IntoView {
    view! { <span class=merge("font-medium [unicode-bidi:plaintext]", &class) data-slot="cursor-name">{children()}</span> }
}

/// What they're doing or saying.
#[component]
pub fn CursorMessage(#[prop(optional, into)] class: String, children: Children) -> impl IntoView {
    view! { <span class=merge("[unicode-bidi:plaintext]", &class) data-slot="cursor-message">{children()}</span> }
}
