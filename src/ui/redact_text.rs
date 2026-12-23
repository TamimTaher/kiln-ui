//! Text blacked out word by word until a press pulls the bars away. Each
//! word carries a bar as a pseudo-element; revealing scales the bars to
//! nothing one after another and lets the ink show. A real button, with a
//! pressed state. With reduced motion the bars appear and vanish at once.

use super::text_fx::words;
use leptos::prelude::*;

// A word's ink shows only once its bar has started to leave.
const STYLE: &str = "[data-slot=redact-text] [data-word]{position:relative;--at:calc(var(--i) * 45ms);transition:color 0s calc(var(--at) + 120ms)}\
[data-slot=redact-text] [data-word]::after{content:'';position:absolute;inset:.1em -.14em;border-radius:.15em;background:var(--redact-text-color,var(--foreground));transform-origin:100% 50%;transition:scale 420ms cubic-bezier(.6,0,.2,1) var(--at)}\
[data-slot=redact-text][aria-pressed=false] [data-word]{color:transparent}\
[data-slot=redact-text][aria-pressed=true] [data-word]::after{scale:0 1}\
@media (prefers-reduced-motion:reduce){[data-slot=redact-text] [data-word],[data-slot=redact-text] [data-word]::after{transition:none}}";

#[component]
pub fn RedactText(
    /// The text.
    #[prop(into)]
    text: String,
    /// Holds whether the text shows. Without it the component keeps its own state.
    #[prop(optional)]
    revealed: Option<RwSignal<bool>>,
    /// The bars' color, any CSS color. The theme's foreground by default.
    #[prop(optional, into)]
    color: Option<String>,
    #[prop(optional, into)] class: String,
) -> impl IntoView {
    let revealed = revealed.unwrap_or_else(|| RwSignal::new(false));
    view! {
        <button
            type="button"
            aria-label=move || (!revealed.get()).then_some("Redacted text. Activate to reveal.")
            aria-pressed=move || revealed.get().to_string()
            class=format!("cursor-pointer rounded-sm text-start outline-none focus-visible:ring-2 focus-visible:ring-ring focus-visible:ring-offset-2 focus-visible:ring-offset-background {class}")
            data-slot="redact-text"
            style=color.map(|color| format!("--redact-text-color:{color}"))
            on:click=move |_| revealed.update(|revealed| *revealed = !*revealed)
        >
            <style>{STYLE}</style>
            <span aria-hidden=move || (!revealed.get()).then_some("true")>{words(&text, "")}</span>
        </button>
    }
}
