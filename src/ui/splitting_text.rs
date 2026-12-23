//! Text split into characters, words or lines that slide into place one
//! after the other, from the end of the line by default. The
//! `splitting-text` keyframes run on each unit from an offset and
//! transparent, delayed by its index; with the View trigger an
//! IntersectionObserver on the text starts them. With reduced motion the
//! text is simply there.

use super::text_fx::{chars_of, complete_on_last, complete_when_still, counts, in_view, parts, Trigger};
use leptos::html::Span;
use leptos::prelude::*;

const STYLE: &str = "@keyframes splitting-text{from{filter:var(--splitting-text-filter,none);opacity:0;translate:calc(var(--splitting-text-dx,0) * var(--splitting-text-distance,1.5em)) calc(var(--splitting-text-dy,0) * var(--splitting-text-distance,1.5em))}}";

/// Each unit that slides in: the keyframes, delayed by its index.
const UNIT: &str = "inline-block animate-[splitting-text_var(--splitting-text-duration,700ms)_cubic-bezier(0.22,1,0.36,1)_calc(var(--splitting-text-delay,0ms)_+_var(--splitting-text-index,0)*var(--splitting-text-stagger,50ms))_both] group-data-[view=out]/splitting-text:[animation-play-state:paused] motion-reduce:animate-none";

/// What slides in on its own: each character, each word, or each line (the
/// text's line breaks).
#[derive(Clone, Copy, PartialEq, Default)]
pub enum SplitBy {
    #[default]
    Characters,
    Words,
    Lines,
}

/// Where each one slides in from: the end of the line (the right, in a
/// left-to-right text), its start, above or below.
#[derive(Clone, Copy, PartialEq, Default)]
pub enum SplitFrom {
    #[default]
    End,
    Start,
    Top,
    Bottom,
}

#[component]
pub fn SplittingText(
    /// The text. Its line breaks (`\n`) are kept.
    #[prop(into)]
    text: String,
    #[prop(optional)] by: SplitBy,
    #[prop(optional)] direction: SplitFrom,
    /// How long one character, word or line takes to slide in, in milliseconds (700).
    #[prop(optional, into)]
    duration: Option<u32>,
    /// The time between one and the next, in milliseconds (50 for characters, 200 for words, 300 for lines).
    #[prop(optional, into)]
    stagger: Option<u32>,
    /// The wait before the first one slides in, in milliseconds (0).
    #[prop(optional, into)]
    delay: Option<u32>,
    /// When it plays: on mount, or once it scrolls into view.
    #[prop(default = Trigger::Mount)]
    trigger: Trigger,
    /// Called once the last character, word or line is in place.
    #[prop(optional, into)]
    on_complete: Option<Callback<()>>,
    #[prop(optional, into)] class: String,
) -> impl IntoView {
    let root = NodeRef::<Span>::new();
    let seen = in_view(root, trigger == Trigger::Mount);
    complete_when_still(seen, on_complete);
    // The last unit, whose end is the whole text's.
    let (words, chars) = counts(&text);
    let last = match by {
        SplitBy::Characters => chars,
        SplitBy::Words => words,
        SplitBy::Lines => text.lines().count(),
    }
    .saturating_sub(1);
    let vars = format!(
        "--splitting-text-stagger:{}ms{}{}",
        stagger.unwrap_or(match by {
            SplitBy::Characters => 50,
            SplitBy::Words => 200,
            SplitBy::Lines => 300,
        }),
        delay.map(|d| format!(";--splitting-text-delay:{d}ms")).unwrap_or_default(),
        duration.map(|d| format!(";--splitting-text-duration:{d}ms")).unwrap_or_default(),
    );
    // Where units come from, as a direction (-1, 0, 1) on each axis; the
    // line's start and end follow the text's own direction.
    let from = match direction {
        SplitFrom::End => "[--splitting-text-dx:1] [&:dir(rtl)]:[--splitting-text-dx:-1]",
        SplitFrom::Start => "[--splitting-text-dx:-1] [&:dir(rtl)]:[--splitting-text-dx:1]",
        SplitFrom::Top => "[--splitting-text-dy:-1]",
        SplitFrom::Bottom => "[--splitting-text-dy:1]",
    };
    let unit = move |index: usize, text: String| {
        view! {
            <span class=UNIT data-last=(index == last).then_some("") style=format!("--splitting-text-index:{index}")>
                {text}
            </span>
        }
    };
    let units = if by == SplitBy::Lines {
        text.lines().enumerate().map(|(index, line)| view! { <span class="block">{unit(index, line.to_string())}</span> }.into_any()).collect_view()
    } else {
        parts(&text)
            .into_iter()
            .map(|part| match part.word {
                None => part.text.into_any(),
                // A word's pieces stay together, so a line never breaks inside one.
                Some(word) => view! {
                    <span class="inline-block whitespace-nowrap">
                        {if by == SplitBy::Words {
                            unit(word, part.text).into_any()
                        } else {
                            chars_of(&part.text).into_iter().enumerate().map(|(offset, ch)| unit(part.first_char + offset, ch)).collect_view().into_any()
                        }}
                    </span>
                }
                .into_any(),
            })
            .collect_view()
    };
    view! {
        <span class=format!("group/splitting-text {class}") data-slot="splitting-text" data-view=move || if seen.get() { "in" } else { "out" } node_ref=root>
            <style>{STYLE}</style>
            <span class="sr-only">{text.clone()}</span>
            <span aria-hidden="true" class=format!("whitespace-pre-line {from}") dir="auto" style=vars on:animationend=complete_on_last(on_complete)>
                {units}
            </span>
        </span>
    }
}
