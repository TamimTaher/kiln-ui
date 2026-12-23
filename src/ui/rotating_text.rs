//! Texts that roll through a window like a slot machine's reel: each letter
//! of the outgoing text rolls out of sight while the same letter of the
//! next rolls in behind it, one letter after the other. A timer counts the
//! turns; each turn draws the letters anew, which starts their keyframes
//! again. The window fades out at its top and bottom edges, so letters roll
//! over a drum rather than off a cliff. Every text sits in the same grid
//! cell, invisible, so the widest holds the width. It pauses while the
//! pointer is over it. With reduced motion the texts swap in place.

use super::text_fx::{chars_of, motion_visible};
use leptos::html::Span;
use leptos::prelude::*;
use std::time::Duration;

const STYLE: &str = "@keyframes rotating-text-in{from{opacity:0;translate:0 var(--rotating-text-y,100%)}15%{opacity:1}}@keyframes rotating-text-out{from{opacity:1;translate:0 0}85%{opacity:1}to{opacity:0;translate:0 calc(var(--rotating-text-y,100%) * -1)}}";

/// A letter rolling in, and one rolling out, each delayed by its place in the text.
const ROLL_IN: &str = "inline-block motion-safe:animate-[rotating-text-in_650ms_cubic-bezier(0.34,1.32,0.64,1)_calc(var(--rotating-text-index,0)*var(--rotating-text-stagger,30ms))_both]";
const ROLL_OUT: &str = "inline-block opacity-0 motion-safe:animate-[rotating-text-out_650ms_cubic-bezier(0.34,1.32,0.64,1)_calc(var(--rotating-text-index,0)*var(--rotating-text-stagger,30ms))_both]";

/// Which way the texts roll: up, the next rising from below, or down.
#[derive(Clone, Copy, PartialEq, Default)]
pub enum RotateDirection {
    #[default]
    Up,
    Down,
}

/// A label that slides to an identical copy without shifting its baseline.
#[component]
pub fn SlidingText(
    #[prop(into)] text: String,
    /// Parent controls can trigger the slide on hover, focus, or activation.
    #[prop(optional, into)] active: MaybeProp<bool>,
    #[prop(optional)] direction: RotateDirection,
    #[prop(optional, into)] class: String,
) -> impl IntoView {
    let distance = if direction == RotateDirection::Up { "-160%" } else { "160%" };
    const SLIDE: &str = "col-start-1 row-start-1 motion-safe:transition-[translate] motion-safe:duration-250 motion-safe:ease-in-out";
    view! {
        <span data-slot="sliding-text" class=format!("group/sliding-text inline-grid overflow-clip {class}")
            style:--sliding-text-distance=distance data-active=move || active.get().filter(|value| *value).map(|_| "")>
            <span class=format!("{SLIDE} motion-safe:group-data-active/sliding-text:translate-y-(--sliding-text-distance)")>{text.clone()}</span>
            <span aria-hidden="true" class=format!("{SLIDE} hidden motion-safe:inline-block -translate-y-(--sliding-text-distance) group-data-active/sliding-text:translate-y-0")>{text}</span>
        </span>
    }
}

#[component]
pub fn RotatingText(
    /// The texts, shown in turn from the first; a text may be a few words.
    texts: Vec<&'static str>,
    #[prop(optional)] direction: RotateDirection,
    /// How long each text stays, in milliseconds.
    #[prop(default = 2500)]
    duration: u32,
    /// The time between one letter rolling and the next, in milliseconds (30); 0 rolls the whole text at once.
    #[prop(optional, into)]
    stagger: Option<u32>,
    /// Suspends the next word change while offscreen or in a hidden tab.
    #[prop(optional)] pause_offscreen: bool,
    #[prop(optional, into)] class: String,
) -> impl IntoView {
    let tick = RwSignal::new(0_usize);
    let paused = RwSignal::new(false);
    let root = NodeRef::<Span>::new();
    let visible = pause_offscreen.then(|| motion_visible(root));
    let count = texts.len();
    Effect::new(move |_| {
        let turn = tick.get();
        if paused.get() || count < 2 || visible.is_some_and(|visible| !visible.get()) {
            return;
        }
        if let Ok(timer) = set_timeout_with_handle(move || { let _ = tick.try_set(turn + 1); }, Duration::from_millis(u64::from(duration))) {
            on_cleanup(move || timer.clear());
        }
    });
    let vars = format!(
        "{}--rotating-text-y:{}",
        stagger.map(|s| format!("--rotating-text-stagger:{s}ms;")).unwrap_or_default(),
        if direction == RotateDirection::Up { "100%" } else { "-100%" },
    );
    let letters = |text: &str, class: &'static str| {
        chars_of(text)
            .into_iter()
            .enumerate()
            .map(|(index, letter)| view! { <span class=class style=format!("--rotating-text-index:{index}")>{letter}</span> })
            .collect_view()
    };
    let all = texts.clone();
    view! {
        <span class=format!("group/rotating-text {class}") data-slot="rotating-text" node_ref=root>
            <style>{STYLE}</style>
            <span class="sr-only">{texts.join(", ")}</span>
            // The window: room above and below for the reel, faded at its edges, given back by the margins.
            <span
                aria-hidden="true"
                class="-my-[0.3em] inline-grid whitespace-pre py-[0.3em] [mask-image:linear-gradient(transparent,#000_0.25em,#000_calc(100%_-_0.25em),transparent)]"
                dir="auto"
                style=vars
                on:pointerenter=move |_| paused.set(true)
                on:pointerleave=move |_| paused.set(false)
            >
                // Every text, unseen in one cell: the widest sets the width.
                {all.into_iter().map(|text| view! { <span class="invisible [grid-area:1/1]">{text}</span> }).collect_view()}
                {move || {
                    let turn = tick.get();
                    let current = texts.get(turn % count.max(1)).copied().unwrap_or_default();
                    // The text this turn replaces: none at first.
                    let previous = if turn > 0 { texts.get((turn - 1) % count).copied().unwrap_or_default() } else { "" };
                    view! {
                        <span class="[grid-area:1/1]" data-slot="rotating-text-word">
                            {letters(current, ROLL_IN)}
                        </span>
                        <span class="pointer-events-none [grid-area:1/1]">
                            {letters(previous, ROLL_OUT)}
                        </span>
                    }
                }}
            </span>
        </span>
    }
}
