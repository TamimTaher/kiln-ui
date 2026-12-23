//! Text with light running through it: each character brightens in turn,
//! start to end, then the light rests a moment and passes again, for a
//! status that's working ("Thinking…") or a headline that should glint.
//! Each character runs the `shimmering-text` color keyframes, delayed by
//! its place in the text, so one pass always takes the same time whatever
//! the text's length; `wave` adds a small lift in step. CSS only; with
//! reduced motion the text rests in its base color.

use super::text_fx::{chars_of, counts, motion_visible, parts};
use leptos::html::Span;
use leptos::prelude::*;

const STYLE: &str = "@keyframes shimmering-text{0%,24%,100%{color:var(--shimmering-text-color,var(--muted-foreground))}12%{color:var(--shimmering-text-shimmer-color,var(--foreground))}}\
@keyframes shimmering-text-wave{0%,24%,100%{scale:1;translate:0 0}12%{scale:1.04;translate:0 -.12em}}\
[data-slot=shimmering-text-char]{--shimmering-text-pass:var(--shimmering-text-duration,2s) ease-in-out calc(var(--shimmering-text-index,0) / var(--shimmering-text-count,1) * var(--shimmering-text-duration,2s) * .6) infinite;animation:shimmering-text var(--shimmering-text-pass)}\
[data-wave] [data-slot=shimmering-text-char]{animation:shimmering-text var(--shimmering-text-pass),shimmering-text-wave var(--shimmering-text-pass)}\
[data-slot=shimmering-text][data-paused] [data-slot=shimmering-text-char]{animation-play-state:paused}\
@media (prefers-reduced-motion:reduce){[data-slot=shimmering-text-char]{animation:none!important}}";

#[component]
pub fn ShimmeringText(
    /// The text. Its line breaks (`\n`) are kept.
    #[prop(into)]
    text: String,
    /// The text's color where the light isn't, any CSS color. The theme's muted foreground by default.
    #[prop(optional, into)]
    base_color: Option<String>,
    /// The color of the light as it passes each character. The theme's foreground by default.
    #[prop(optional, into)]
    shimmer_color: Option<String>,
    /// One pass of the light across the text, the short rest before the next one included, in milliseconds (2000).
    #[prop(optional, into)]
    duration: Option<u32>,
    /// Each character also lifts a little as the light passes it.
    #[prop(optional)]
    wave: bool,
    /// Suspends both animations until the span is back in view.
    #[prop(optional)] pause_offscreen: bool,
    #[prop(optional, into)] class: String,
) -> impl IntoView {
    let vars = format!(
        "--shimmering-text-count:{}{}{}{}",
        counts(&text).1.max(1),
        base_color.map(|c| format!(";--shimmering-text-color:{c}")).unwrap_or_default(),
        shimmer_color.map(|c| format!(";--shimmering-text-shimmer-color:{c}")).unwrap_or_default(),
        duration.map(|d| format!(";--shimmering-text-duration:{d}ms")).unwrap_or_default(),
    );
    let root = NodeRef::<Span>::new();
    let visible = pause_offscreen.then(|| motion_visible(root));
    view! {
        <span class=class data-slot="shimmering-text" node_ref=root data-paused=move || visible.filter(|visible| !visible.get()).map(|_| "")>
            <style>{STYLE}</style>
            <span class="sr-only">{text.clone()}</span>
            <span
                aria-hidden="true"
                class="whitespace-pre-line text-[color:var(--shimmering-text-color,var(--muted-foreground))]"
                data-wave=wave.then_some("")
                dir="auto"
                style=vars
            >
                {parts(&text)
                    .into_iter()
                    .map(|part| match part.word {
                        None => part.text.into_any(),
                        // Characters stay in their word, so a line never breaks inside one.
                        Some(_) => view! {
                            <span class="inline-block whitespace-nowrap">
                                {chars_of(&part.text)
                                    .into_iter()
                                    .enumerate()
                                    .map(|(offset, ch)| view! {
                                        <span class="inline-block" data-slot="shimmering-text-char" style=format!("--shimmering-text-index:{}", part.first_char + offset)>
                                            {ch}
                                        </span>
                                    })
                                    .collect_view()}
                            </span>
                        }
                        .into_any(),
                    })
                    .collect_view()}
            </span>
        </span>
    }
}
