//! The spectrum laid along a line, one hue per letter. Each letter's color
//! is an OKLCH color whose hue is its place times the spread, plus one
//! shared angle; that angle is a registered CSS property a keyframe
//! animation turns through a full circle, so the colors run down the
//! word. OKLCH keeps the hues evenly bright. With reduced motion the
//! rainbow holds still.

use super::text_fx::letters;
use leptos::prelude::*;

const STYLE: &str = "@property --rainbow-text-hue{syntax:'<angle>';inherits:true;initial-value:0deg}\
@keyframes rainbow-text{to{--rainbow-text-hue:-360deg}}\
[data-slot=rainbow-text]{animation:rainbow-text var(--rainbow-text-duration,6000ms) linear infinite}\
[data-slot=rainbow-text] [data-char]{display:inline-block;color:oklch(var(--rainbow-text-l,.72) var(--rainbow-text-c,.19) calc(var(--i) * var(--rainbow-text-spread,16deg) + var(--rainbow-text-hue)))}\
@media (prefers-reduced-motion:reduce){[data-slot=rainbow-text]{animation:none}}";

#[component]
pub fn RainbowText(
    /// The text.
    #[prop(into)]
    text: String,
    /// Degrees of hue between one letter and the next.
    #[prop(default = 16.0)]
    spread: f64,
    /// One full turn of the wheel, in milliseconds (6000).
    #[prop(optional, into)]
    duration: Option<u32>,
    /// Every hue's lightness, from 0 to 1, in OKLCH.
    #[prop(default = 0.72)]
    lightness: f64,
    /// Every hue's chroma, in OKLCH.
    #[prop(default = 0.19)]
    chroma: f64,
    #[prop(optional, into)] class: String,
) -> impl IntoView {
    let vars = format!(
        "--rainbow-text-spread:{spread}deg;--rainbow-text-l:{lightness};--rainbow-text-c:{chroma}{}",
        duration.map(|d| format!(";--rainbow-text-duration:{d}ms")).unwrap_or_default()
    );
    view! {
        <span class=class data-slot="rainbow-text" style=vars>
            <style>{STYLE}</style>
            <span class="sr-only">{text.clone()}</span>
            <span aria-hidden="true">{letters(&text, "")}</span>
        </span>
    }
}
