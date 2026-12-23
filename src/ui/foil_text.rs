//! Holographic foil lettering. Two gradients are clipped to the text: a
//! streak of white light and, under it, bands of foil color three times
//! the word's width. Left alone the bands drift on a keyframe animation;
//! under the pointer both are placed from where the pointer is across the
//! word. With reduced motion the foil doesn't drift.

use super::text_fx::track_pointer;
use leptos::prelude::*;

const STYLE: &str = "@keyframes foil-text{to{background-position:50% 0,100% 0}}\
[data-slot=foil-text]{display:inline-block;background-image:linear-gradient(100deg,transparent 35%,rgb(255 255 255 / .85) 50%,transparent 65%),linear-gradient(115deg,#ff8ad1,#ffe08a,#8affc1,#8ad4ff,#c9a2ff,#ff8ad1,#ffe08a,#8affc1);background-size:250% 100%,300% 100%;background-position:50% 0,0 0;-webkit-background-clip:text;background-clip:text;color:transparent;-webkit-text-stroke:.008em rgb(0 0 0 / .25)}\
[data-slot=foil-text][data-drift]{animation:foil-text var(--foil-text-duration,7000ms) ease-in-out infinite alternate}\
[data-slot=foil-text]:hover{animation:none;background-position:calc(100% - var(--fx,.5) * 100%) 0,calc(var(--fx,.5) * 100%) 0}\
@media (prefers-reduced-motion:reduce){[data-slot=foil-text]{animation:none!important}}\
@media (forced-colors:active){[data-slot=foil-text]{background:none;color:CanvasText}}";

#[component]
pub fn FoilText(
    /// The text.
    #[prop(into)]
    text: String,
    /// Whether the foil drifts while the pointer is away.
    #[prop(default = true)]
    drift: bool,
    /// One drift across and back, in milliseconds (7000).
    #[prop(optional, into)]
    duration: Option<u32>,
    #[prop(optional, into)] class: String,
) -> impl IntoView {
    view! {
        <span
            class=class
            data-drift=drift.then_some("")
            data-slot="foil-text"
            style=duration.map(|d| format!("--foil-text-duration:{d}ms"))
            on:pointermove=move |ev| track_pointer(&ev)
        >
            <style>{STYLE}</style>
            {text}
        </span>
    }
}
