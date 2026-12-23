//! Letters hung on threads. Each turns about a point above itself, the
//! thread's top, back and forth on a keyframe animation started early by
//! its place, so a wave runs along the row. How far they swing is one
//! registered CSS angle on the word; hovering transitions it wider. The
//! threads are pseudo-elements that turn with their letters. With reduced
//! motion the letters hang still.

use super::text_fx::letters;
use leptos::prelude::*;

const STYLE: &str = "@property --pendulum-text-angle{syntax:'<angle>';inherits:true;initial-value:5deg}\
@keyframes pendulum-text{from{rotate:calc(var(--pendulum-text-angle) * -1)}to{rotate:var(--pendulum-text-angle)}}\
[data-slot=pendulum-text]{--pendulum-text-angle:var(--pendulum-text-swing,5deg);transition:--pendulum-text-angle 700ms ease-out}\
[data-slot=pendulum-text]:hover{--pendulum-text-angle:var(--pendulum-text-push,24deg)}\
[data-slot=pendulum-text] [data-char]{position:relative;display:inline-block;transform-origin:50% calc(var(--pendulum-text-thread,.6em) * -1);animation:pendulum-text var(--pendulum-text-duration,2200ms) ease-in-out calc(var(--i) * -190ms) infinite alternate}\
[data-slot=pendulum-text] [data-char]::before{content:'';position:absolute;left:50%;bottom:100%;width:1px;height:var(--pendulum-text-thread,.6em);background:currentColor;opacity:.3}\
@media (prefers-reduced-motion:reduce){[data-slot=pendulum-text] [data-char]{animation:none}}";

#[component]
pub fn PendulumText(
    /// The text.
    #[prop(into)]
    text: String,
    /// How far the letters sway at rest, in degrees each way.
    #[prop(default = 5.0)]
    swing: f64,
    /// How far they swing while the pointer is on the text, in degrees.
    #[prop(default = 24.0)]
    push: f64,
    /// The thread's length, in ems; 0 draws none.
    #[prop(default = 0.6)]
    thread: f64,
    /// One swing from side to side, in milliseconds (2200).
    #[prop(optional, into)]
    duration: Option<u32>,
    #[prop(optional, into)] class: String,
) -> impl IntoView {
    let vars = format!(
        "--pendulum-text-swing:{swing}deg;--pendulum-text-push:{push}deg;--pendulum-text-thread:{thread}em{}",
        duration.map(|d| format!(";--pendulum-text-duration:{d}ms")).unwrap_or_default()
    );
    view! {
        <span class=class data-slot="pendulum-text" style=vars>
            <style>{STYLE}</style>
            <span class="sr-only">{text.clone()}</span>
            <span aria-hidden="true">{letters(&text, "")}</span>
        </span>
    }
}
