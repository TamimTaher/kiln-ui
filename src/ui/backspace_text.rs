//! A typewriter that changes its mind: it types a phrase, holds it,
//! backspaces it away and types the next. Every phrase sits unseen in the
//! same grid cell, so the longest holds the width. A timer does the
//! typing; with reduced motion each phrase appears and leaves whole.

use super::text_fx::{every, reduced_motion};
use leptos::prelude::*;

const STYLE: &str = "@keyframes backspace-text-caret{50%{opacity:0}}";

#[component]
pub fn BackspaceText(
    /// The phrases, typed in turn from the first.
    texts: Vec<&'static str>,
    /// The time per character, typed or deleted, in milliseconds.
    #[prop(default = 70)]
    speed: u32,
    /// How long a finished phrase stands, in milliseconds.
    #[prop(default = 1600)]
    hold: u32,
    /// Whether the caret shows.
    #[prop(default = true)]
    cursor: bool,
    #[prop(optional, into)] class: String,
) -> impl IntoView {
    let count = texts.len().max(1);
    let lengths: Vec<usize> = texts.iter().map(|text| text.chars().count()).collect();
    let hold = hold / speed.max(1);
    let whole = reduced_motion();
    // Which phrase, how many of its characters show, whether it's being deleted, ticks left to wait.
    let state = RwSignal::new((0_usize, 0_usize, false, 0_u32));
    every(speed, move || {
        state.update(|(index, shown, deleting, wait)| {
            let length = lengths.get(*index % count).copied().unwrap_or(0);
            if *wait > 0 {
                *wait -= 1;
            } else if !*deleting && *shown < length {
                *shown = if whole { length } else { *shown + 1 };
                if *shown == length {
                    *wait = hold;
                }
            } else if !*deleting {
                *deleting = true;
            } else if *shown > 0 {
                *shown = if whole { 0 } else { *shown - 1 };
            } else {
                (*deleting, *index) = (false, *index + 1);
            }
        })
    });
    let spoken = texts.join(", ");
    let sizers = texts.clone();
    view! {
        <span class=class data-slot="backspace-text">
            <style>{STYLE}</style>
            <span class="sr-only">{spoken}</span>
            <span aria-hidden="true" class="inline-grid whitespace-pre text-start">
                // Every phrase, unseen in one cell: the longest sets the width.
                {sizers.into_iter().map(|text| view! { <span class="invisible [grid-area:1/1]">{text}</span> }).collect_view()}
                <span class="[grid-area:1/1]">
                    {move || state.with(|&(index, shown, ..)| texts.get(index % count).map(|text| text.chars().take(shown).collect::<String>()).unwrap_or_default())}
                    {cursor.then(|| view! {
                        <span class="-mx-px inline-block h-[1.05em] w-0.5 translate-y-[0.16em] bg-current motion-safe:animate-[backspace-text-caret_1s_steps(1)_infinite]"></span>
                    })}
                </span>
            </span>
        </span>
    }
}
