//! Text that tears for an instant. Two copies of it live in pseudo-elements
//! (their text comes from `data-text`); most of the time they are
//! invisible, and for a few steps of a keyframe animation each shows one
//! slice of itself, cut with clip-path and pushed sideways, while the word
//! twitches. The steps don't ease: a glitch jumps. With reduced motion it
//! never happens.

use leptos::prelude::*;

const STYLE: &str = "@keyframes glitch-text{0%,86%,100%{translate:0 0}88%{translate:.025em -.01em}92%{translate:-.02em .015em}96%{translate:.01em 0}}\
@keyframes glitch-text-a{0%,86%,100%{opacity:0}87%{opacity:.9;clip-path:inset(10% 0 64% 0);translate:-.07em 0}90%{opacity:.9;clip-path:inset(60% 0 16% 0);translate:.05em 0}93%{opacity:.9;clip-path:inset(32% 0 46% 0);translate:-.03em 0}96%{opacity:.9;clip-path:inset(74% 0 4% 0);translate:.06em 0}98%{opacity:0}}\
@keyframes glitch-text-b{0%,87%,100%{opacity:0}88%{opacity:.9;clip-path:inset(46% 0 30% 0);translate:.06em 0}91%{opacity:.9;clip-path:inset(4% 0 78% 0);translate:-.05em 0}94%{opacity:.9;clip-path:inset(66% 0 12% 0);translate:.04em 0}97%{opacity:0}}\
[data-slot=glitch-text]{position:relative;display:inline-block;--t:var(--glitch-text-duration,3500ms)}\
[data-slot=glitch-text]::before,[data-slot=glitch-text]::after{content:attr(data-text);content:attr(data-text) / '';position:absolute;inset:0;pointer-events:none;opacity:0}\
[data-slot=glitch-text]::before{color:var(--glitch-text-a,oklch(.65 .27 25))}\
[data-slot=glitch-text]::after{color:var(--glitch-text-b,oklch(.8 .14 205))}\
@media (prefers-reduced-motion:no-preference){\
[data-slot=glitch-text]:is([data-always],:hover){animation:glitch-text var(--t) steps(1) infinite}\
[data-slot=glitch-text]:is([data-always],:hover)::before{animation:glitch-text-a var(--t) steps(1) infinite}\
[data-slot=glitch-text]:is([data-always],:hover)::after{animation:glitch-text-b var(--t) steps(1) infinite}\
[data-slot=glitch-text]:not([data-always]):hover{--t:900ms}}";

#[component]
pub fn GlitchText(
    /// The text.
    #[prop(into)]
    text: String,
    /// Glitches only while the pointer is on it.
    #[prop(optional)]
    hover: bool,
    /// The two torn copies, any CSS colors. Red and cyan by default.
    #[prop(optional)]
    colors: Option<(&'static str, &'static str)>,
    /// The time from one burst to the next, in milliseconds (3500).
    #[prop(optional, into)]
    duration: Option<u32>,
    #[prop(optional, into)] class: String,
) -> impl IntoView {
    let vars = [colors.map(|(a, b)| format!("--glitch-text-a:{a};--glitch-text-b:{b}")), duration.map(|d| format!("--glitch-text-duration:{d}ms"))]
        .into_iter()
        .flatten()
        .collect::<Vec<_>>()
        .join(";");
    let copy = text.clone();
    view! {
        <span class=class data-always=(!hover).then_some("") data-slot="glitch-text" data-text=copy style=vars>
            <style>{STYLE}</style>
            {text}
        </span>
    }
}
