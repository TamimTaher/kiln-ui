//! Text that appears as if it were being generated: word after word in
//! quick succession, each one there at once but soft, then slowly coming
//! into focus where it stands. The `text-generate-effect` keyframes run on
//! each word, its opacity ahead of its blur, delayed by its index; nothing
//! moves. With reduced motion the text is simply there.

use super::text_fx::{complete_on_last, complete_when_still, counts, in_view, parts, Trigger};
use leptos::html::Span;
use leptos::prelude::*;

const STYLE: &str = "@keyframes text-generate-effect{0%{filter:blur(var(--text-generate-effect-blur,8px));opacity:0}40%{opacity:1}100%{filter:blur(0);opacity:1}}";

/// Each word: the keyframes, delayed by its index.
const WORD: &str = "inline-block animate-[text-generate-effect_var(--text-generate-effect-duration,1000ms)_ease-out_calc(var(--text-generate-effect-index,0)*var(--text-generate-effect-stagger,80ms))_both] group-data-[view=out]/text-generate-effect:[animation-play-state:paused] motion-reduce:animate-none";

#[component]
pub fn TextGenerateEffect(
    /// The text. Its line breaks (`\n`) are kept.
    #[prop(into)]
    text: String,
    /// Whether each word comes into focus from a blur; `false` only fades it in.
    #[prop(default = true)]
    blur: bool,
    /// How long one word takes to come into focus, in milliseconds (1000); it's there in the first half, sharp by the end.
    #[prop(optional, into)]
    duration: Option<u32>,
    /// The time between one word appearing and the next, in milliseconds (80).
    #[prop(optional, into)]
    stagger: Option<u32>,
    /// When it plays: on mount, or once it scrolls into view.
    #[prop(default = Trigger::Mount)]
    trigger: Trigger,
    /// Called once the last word is in focus.
    #[prop(optional, into)]
    on_complete: Option<Callback<()>>,
    #[prop(optional, into)] class: String,
) -> impl IntoView {
    let root = NodeRef::<Span>::new();
    let seen = in_view(root, trigger == Trigger::Mount);
    complete_when_still(seen, on_complete);
    // The last word, whose end is the whole text's.
    let last = counts(&text).0.saturating_sub(1);
    let vars = [
        (!blur).then(|| "--text-generate-effect-blur:0px".to_string()),
        duration.map(|d| format!("--text-generate-effect-duration:{d}ms")),
        stagger.map(|s| format!("--text-generate-effect-stagger:{s}ms")),
    ]
    .into_iter()
    .flatten()
    .collect::<Vec<_>>()
    .join(";");
    view! {
        <span class=format!("group/text-generate-effect {class}") data-slot="text-generate-effect" data-view=move || if seen.get() { "in" } else { "out" } node_ref=root>
            <style>{STYLE}</style>
            <span class="sr-only">{text.clone()}</span>
            <span aria-hidden="true" class="whitespace-pre-line" dir="auto" style=vars on:animationend=complete_on_last(on_complete)>
                {parts(&text)
                    .into_iter()
                    .map(|part| match part.word {
                        None => part.text.into_any(),
                        Some(index) => view! {
                            <span class=WORD data-last=(index == last).then_some("") style=format!("--text-generate-effect-index:{index}")>
                                {part.text}
                            </span>
                        }
                        .into_any(),
                    })
                    .collect_view()}
            </span>
        </span>
    }
}
