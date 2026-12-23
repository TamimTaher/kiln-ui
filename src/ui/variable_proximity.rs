//! Running text that thickens around the pointer. Moving over it writes
//! how near the pointer is to each letter; the letter's font weight is
//! worked out from that between a resting weight and a pointed-at one. A
//! variable font with a weight axis makes the change continuous. With
//! reduced motion there is no easing.

use super::text_fx::{letters, near_pointer, release_pointer};
use leptos::prelude::*;

const STYLE: &str = "[data-slot=variable-proximity] [data-char]{display:inline-block;font-weight:calc(var(--variable-proximity-from,300) + var(--near,0) * (var(--variable-proximity-to,900) - var(--variable-proximity-from,300)));transition:font-weight 180ms ease-out}\
@media (prefers-reduced-motion:reduce){[data-slot=variable-proximity] [data-char]{transition:none}}";

#[component]
pub fn VariableProximity(
    /// The text.
    #[prop(into)]
    text: String,
    /// The font weight away from the pointer.
    #[prop(default = 300)]
    from_weight: u32,
    /// The font weight right under the pointer.
    #[prop(default = 900)]
    to_weight: u32,
    /// How far from the pointer letters respond, in pixels.
    #[prop(default = 100.0)]
    radius: f64,
    #[prop(optional, into)] class: String,
) -> impl IntoView {
    view! {
        <span
            class=class
            data-slot="variable-proximity"
            style=format!("--variable-proximity-from:{from_weight};--variable-proximity-to:{to_weight}")
            on:pointermove=move |ev| near_pointer(&ev, radius)
            on:pointerleave=move |ev| release_pointer(&ev)
        >
            <style>{STYLE}</style>
            <span class="sr-only">{text.clone()}</span>
            <span aria-hidden="true">{letters(&text, "")}</span>
        </span>
    }
}
