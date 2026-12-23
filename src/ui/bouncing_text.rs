//! Letters that bounce like dropped balls. One keyframe animation runs on
//! every letter: up on a curve that slows at the top, down on one that
//! speeds into the landing, with a little squash on the ground. Each
//! letter is started early by its place, so the bounce travels down the
//! line. With reduced motion the letters are still.

use super::text_fx::letters;
use leptos::prelude::*;

const STYLE: &str = "@keyframes bouncing-text{0%,100%{translate:0 0;scale:1.1 .9;animation-timing-function:cubic-bezier(.2,.7,.4,1)}50%{translate:0 calc(var(--bouncing-text-height,.45em) * -1);scale:.96 1.05;animation-timing-function:cubic-bezier(.6,0,.8,.3)}}[data-slot=bouncing-text] [data-char]{display:inline-block;transform-origin:50% 100%;animation:bouncing-text var(--bouncing-text-duration,900ms) calc(var(--i) * var(--bouncing-text-stagger,90ms) * -1) infinite}@media (prefers-reduced-motion:reduce){[data-slot=bouncing-text] [data-char]{animation:none}}";

#[component]
pub fn BouncingText(
    /// The text.
    #[prop(into)]
    text: String,
    /// How high each letter jumps, in ems.
    #[prop(default = 0.45)]
    height: f64,
    /// How far behind its neighbor each letter runs, in milliseconds.
    #[prop(default = 90)]
    stagger: u32,
    /// One cycle of a letter's motion, in milliseconds (900).
    #[prop(optional, into)]
    duration: Option<u32>,
    #[prop(optional, into)] class: String,
) -> impl IntoView {
    let vars = format!("--bouncing-text-height:{height}em;--bouncing-text-stagger:{stagger}ms{}", duration.map(|d| format!(";--bouncing-text-duration:{d}ms")).unwrap_or_default());
    view! {
        <span class=class data-slot="bouncing-text" style=vars>
            <style>{STYLE}</style>
            <span class="sr-only">{text.clone()}</span>
            <span aria-hidden="true">{letters(&text, "")}</span>
        </span>
    }
}
