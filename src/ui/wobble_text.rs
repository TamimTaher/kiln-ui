//! Letters that wobble on their feet like jelly. One keyframe animation
//! turns and skews every letter about its baseline, one way and then the
//! other, each started early by its place. With reduced motion the
//! letters are still.

use super::text_fx::letters;
use leptos::prelude::*;

const STYLE: &str = "@keyframes wobble-text{25%{rotate:calc(var(--wobble-text-angle,7deg) * -1);skew:calc(var(--wobble-text-angle,7deg) * .7)}75%{rotate:var(--wobble-text-angle,7deg);skew:calc(var(--wobble-text-angle,7deg) * -.7)}}[data-slot=wobble-text] [data-char]{display:inline-block;transform-origin:50% 100%;animation:wobble-text var(--wobble-text-duration,1100ms) ease-in-out calc(var(--i) * -85ms) infinite}@media (prefers-reduced-motion:reduce){[data-slot=wobble-text] [data-char]{animation:none}}";

#[component]
pub fn WobbleText(
    /// The text.
    #[prop(into)]
    text: String,
    /// How far each letter leans, in degrees.
    #[prop(default = 7.0)]
    angle: f64,
    /// One cycle of a letter's motion, in milliseconds (1100).
    #[prop(optional, into)]
    duration: Option<u32>,
    #[prop(optional, into)] class: String,
) -> impl IntoView {
    let vars = format!("--wobble-text-angle:{angle}deg{}", duration.map(|d| format!(";--wobble-text-duration:{d}ms")).unwrap_or_default());
    view! {
        <span class=class data-slot="wobble-text" style=vars>
            <style>{STYLE}</style>
            <span class="sr-only">{text.clone()}</span>
            <span aria-hidden="true">{letters(&text, "")}</span>
        </span>
    }
}
