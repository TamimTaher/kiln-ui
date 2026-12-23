//! A row of reels, one per character position, each holding that position's
//! letter from every text. To change text the reels roll on by one row,
//! each a moment after the last. Every reel ends on a copy of its first
//! letter: once the row has rolled there it jumps back to the real first
//! row, unseen, so the loop never rewinds. With reduced motion the letters
//! change in place.

use super::text_fx::{every, graphemes_of, parts};
use leptos::prelude::*;
use std::time::Duration;

/// One reel's roll, in milliseconds (the transition's duration below).
const ROLL: u32 = 600;
const FLIP: &str = "@keyframes flip-letter-in{from{transform:perspective(8em) rotateX(-90deg);opacity:0}}\
@keyframes flip-letter-out{from{transform:perspective(8em) rotateX(0);opacity:1}to{transform:perspective(8em) rotateX(90deg);opacity:0}}";

/// Rolls a single line over in place, with separate front and back faces.
#[component]
pub fn FlipText(
    #[prop(into)] text: String,
    #[prop(default = 65)] stagger: u32,
    #[prop(optional, into)] class: String,
) -> impl IntoView {
    let mut index = 0_u64;
    view! {
        <span data-slot="flip-text" class=class>
            <style>{FLIP}</style>
            <span class="sr-only">{text.clone()}</span>
            <span aria-hidden="true" class="whitespace-pre-wrap">
                {parts(&text).into_iter().map(|part| {
                    if part.word.is_none() { return part.text.into_any(); }
                    view! {
                        <span class="inline-block whitespace-nowrap">
                            {graphemes_of(&part.text).into_iter().map(|letter| {
                                let delay = index * u64::from(stagger);
                                index += 1;
                                view! {
                                    <span class="inline-grid" style=format!("--flip-delay:{delay}ms")>
                                        <span class="col-start-1 row-start-1 opacity-0 motion-safe:animate-[flip-letter-out_450ms_ease-out_var(--flip-delay)_both] [transform-origin:center_25%]">{letter.clone()}</span>
                                        <span data-slot="flip-text-letter" class="col-start-1 row-start-1 motion-safe:animate-[flip-letter-in_450ms_ease-out_calc(var(--flip-delay)+150ms)_both] origin-bottom">{letter}</span>
                                    </span>
                                }
                            }).collect_view()}
                        </span>
                    }.into_any()
                }).collect_view()}
            </span>
        </span>
    }
}

#[component]
pub fn RollingText(
    /// The texts, shown in turn from the first. Shorter ones are padded with spaces.
    texts: Vec<&'static str>,
    /// How long each text stays, in milliseconds.
    #[prop(default = 2400)]
    duration: u32,
    /// The time between one reel starting and the next, in milliseconds.
    #[prop(default = 40)]
    stagger: u32,
    #[prop(optional, into)] class: String,
) -> impl IntoView {
    let count = texts.len().max(1);
    let rows: Vec<Vec<char>> = texts.iter().map(|text| text.chars().collect()).collect();
    let reels = rows.iter().map(Vec::len).max().unwrap_or(0);
    let turn = RwSignal::new(0_usize);
    let snap = RwSignal::new(false);
    if texts.len() > 1 {
        every(duration, move || {
            turn.update(|turn| *turn += 1);
            if turn.get_untracked() == count {
                // On the copy of the first row: once every reel has landed, jump to the real one.
                let landed = Duration::from_millis(u64::from(ROLL + reels as u32 * stagger + 60));
                set_timeout(
                    move || {
                        let _ = snap.try_set(true);
                        let _ = turn.try_set(0);
                        set_timeout(move || { let _ = snap.try_set(false); }, Duration::from_millis(60));
                    },
                    landed,
                );
            }
        });
    }
    view! {
        <span class=class data-slot="rolling-text">
            <span class="sr-only">{texts.join(", ")}</span>
            <span aria-hidden="true" class="inline-flex" dir="ltr">
                {(0..reels)
                    .map(|reel| view! {
                        <span class="inline-block h-[1lh] overflow-y-clip align-bottom">
                            <span
                                class="flex flex-col items-center transition-[translate] duration-[600ms] ease-[cubic-bezier(0.6,0,0.2,1)] data-[snap]:transition-none motion-reduce:transition-none"
                                data-snap=move || snap.get().then_some("")
                                style=move || format!("translate:0 calc({} * -1lh);transition-delay:{}ms", turn.get(), reel as u32 * stagger)
                            >
                                {(0..=count)
                                    .map(|row| {
                                        let letter = rows.get(row % count).and_then(|row| row.get(reel)).copied().unwrap_or(' ');
                                        view! { <span class="h-[1lh] whitespace-pre">{letter.to_string()}</span> }
                                    })
                                    .collect_view()}
                            </span>
                        </span>
                    })
                    .collect_view()}
            </span>
        </span>
    }
}
