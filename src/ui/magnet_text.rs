//! Letters drawn toward the pointer. Moving over the text writes how near
//! the pointer is to each letter and in which direction; each letter slides
//! along that direction by its nearness times the pull, toward the pointer
//! or, with a negative pull, away. With reduced motion there is no easing.

use super::text_fx::{letters, near_pointer, release_pointer};
use leptos::prelude::*;

const STYLE: &str = "[data-slot=magnet-text] [data-char]{display:inline-block;translate:calc(var(--dx,0) * var(--near,0) * var(--magnet-text-pull,.4em) * -1) calc(var(--dy,0) * var(--near,0) * var(--magnet-text-pull,.4em) * -1);transition:translate 260ms cubic-bezier(.2,.8,.3,1)}@media (prefers-reduced-motion:reduce){[data-slot=magnet-text] [data-char]{transition:none}}";

#[component]
pub fn MagnetText(
    /// The text.
    #[prop(into)]
    text: String,
    /// How far from the pointer letters respond, in pixels.
    #[prop(default = 90.0)]
    radius: f64,
    /// How far a letter moves toward the pointer, in ems; negative pushes it away.
    #[prop(default = 0.4)]
    pull: f64,
    #[prop(optional, into)] class: String,
) -> impl IntoView {
    view! {
        <span
            class=class
            data-slot="magnet-text"
            style=format!("--magnet-text-radius:{radius}px;--magnet-text-pull:{pull}em")
            on:pointermove=move |ev| near_pointer(&ev, radius)
            on:pointerleave=move |ev| release_pointer(&ev)
        >
            <style>{STYLE}</style>
            <span class="sr-only">{text.clone()}</span>
            <span aria-hidden="true">{letters(&text, "")}</span>
        </span>
    }
}
