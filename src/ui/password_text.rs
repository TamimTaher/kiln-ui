//! A secret shown as dots, with an eye button to turn them over. Every
//! place holds a dot and the real character in one grid cell; revealing
//! fades and tips one out and the other in, each place a beat after the
//! last. Masked, screen readers hear only that it is hidden. With reduced
//! motion the swap is at once.

use super::icon::Icon;
use crate::icons::{EYE, EYE_OFF};
use leptos::prelude::*;

const STYLE: &str = "[data-slot=password-text-char]{display:inline-grid;--at:calc(var(--i) * 28ms)}\
[data-slot=password-text-char]>span{grid-area:1/1;text-align:center;transition:opacity 200ms var(--at),rotate 260ms cubic-bezier(.3,1.5,.5,1) var(--at)}\
[data-slot=password-text]:not([data-revealed]) [data-face=char],[data-slot=password-text][data-revealed] [data-face=dot]{opacity:0;rotate:x 90deg}\
[data-slot=password-text]:not([data-revealed]) [data-slot=password-text-value]{user-select:none;-webkit-user-select:none}\
@media (prefers-reduced-motion:reduce){[data-slot=password-text-char]>span{transition:none}}";

#[component]
pub fn PasswordText(
    /// The secret.
    #[prop(into)]
    text: String,
    /// Holds whether the value shows. Without it the component keeps its own state.
    #[prop(optional)]
    revealed: Option<RwSignal<bool>>,
    #[prop(optional, into)] class: String,
) -> impl IntoView {
    let revealed = revealed.unwrap_or_else(|| RwSignal::new(false));
    let length = text.chars().count();
    let spoken = text.clone();
    view! {
        <span class=format!("inline-flex items-center gap-[0.5em] font-mono {class}") data-revealed=move || revealed.get().then_some("") data-slot="password-text">
            <style>{STYLE}</style>
            <span class="sr-only">{move || if revealed.get() { spoken.clone() } else { format!("Hidden, {length} characters") }}</span>
            <span aria-hidden="true" class="inline-flex whitespace-pre" data-slot="password-text-value" dir="ltr">
                {text
                    .chars()
                    .enumerate()
                    .map(|(index, ch)| view! {
                        <span data-slot="password-text-char" style=format!("--i:{index}")>
                            <span data-face="dot">"•"</span>
                            <span data-face="char">{ch.to_string()}</span>
                        </span>
                    })
                    .collect_view()}
            </span>
            <button
                type="button"
                aria-label=move || if revealed.get() { "Hide" } else { "Show" }
                aria-pressed=move || revealed.get().to_string()
                class="grid size-[1.6em] cursor-pointer place-items-center rounded-md text-muted-foreground outline-none hover:bg-muted hover:text-foreground focus-visible:ring-2 focus-visible:ring-ring [&_svg]:size-[1em]"
                on:click=move |_| revealed.update(|revealed| *revealed = !*revealed)
            >
                {move || if revealed.get() { view! { <Icon d=EYE_OFF /> } } else { view! { <Icon d=EYE /> } }}
            </button>
        </span>
    }
}
