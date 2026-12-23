//! A word with fading copies of itself trailing behind. The copies are
//! stacked under the text, each told its place in the stack; one keyframe
//! animation slides each out by that many steps and back, so they fan out
//! and gather again. With reduced motion they rest spread out.

use leptos::prelude::*;

// At rest (and with reduced motion) the copies are spread; the animation gathers them at its ends.
const STYLE: &str = "@keyframes echo-text{0%,100%{translate:0 0;opacity:0}}\
[data-slot=echo-text]{position:relative;display:inline-block;isolation:isolate}\
[data-slot=echo-text-copy]{position:absolute;inset:0;z-index:-1;pointer-events:none;user-select:none;translate:calc(var(--i) * var(--echo-text-x,.07em)) calc(var(--i) * var(--echo-text-y,-.07em));opacity:calc(.55 - var(--i) * .45 / (var(--n) + 1));animation:echo-text var(--echo-text-duration,3200ms) ease-in-out infinite}\
@media (prefers-reduced-motion:reduce){[data-slot=echo-text-copy]{animation:none}}";

#[component]
pub fn EchoText(
    /// The text.
    #[prop(into)]
    text: String,
    /// How many echoes trail behind.
    #[prop(default = 4)]
    copies: u32,
    /// How far each copy steps sideways from the one above it, in ems.
    #[prop(default = 0.07)]
    x: f64,
    /// How far each steps down, in ems; negative is up.
    #[prop(default = -0.07)]
    y: f64,
    /// One spread out and back, in milliseconds (3200).
    #[prop(optional, into)]
    duration: Option<u32>,
    #[prop(optional, into)] class: String,
) -> impl IntoView {
    let vars = format!(
        "--n:{copies};--echo-text-x:{x}em;--echo-text-y:{y}em{}",
        duration.map(|d| format!(";--echo-text-duration:{d}ms")).unwrap_or_default()
    );
    view! {
        <span class=class data-slot="echo-text" style=vars>
            <style>{STYLE}</style>
            {text.clone()}
            {(1..=copies).map(|copy| view! { <span aria-hidden="true" data-slot="echo-text-copy" style=format!("--i:{copy}")>{text.clone()}</span> }).collect_view()}
        </span>
    }
}
