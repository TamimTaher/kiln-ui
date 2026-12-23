//! Text that comes into focus a word (or a character) at a time: each one
//! fades in from a blur and a small drop, one after the other, once the
//! text scrolls into view. The `blur-text` keyframes run on each word,
//! delayed by its index; an IntersectionObserver on the text starts them.
//! With reduced motion the text is simply there.

use super::text_fx::{chars_of, complete_on_last, complete_when_still, counts, in_view, parts, Trigger};
use leptos::html::Span;
use leptos::prelude::*;

const STYLE: &str = "@keyframes blur-text{0%{filter:blur(10px);opacity:0;translate:0 var(--blur-text-y,-0.5em)}50%{filter:blur(5px);opacity:.5;translate:0 calc(var(--blur-text-y,-0.5em) * -0.1)}100%{filter:blur(0);opacity:1;translate:0 0}}";

/// Each unit that animates: the keyframes, delayed by its index.
const UNIT: &str = "inline-block animate-[blur-text_var(--blur-text-duration,700ms)_cubic-bezier(0.25,1,0.5,1)_calc(var(--blur-text-index,0)*var(--blur-text-stagger,150ms))_both] group-data-[view=out]/blur-text:[animation-play-state:paused] motion-reduce:animate-none";

/// What animates in: whole words, or each character.
#[derive(Clone, Copy, PartialEq, Default)]
pub enum BlurBy {
    #[default]
    Words,
    Characters,
}

/// Where each word or character comes in from.
#[derive(Clone, Copy, PartialEq, Default)]
pub enum BlurFrom {
    #[default]
    Top,
    Bottom,
}

#[component]
pub fn BlurText(
    /// The text.
    #[prop(into)]
    text: String,
    #[prop(optional)] by: BlurBy,
    #[prop(optional)] direction: BlurFrom,
    /// How long one word or character takes to come into focus, in milliseconds (700).
    #[prop(optional, into)]
    duration: Option<u32>,
    /// The time between one word or character and the next, in milliseconds (150 for words, 40 for characters).
    #[prop(optional, into)]
    stagger: Option<u32>,
    /// When it plays: on mount, or once it scrolls into view.
    #[prop(default = Trigger::View)]
    trigger: Trigger,
    /// Called once the last word or character is in focus.
    #[prop(optional, into)]
    on_complete: Option<Callback<()>>,
    #[prop(optional, into)] class: String,
) -> impl IntoView {
    let root = NodeRef::<Span>::new();
    let seen = in_view(root, trigger == Trigger::Mount);
    // The last word or character, whose end is the whole text's.
    let (words, chars) = counts(&text);
    let last = if by == BlurBy::Words { words } else { chars }.saturating_sub(1);
    complete_when_still(seen, on_complete);
    let vars = format!(
        "{}--blur-text-stagger:{}ms;--blur-text-y:{}",
        duration.map(|d| format!("--blur-text-duration:{d}ms;")).unwrap_or_default(),
        stagger.unwrap_or(if by == BlurBy::Words { 150 } else { 40 }),
        if direction == BlurFrom::Top { "-0.5em" } else { "0.5em" },
    );
    let unit = move |index: usize, text: String| {
        view! {
            <span class=UNIT data-last=(index == last).then_some("") style=format!("--blur-text-index:{index}")>
                {text}
            </span>
        }
    };
    view! {
        <span class=format!("group/blur-text {class}") data-slot="blur-text" data-view=move || if seen.get() { "in" } else { "out" } node_ref=root>
            <style>{STYLE}</style>
            <span class="sr-only">{text.clone()}</span>
            <span aria-hidden="true" dir="auto" style=vars on:animationend=complete_on_last(on_complete)>
                {parts(&text)
                    .into_iter()
                    .map(|part| match (part.word, by) {
                        (None, _) => part.text.into_any(),
                        (Some(index), BlurBy::Words) => unit(index, part.text).into_any(),
                        // Characters stay in their word, so a line never breaks inside one.
                        (Some(_), BlurBy::Characters) => view! {
                            <span class="inline-block whitespace-nowrap">
                                {chars_of(&part.text).into_iter().enumerate().map(|(offset, ch)| unit(part.first_char + offset, ch)).collect_view()}
                            </span>
                        }
                        .into_any(),
                    })
                    .collect_view()}
            </span>
        </span>
    }
}
