//! Letters adrift, each on a path and a pace of its own. Two keyframe
//! animations run on every letter, one wandering it a short way and back,
//! one turning it; their lengths and head starts are worked out with CSS
//! mod() from the letter's place, so no two keep time. With reduced
//! motion the letters are still.

use super::text_fx::letters;
use leptos::prelude::*;

const STYLE: &str = "@keyframes drift-text-wander{from{translate:calc(var(--drift-text-distance,.12em) * var(--s)) calc(var(--drift-text-distance,.12em) * -.7)}to{translate:calc(var(--drift-text-distance,.12em) * var(--s) * -1) calc(var(--drift-text-distance,.12em) * .7)}}@keyframes drift-text-turn{from{rotate:calc(var(--drift-text-turn,5deg) * -1)}to{rotate:var(--drift-text-turn,5deg)}}[data-slot=drift-text] [data-char]{display:inline-block;--s:calc(mod(var(--i),2) * 2 - 1);--t:var(--drift-text-duration,6000ms);animation:drift-text-wander calc(var(--t) * (.55 + mod(var(--i) * 7,5) * .09)) ease-in-out calc(mod(var(--i) * 3,7) * -.9s) infinite alternate,drift-text-turn calc(var(--t) * (.6 + mod(var(--i) * 5,4) * .1)) ease-in-out calc(mod(var(--i) * 11,5) * -.8s) infinite alternate}@media (prefers-reduced-motion:reduce){[data-slot=drift-text] [data-char]{animation:none}}";

#[component]
pub fn DriftText(
    /// The text.
    #[prop(into)]
    text: String,
    /// How far a letter wanders from its place, in ems.
    #[prop(default = 0.12)]
    distance: f64,
    /// How far a letter rotates each way, in degrees.
    #[prop(default = 5.0)]
    turn: f64,
    /// One cycle of a letter's motion, in milliseconds (6000).
    #[prop(optional, into)]
    duration: Option<u32>,
    #[prop(optional, into)] class: String,
) -> impl IntoView {
    let vars = format!("--drift-text-distance:{distance}em;--drift-text-turn:{turn}deg{}", duration.map(|d| format!(";--drift-text-duration:{d}ms")).unwrap_or_default());
    view! {
        <span class=class data-slot="drift-text" style=vars>
            <style>{STYLE}</style>
            <span class="sr-only">{text.clone()}</span>
            <span aria-hidden="true">{letters(&text, "")}</span>
        </span>
    }
}
