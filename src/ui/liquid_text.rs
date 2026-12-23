//! Letters that swell and lean as the pointer moves through them. Moving
//! over the text writes how near the pointer is to each letter and which
//! way it lies; lift, size and lean follow, and a slow transition lets the
//! line settle like something floating. With reduced motion it responds
//! without the slow settle.

use super::text_fx::{letters, near_pointer, release_pointer};
use leptos::prelude::*;

const STYLE: &str = "[data-slot=liquid-text] [data-char]{display:inline-block;translate:0 calc(var(--near,0) * var(--liquid-text-rise,.28em) * -1);scale:calc(1 + var(--near,0) * .22);skew:calc(var(--dx,0) * var(--near,0) * -16deg);transition:translate 900ms cubic-bezier(.2,.9,.3,1),scale 900ms cubic-bezier(.2,.9,.3,1),skew 900ms cubic-bezier(.2,.9,.3,1)}@media (prefers-reduced-motion:reduce){[data-slot=liquid-text] [data-char]{transition:none}}";

#[component]
pub fn LiquidText(
    /// The text.
    #[prop(into)]
    text: String,
    /// How far from the pointer letters respond, in pixels.
    #[prop(default = 90.0)]
    radius: f64,
    /// How far a letter lifts right under the pointer, in ems; negative presses it down.
    #[prop(default = 0.28)]
    rise: f64,
    #[prop(optional, into)] class: String,
) -> impl IntoView {
    view! {
        <span
            class=class
            data-slot="liquid-text"
            style=format!("--liquid-text-radius:{radius}px;--liquid-text-rise:{rise}em")
            on:pointermove=move |ev| near_pointer(&ev, radius)
            on:pointerleave=move |ev| release_pointer(&ev)
        >
            <style>{STYLE}</style>
            <span class="sr-only">{text.clone()}</span>
            <span aria-hidden="true">{letters(&text, "")}</span>
        </span>
    }
}
