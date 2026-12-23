//! A word that turns in three dimensions to face the pointer. Moving over
//! it writes where the pointer is across and down the word, 0 to 1 each;
//! the word turns about both axes by how far that is from the middle, and
//! four text shadows step out the opposite way, so the letters read as
//! thick. It lies flat when the pointer is away. With reduced motion
//! there is no easing.

use super::text_fx::track_pointer;
use leptos::prelude::*;

const STYLE: &str = "[data-slot=tilt-text]{display:inline-block;perspective:12em}\
[data-slot=tilt-text]>span{display:inline-block;--tx:0;--ty:0;--e:color-mix(in oklab,currentColor 45%,transparent);transform:rotateY(calc(var(--tx) * var(--tilt-text-max,28deg))) rotateX(calc(var(--ty) * var(--tilt-text-max,28deg) * -1));text-shadow:calc(var(--tx) * var(--tilt-text-depth,.08em) * -.5) calc(var(--ty) * var(--tilt-text-depth,.08em) * -.5) 0 var(--e),calc(var(--tx) * var(--tilt-text-depth,.08em) * -1) calc(var(--ty) * var(--tilt-text-depth,.08em) * -1) 0 var(--e),calc(var(--tx) * var(--tilt-text-depth,.08em) * -1.5) calc(var(--ty) * var(--tilt-text-depth,.08em) * -1.5) 0 var(--e),calc(var(--tx) * var(--tilt-text-depth,.08em) * -2) calc(var(--ty) * var(--tilt-text-depth,.08em) * -2) 0 var(--e);transition:transform 220ms ease-out,text-shadow 220ms ease-out}\
[data-slot=tilt-text]:hover>span{--tx:calc(var(--fx,.5) * 2 - 1);--ty:calc(var(--fy,.5) * 2 - 1)}\
@media (prefers-reduced-motion:reduce){[data-slot=tilt-text]>span{transition:none}}";

#[component]
pub fn TiltText(
    /// The text.
    #[prop(into)]
    text: String,
    /// The furthest it turns toward the pointer, in degrees.
    #[prop(default = 28.0)]
    max: f64,
    /// How thick the letters look as it leans, in ems; 0 draws no edge.
    #[prop(default = 0.08)]
    depth: f64,
    #[prop(optional, into)] class: String,
) -> impl IntoView {
    view! {
        <span class=class data-slot="tilt-text" style=format!("--tilt-text-max:{max}deg;--tilt-text-depth:{depth}em") on:pointermove=move |ev| track_pointer(&ev)>
            <style>{STYLE}</style>
            <span>{text}</span>
        </span>
    }
}
