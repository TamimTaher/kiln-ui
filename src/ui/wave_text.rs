//! A line that rides a wave. One keyframe animation moves every letter
//! from below the line to above it and back, each started early by its
//! place, so the line undulates. With reduced motion the letters are still.

use super::text_fx::letters;
use leptos::prelude::*;

const STYLE: &str = "@keyframes wave-text{from{translate:0 var(--wave-text-height,.18em)}to{translate:0 calc(var(--wave-text-height,.18em) * -1)}}[data-slot=wave-text] [data-char]{display:inline-block;animation:wave-text calc(var(--wave-text-duration,1800ms) / 2) ease-in-out calc(var(--i) * var(--wave-text-stagger,90ms) * -1) infinite alternate}@media (prefers-reduced-motion:reduce){[data-slot=wave-text] [data-char]{animation:none}}";

#[component]
pub fn WaveText(
    /// The text.
    #[prop(into)]
    text: String,
    /// How far each letter moves from the line, in ems.
    #[prop(default = 0.18)]
    height: f64,
    /// How far behind its neighbor each letter runs, in milliseconds.
    #[prop(default = 90)]
    stagger: u32,
    /// One cycle of a letter's motion, in milliseconds (1800).
    #[prop(optional, into)]
    duration: Option<u32>,
    #[prop(optional, into)] class: String,
) -> impl IntoView {
    let vars = format!("--wave-text-height:{height}em;--wave-text-stagger:{stagger}ms{}", duration.map(|d| format!(";--wave-text-duration:{d}ms")).unwrap_or_default());
    view! {
        <span class=class data-slot="wave-text" style=vars>
            <style>{STYLE}</style>
            <span class="sr-only">{text.clone()}</span>
            <span aria-hidden="true">{letters(&text, "")}</span>
        </span>
    }
}
