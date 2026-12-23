//! A word set edge to edge whose letters grow heavy under the pointer. The
//! letters are spread across the container; moving over them writes how
//! near the pointer is to each, and its font weight is worked out from
//! that between two weights, with a little height added. A variable font
//! makes the change continuous. With reduced motion there is no easing.

use super::text_fx::{near_pointer, release_pointer};
use leptos::prelude::*;

const STYLE: &str = "[data-slot=text-pressure]{display:block}\
[data-slot=text-pressure-row]{display:flex;justify-content:space-between;line-height:1.1}\
[data-slot=text-pressure] [data-char]{display:block;white-space:pre;transform-origin:50% 100%;font-weight:calc(var(--text-pressure-min,200) + var(--near,0) * (var(--text-pressure-max,900) - var(--text-pressure-min,200)));scale:1 calc(1 + var(--near,0) * var(--text-pressure-stretch,.25));transition:font-weight 160ms ease-out,scale 160ms ease-out}\
@media (prefers-reduced-motion:reduce){[data-slot=text-pressure] [data-char]{transition:none}}";

#[component]
pub fn TextPressure(
    /// The text.
    #[prop(into)]
    text: String,
    /// The font weight away from the pointer.
    #[prop(default = 200)]
    min_weight: u32,
    /// The font weight right under the pointer.
    #[prop(default = 900)]
    max_weight: u32,
    /// How far from the pointer letters respond, in pixels.
    #[prop(default = 180.0)]
    radius: f64,
    /// How much taller the letter under the pointer stands, as a fraction of its height.
    #[prop(default = 0.25)]
    stretch: f64,
    #[prop(optional, into)] class: String,
) -> impl IntoView {
    view! {
        <span
            class=class
            data-slot="text-pressure"
            style=format!("--text-pressure-min:{min_weight};--text-pressure-max:{max_weight};--text-pressure-stretch:{stretch}")
            on:pointermove=move |ev| near_pointer(&ev, radius)
            on:pointerleave=move |ev| release_pointer(&ev)
        >
            <style>{STYLE}</style>
            <span class="sr-only">{text.clone()}</span>
            <span aria-hidden="true" data-slot="text-pressure-row">
                {text.chars().map(|ch| view! { <span data-char="">{ch.to_string()}</span> }).collect_view()}
            </span>
        </span>
    }
}
