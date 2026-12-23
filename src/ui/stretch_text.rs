//! Letters that pull up tall and sink back, one after another. One
//! keyframe animation scales every letter from its baseline and back,
//! each started early by its place, so a swell passes along the word.
//! With reduced motion the letters are still.

use super::text_fx::letters;
use leptos::prelude::*;

const STYLE: &str = "@keyframes stretch-text{50%{scale:var(--stretch-text-wide,1) var(--stretch-text-tall,1.8)}}[data-slot=stretch-text] [data-char]{display:inline-block;transform-origin:50% 100%;animation:stretch-text var(--stretch-text-duration,1600ms) ease-in-out calc(var(--i) * -110ms) infinite}@media (prefers-reduced-motion:reduce){[data-slot=stretch-text] [data-char]{animation:none}}";

#[component]
pub fn StretchText(
    /// The text.
    #[prop(into)]
    text: String,
    /// How many times its height each letter reaches.
    #[prop(default = 1.8)]
    tall: f64,
    /// How many times its width; below 1 it narrows as it rises.
    #[prop(default = 1.0)]
    wide: f64,
    /// One cycle of a letter's motion, in milliseconds (1600).
    #[prop(optional, into)]
    duration: Option<u32>,
    #[prop(optional, into)] class: String,
) -> impl IntoView {
    let vars = format!("--stretch-text-tall:{tall};--stretch-text-wide:{wide}{}", duration.map(|d| format!(";--stretch-text-duration:{d}ms")).unwrap_or_default());
    view! {
        <span class=class data-slot="stretch-text" style=vars>
            <style>{STYLE}</style>
            <span class="sr-only">{text.clone()}</span>
            <span aria-hidden="true">{letters(&text, "")}</span>
        </span>
    }
}
