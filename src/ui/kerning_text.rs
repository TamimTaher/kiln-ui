//! A line whose letter spacing follows the pointer across it. Moving over
//! the line writes the pointer's place, from 0 at one edge to 1 at the
//! other, and the spacing is worked out from that between a minimum and a
//! maximum. The line is as wide as its container, so its edges stay put
//! while the letters spread. With reduced motion there is no easing.

use super::text_fx::track_pointer;
use leptos::prelude::*;

const STYLE: &str = "[data-slot=kerning-text]{display:block;text-align:center;white-space:nowrap;transition:letter-spacing 220ms ease-out}\
[data-slot=kerning-text]:hover{letter-spacing:calc(var(--kerning-text-min,-.06em) + var(--fx,.5) * (var(--kerning-text-max,.6em) - var(--kerning-text-min,-.06em)))}\
[data-slot=kerning-text]:dir(rtl):hover{letter-spacing:calc(var(--kerning-text-max,.6em) + var(--fx,.5) * (var(--kerning-text-min,-.06em) - var(--kerning-text-max,.6em)))}\
@media (prefers-reduced-motion:reduce){[data-slot=kerning-text]{transition:none}}";

#[component]
pub fn KerningText(
    /// The text.
    #[prop(into)]
    text: String,
    /// The letter spacing with the pointer at the start edge, in ems.
    #[prop(default = -0.06)]
    min: f64,
    /// The letter spacing with the pointer at the end edge, in ems.
    #[prop(default = 0.6)]
    max: f64,
    #[prop(optional, into)] class: String,
) -> impl IntoView {
    view! {
        <span
            class=class
            data-slot="kerning-text"
            style=format!("--kerning-text-min:{min}em;--kerning-text-max:{max}em")
            on:pointermove=move |ev| track_pointer(&ev)
        >
            <style>{STYLE}</style>
            {text}
        </span>
    }
}
