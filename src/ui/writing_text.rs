//! Words that arrive at the pace of speech: each fades up into place, and
//! the wait before the next depends on how long the word was. The delays
//! are worked out from the letters; the motion is one keyframe animation.
//! With reduced motion the text is simply there.

use super::text_fx::{complete_on_last, complete_when_still, in_view, parts, Trigger};
use leptos::html::Span;
use leptos::prelude::*;

const STYLE: &str = "@keyframes writing-text{from{opacity:0;translate:0 .18em}}\
[data-slot=writing-text] [data-word]{display:inline-block;animation:writing-text 420ms ease-out both}\
[data-slot=writing-text][data-view=out] [data-word]{animation-play-state:paused}\
@media (prefers-reduced-motion:reduce){[data-slot=writing-text] [data-word]{animation:none}}";

/// Each word's wait before it arrives, in milliseconds: the letters of all
/// the words before it, times `pace`, plus a breath after a comma or a
/// full stop.
pub fn delays(text: &str, pace: u32) -> Vec<u32> {
    let mut at = 0;
    text.split_whitespace()
        .map(|word| {
            let mine = at;
            let breath = if word.ends_with(['.', ',', ';', ':', '!', '?']) { 4 } else { 0 };
            at += (word.chars().count() as u32 + 1 + breath) * pace;
            mine
        })
        .collect()
}

#[component]
pub fn WritingText(
    /// The text.
    #[prop(into)]
    text: String,
    /// The time each letter of a word adds before the next word, in milliseconds.
    #[prop(default = 45)]
    pace: u32,
    #[prop(default = Trigger::View)] trigger: Trigger,
    /// Called once the last word is in place.
    #[prop(optional, into)]
    on_complete: Option<Callback<()>>,
    #[prop(optional, into)] class: String,
) -> impl IntoView {
    let root = NodeRef::<Span>::new();
    let seen = in_view(root, trigger == Trigger::Mount);
    complete_when_still(seen, on_complete);
    let waits = delays(&text, pace);
    let last = waits.len().saturating_sub(1);
    view! {
        <span class=class data-slot="writing-text" data-view=move || if seen.get() { "in" } else { "out" } node_ref=root>
            <style>{STYLE}</style>
            <span class="sr-only">{text.clone()}</span>
            <span aria-hidden="true" on:animationend=complete_on_last(on_complete)>
                {parts(&text)
                    .into_iter()
                    .map(|part| match part.word {
                        None => part.text.into_any(),
                        Some(index) => view! {
                            <span data-last=(index == last).then_some("") data-word="" style=format!("animation-delay:{}ms", waits[index])>{part.text}</span>
                        }
                        .into_any(),
                    })
                    .collect_view()}
            </span>
        </span>
    }
}

#[cfg(test)]
mod tests {
    use super::delays;

    #[test]
    fn long_words_and_stops_hold_the_line() {
        // "Hi," is 3 letters + 1 + a breath of 4; "there" is 5 + 1.
        assert_eq!(delays("Hi, there you", 10), [0, 80, 140]);
        assert!(delays("", 10).is_empty());
    }
}
