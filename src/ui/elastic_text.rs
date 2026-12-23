//! Letters that stretch tall toward the pointer and spring back. Moving over
//! the text writes how near the pointer is to each letter; the letter's
//! height follows that, from its baseline, and a transition with a strong
//! overshoot makes the return wobble. With reduced motion there is no wobble.

use super::text_fx::{letters, near_pointer, release_pointer};
use leptos::prelude::*;

const STYLE: &str = "[data-slot=elastic-text] [data-char]{display:inline-block;transform-origin:50% 100%;scale:1 calc(1 + var(--near,0) * var(--elastic-text-stretch,.7));transition:scale 550ms cubic-bezier(.3,2.4,.4,1)}@media (prefers-reduced-motion:reduce){[data-slot=elastic-text] [data-char]{transition:none}}";

#[component]
pub fn ElasticText(
    /// The text.
    #[prop(into)]
    text: String,
    /// How far from the pointer letters respond, in pixels.
    #[prop(default = 90.0)]
    radius: f64,
    /// How much taller a letter gets right under the pointer, as a fraction of its height.
    #[prop(default = 0.7)]
    stretch: f64,
    #[prop(optional, into)] class: String,
) -> impl IntoView {
    view! {
        <span
            class=class
            data-slot="elastic-text"
            style=format!("--elastic-text-radius:{radius}px;--elastic-text-stretch:{stretch}")
            on:pointermove=move |ev| near_pointer(&ev, radius)
            on:pointerleave=move |ev| release_pointer(&ev)
        >
            <style>{STYLE}</style>
            <span class="sr-only">{text.clone()}</span>
            <span aria-hidden="true">{letters(&text, "")}</span>
        </span>
    }
}
