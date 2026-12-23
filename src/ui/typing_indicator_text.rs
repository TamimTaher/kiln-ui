//! The line a chat shows while the other side writes: optional words, then
//! three dots that hop one after another on a keyframe animation, each a
//! beat behind the last. A polite status, announced by its words. With
//! reduced motion the dots fade in turn instead of hopping.

use leptos::prelude::*;

const STYLE: &str = "@keyframes typing-indicator-text{0%,60%,100%{translate:0 0;opacity:.35}30%{translate:0 -.32em;opacity:1}}\
@keyframes typing-indicator-text-fade{0%,60%,100%{opacity:.3}30%{opacity:1}}\
[data-slot=typing-indicator-text-dots]>span{width:.28em;height:.28em;border-radius:50%;background:currentColor;animation:typing-indicator-text 1.2s ease-in-out calc(var(--i) * 160ms) infinite}\
@media (prefers-reduced-motion:reduce){[data-slot=typing-indicator-text-dots]>span{animation-name:typing-indicator-text-fade}}";

#[component]
pub fn TypingIndicatorText(
    /// Who is typing, in words. Without it only the dots show.
    #[prop(optional, into)]
    text: String,
    /// What screen readers hear when there are no words.
    #[prop(default = "Typing".to_string(), into)]
    label: String,
    #[prop(optional, into)] class: String,
) -> impl IntoView {
    let wordless = text.is_empty();
    view! {
        <span class=format!("inline-flex items-baseline gap-[0.35em] {class}") data-slot="typing-indicator-text" role="status">
            <style>{STYLE}</style>
            {if wordless { view! { <span class="sr-only">{label}</span> }.into_any() } else { text.into_any() }}
            <span aria-hidden="true" class="inline-flex items-center gap-[0.18em]" data-slot="typing-indicator-text-dots">
                {(0..3).map(|dot| view! { <span style=format!("--i:{dot}")></span> }).collect_view()}
            </span>
        </span>
    }
}
