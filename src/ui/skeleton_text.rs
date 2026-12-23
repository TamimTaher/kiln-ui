//! A loading placeholder that knows its shape: while `loading`, each word
//! is a pulsing bar exactly its own width (the word is there, colored
//! transparent); when loading ends the bars give way to the text, word
//! after word. Nothing moves. With reduced motion the bars don't pulse.

use super::text_fx::words;
use leptos::prelude::*;

const STYLE: &str = "@keyframes skeleton-text{50%{opacity:.45}}\
[data-slot=skeleton-text] [data-word]{border-radius:.3em;transition:color 350ms ease-out calc(var(--i) * 25ms),background-color 350ms ease-out calc(var(--i) * 25ms)}\
[data-slot=skeleton-text][data-loading] [data-word]{color:transparent;background-color:var(--muted);user-select:none;animation:skeleton-text 1.4s ease-in-out calc(var(--i) * 70ms) infinite}\
@media (prefers-reduced-motion:reduce){[data-slot=skeleton-text] [data-word]{animation:none!important;transition:none}}";

#[component]
pub fn SkeletonText(
    /// The text the bars stand in for, and give way to.
    #[prop(into)]
    text: String,
    /// True shows the bars; false lets the words through.
    #[prop(into)]
    loading: Signal<bool>,
    #[prop(optional, into)] class: String,
) -> impl IntoView {
    view! {
        <span aria-busy=move || loading.get().to_string() class=class data-loading=move || loading.get().then_some("") data-slot="skeleton-text">
            <style>{STYLE}</style>
            <span class="sr-only" role="status">{move || loading.get().then_some("Loading")}</span>
            <span aria-hidden=move || loading.get().then_some("true")>{words(&text, "")}</span>
        </span>
    }
}
