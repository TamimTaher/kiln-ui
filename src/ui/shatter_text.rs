//! A word that breaks apart when pressed and mends itself. Every letter is
//! given a random offset and spin when the word is made; shattering
//! transitions each letter there, fading, and mending transitions it
//! home. A timer mends it after a wait. With reduced motion the word
//! stays whole.

use super::text_fx::{chars_of, parts, random_below, reduced_motion};
use leptos::prelude::*;
use std::time::Duration;

const STYLE: &str = "[data-slot=shatter-text]{cursor:pointer}\
[data-slot=shatter-text] [data-char]{display:inline-block;transition:translate 800ms cubic-bezier(.3,1.3,.5,1),rotate 800ms cubic-bezier(.3,1.3,.5,1),opacity 500ms}\
[data-slot=shatter-text][data-shattered] [data-char]{translate:calc(var(--x) * var(--shatter-text-spread,2.5em)) calc(var(--y) * var(--shatter-text-spread,2.5em));rotate:var(--r);opacity:0;transition:translate 700ms cubic-bezier(.1,.7,.3,1),rotate 700ms cubic-bezier(.1,.7,.3,1),opacity 700ms ease-in}\
@media (prefers-reduced-motion:reduce){[data-slot=shatter-text] [data-char]{transition:none}}";

/// A random number from -1 to 1, in hundredths.
fn scatter() -> f64 {
    random_below(201) as f64 / 100.0 - 1.0
}

#[component]
pub fn ShatterText(
    /// The text.
    #[prop(into)]
    text: String,
    /// Holds whether it is in pieces. Without it the component keeps its own state.
    #[prop(optional)]
    shattered: Option<RwSignal<bool>>,
    /// How long it stays broken before mending, in milliseconds; 0 leaves it broken.
    #[prop(default = 1400)]
    restore: u32,
    /// How far the pieces fly, in ems.
    #[prop(default = 2.5)]
    spread: f64,
    #[prop(optional, into)] class: String,
) -> impl IntoView {
    let shattered = shattered.unwrap_or_else(|| RwSignal::new(false));
    let still = reduced_motion();
    Effect::new(move |_| {
        if shattered.get() && restore > 0 {
            if let Ok(timer) = set_timeout_with_handle(move || { let _ = shattered.try_set(false); }, Duration::from_millis(u64::from(restore))) {
                on_cleanup(move || timer.clear());
            }
        }
    });
    view! {
        <span
            class=class
            data-shattered=move || (shattered.get() && !still).then_some("")
            data-slot="shatter-text"
            style=format!("--shatter-text-spread:{spread}em")
            on:click=move |_| shattered.update(|shattered| *shattered = !*shattered)
        >
            <style>{STYLE}</style>
            <span class="sr-only">{text.clone()}</span>
            <span aria-hidden="true">
                {parts(&text)
                    .into_iter()
                    .map(|part| match part.word {
                        None => part.text.into_any(),
                        Some(_) => view! {
                            <span class="inline-block whitespace-nowrap">
                                {chars_of(&part.text)
                                    .into_iter()
                                    .map(|ch| view! { <span data-char="" style=format!("--x:{:.2};--y:{:.2};--r:{:.0}deg", scatter(), scatter(), scatter() * 220.0)>{ch}</span> })
                                    .collect_view()}
                            </span>
                        }
                        .into_any(),
                    })
                    .collect_view()}
            </span>
        </span>
    }
}
