//! Words that flip in place, one after another: the outgoing word lifts
//! away and blurs while the next one rises in letter by letter. A timer
//! counts the turns; each turn draws the letters anew, which starts their
//! keyframes again. Every word sits in the same grid cell, invisible, so
//! the widest one holds the width and nothing around it moves. It pauses
//! while the pointer is over it. With reduced motion the words swap in place.

use super::text_fx::chars_of;
use leptos::prelude::*;
use std::time::Duration;

const STYLE: &str = "@keyframes flip-words-in{from{filter:blur(8px);opacity:0;translate:0 .4em}}@keyframes flip-words-out{from{opacity:1}to{filter:blur(8px);opacity:0;scale:1.25;translate:var(--flip-words-x,.4em) -.7em}}";

#[component]
pub fn FlipWords(
    /// The words, shown in turn from the first; a word may be a few words.
    words: Vec<&'static str>,
    /// How long each word stays, in milliseconds.
    #[prop(default = 3000)]
    duration: u32,
    /// The time between one letter coming in and the next, in milliseconds (40).
    #[prop(optional, into)]
    stagger: Option<u32>,
    #[prop(optional, into)] class: String,
) -> impl IntoView {
    let tick = RwSignal::new(0_usize);
    let paused = RwSignal::new(false);
    let count = words.len();
    Effect::new(move |_| {
        let turn = tick.get();
        if paused.get() || count < 2 {
            return;
        }
        if let Ok(timer) = set_timeout_with_handle(move || { let _ = tick.try_set(turn + 1); }, Duration::from_millis(u64::from(duration))) {
            on_cleanup(move || timer.clear());
        }
    });
    let all = words.clone();
    view! {
        <span class=format!("group/flip-words {class}") data-slot="flip-words">
            <style>{STYLE}</style>
            <span class="sr-only">{words.join(", ")}</span>
            <span
                aria-hidden="true"
                class="inline-grid whitespace-pre [&:dir(rtl)]:[--flip-words-x:-0.4em]"
                dir="auto"
                style=stagger.map(|s| format!("--flip-words-stagger:{s}ms"))
                on:pointerenter=move |_| paused.set(true)
                on:pointerleave=move |_| paused.set(false)
            >
                // Every word, unseen in one cell: the widest sets the width.
                {all.into_iter().map(|word| view! { <span class="invisible [grid-area:1/1]">{word}</span> }).collect_view()}
                {move || {
                    let turn = tick.get();
                    let current = words.get(turn % count.max(1)).copied().unwrap_or_default();
                    // The word this turn replaces: none at first.
                    let previous = if turn > 0 { words.get((turn - 1) % count).copied().unwrap_or_default() } else { "" };
                    view! {
                        <span class="[grid-area:1/1]" data-slot="flip-words-word">
                            {chars_of(current)
                                .into_iter()
                                .enumerate()
                                .map(|(index, letter)| view! {
                                    <span
                                        class="inline-block motion-safe:animate-[flip-words-in_450ms_cubic-bezier(0.34,1.56,0.64,1)_calc(var(--flip-words-index,0)*var(--flip-words-stagger,40ms))_both]"
                                        style=format!("--flip-words-index:{index}")
                                    >
                                        {letter}
                                    </span>
                                })
                                .collect_view()}
                        </span>
                        <span class="pointer-events-none opacity-0 [grid-area:1/1] motion-safe:animate-[flip-words-out_500ms_cubic-bezier(0.4,0,1,1)_both]">
                            {previous}
                        </span>
                    }
                }}
            </span>
        </span>
    }
}
