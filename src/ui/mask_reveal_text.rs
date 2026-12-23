//! Words that rise into view from behind a mask: each word sits in a
//! clipped box with its place already held, and a keyframe animation slides
//! its ink in, delayed by its place in the line. With reduced motion the
//! text is simply there.

use super::text_fx::{entrance, parts, Trigger};
use leptos::prelude::*;

// The box is a little taller than the line, so descenders aren't clipped at rest.
const STYLE: &str = "@keyframes mask-reveal-text{from{translate:0 var(--mask-reveal-text-y,115%)}}\
[data-slot=mask-reveal-text] [data-word]{display:inline-block;overflow:hidden;vertical-align:bottom;padding-block:.12em;margin-block:-.12em}\
[data-slot=mask-reveal-text] [data-word]>span{display:inline-block;animation:mask-reveal-text var(--mask-reveal-text-duration,700ms) cubic-bezier(.2,.8,.2,1) calc(var(--i) * var(--mask-reveal-text-stagger,70ms)) both}\
[data-slot=mask-reveal-text][data-view=out] [data-word]>span{animation-play-state:paused}\
@media (prefers-reduced-motion:reduce){[data-slot=mask-reveal-text] [data-word]>span{animation:none}}";

/// Which edge each word comes from behind.
#[derive(Clone, Copy, PartialEq, Default)]
pub enum RevealFrom {
    #[default]
    Bottom,
    Top,
}

#[component]
pub fn MaskRevealText(
    /// The text.
    #[prop(into)]
    text: String,
    #[prop(optional)] from: RevealFrom,
    /// How long one word takes to arrive, in milliseconds (700).
    #[prop(optional, into)]
    duration: Option<u32>,
    /// The time between one word and the next, in milliseconds (70).
    #[prop(optional, into)]
    stagger: Option<u32>,
    #[prop(default = Trigger::View)] trigger: Trigger,
    #[prop(optional, into)] class: String,
) -> impl IntoView {
    let (root, view) = entrance(trigger);
    let vars = format!(
        "--mask-reveal-text-y:{}{}{}",
        if from == RevealFrom::Bottom { "115%" } else { "-115%" },
        duration.map(|d| format!(";--mask-reveal-text-duration:{d}ms")).unwrap_or_default(),
        stagger.map(|s| format!(";--mask-reveal-text-stagger:{s}ms")).unwrap_or_default(),
    );
    view! {
        <span class=class data-slot="mask-reveal-text" data-view=view node_ref=root style=vars>
            <style>{STYLE}</style>
            <span class="sr-only">{text.clone()}</span>
            <span aria-hidden="true">
                {parts(&text)
                    .into_iter()
                    .map(|part| match part.word {
                        None => part.text.into_any(),
                        Some(index) => view! { <span data-word="" style=format!("--i:{index}")><span>{part.text}</span></span> }.into_any(),
                    })
                    .collect_view()}
            </span>
        </span>
    }
}
