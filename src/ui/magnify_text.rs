//! Letters that grow as the pointer passes, the nearest most. Moving over
//! the text writes how near the pointer is to each letter; its size follows,
//! from near its baseline, with a little margin added so grown letters
//! make room for each other. With reduced motion there is no easing.

use super::text_fx::{letters, near_pointer, release_pointer};
use leptos::prelude::*;

const STYLE: &str = "[data-slot=magnify-text] [data-char]{display:inline-block;transform-origin:50% 85%;scale:calc(1 + var(--near,0) * (var(--magnify-text-scale,1.8) - 1));margin-inline:calc(var(--near,0) * (var(--magnify-text-scale,1.8) - 1) * .22em);transition:scale 140ms ease-out,margin 140ms ease-out}@media (prefers-reduced-motion:reduce){[data-slot=magnify-text] [data-char]{transition:none}}";

#[component]
pub fn MagnifyText(
    /// The text.
    #[prop(into)]
    text: String,
    /// How far from the pointer letters respond, in pixels.
    #[prop(default = 90.0)]
    radius: f64,
    /// How large the letter right under the pointer gets.
    #[prop(default = 1.8)]
    scale: f64,
    #[prop(optional, into)] class: String,
) -> impl IntoView {
    view! {
        <span
            class=class
            data-slot="magnify-text"
            style=format!("--magnify-text-radius:{radius}px;--magnify-text-scale:{scale}")
            on:pointermove=move |ev| near_pointer(&ev, radius)
            on:pointerleave=move |ev| release_pointer(&ev)
        >
            <style>{STYLE}</style>
            <span class="sr-only">{text.clone()}</span>
            <span aria-hidden="true">{letters(&text, "")}</span>
        </span>
    }
}
