//! Letters that each spin through a strip of random ones and land on their
//! own. Behind every character is a column: random letters of its kind,
//! then the real one at the bottom, which is where the column rests; a
//! keyframe animation starts it at the top and rolls it down to rest,
//! each a moment after the last. The random rows take no width, so the
//! line is set as it will end. With reduced motion the text is simply there.

use super::text_fx::{entrance, parts, random_char, Trigger};
use leptos::prelude::*;

const STYLE: &str = "@keyframes shuffle{from{translate:0 0}}\
[data-slot=shuffle] [data-char]{display:inline-block;height:1lh;overflow-y:clip;vertical-align:bottom}\
[data-slot=shuffle] [data-reel]{display:flex;flex-direction:column;translate:0 calc(-100% + 1lh);animation:shuffle var(--shuffle-duration,900ms) cubic-bezier(.2,.7,.2,1) calc(var(--i) * var(--shuffle-stagger,45ms)) both}\
[data-slot=shuffle] [data-reel]>span{display:flex;justify-content:center;height:1lh;white-space:pre}\
[data-slot=shuffle] [data-reel]>span:not(:last-child){width:0;min-width:100%}\
[data-slot=shuffle][data-view=out] [data-reel]{animation-play-state:paused}\
@media (prefers-reduced-motion:reduce){[data-slot=shuffle] [data-reel]{animation:none}}";

/// A random character of the same kind as `ch`; punctuation stays itself.
fn like(ch: char) -> char {
    match ch {
        'a'..='z' => random_char("abcdefghijklmnopqrstuvwxyz"),
        'A'..='Z' => random_char("ABCDEFGHIJKLMNOPQRSTUVWXYZ"),
        '0'..='9' => random_char("0123456789"),
        _ => ch,
    }
}

#[component]
pub fn Shuffle(
    /// The text.
    #[prop(into)]
    text: String,
    /// How many random letters pass before the real one.
    #[prop(default = 6)]
    rows: usize,
    /// How long one reel rolls, in milliseconds (900).
    #[prop(optional, into)]
    duration: Option<u32>,
    /// The time between one reel and the next, in milliseconds (45).
    #[prop(optional, into)]
    stagger: Option<u32>,
    /// Rolls again each time the pointer enters.
    #[prop(optional)]
    hover: bool,
    #[prop(default = Trigger::View)] trigger: Trigger,
    #[prop(optional, into)] class: String,
) -> impl IntoView {
    let (root, view) = entrance(trigger);
    let again = RwSignal::new(0_u32);
    let vars = [duration.map(|d| format!("--shuffle-duration:{d}ms")), stagger.map(|s| format!("--shuffle-stagger:{s}ms"))].into_iter().flatten().collect::<Vec<_>>().join(";");
    let spoken = text.clone();
    view! {
        <span class=class data-slot="shuffle" data-view=view node_ref=root style=vars on:pointerenter=move |_| if hover { again.update(|again| *again += 1) }>
            <style>{STYLE}</style>
            <span class="sr-only">{spoken}</span>
            <span aria-hidden="true">
                // Drawn anew on each replay: new elements start their animation again.
                {move || {
                    again.track();
                    parts(&text)
                        .into_iter()
                        .map(|part| match part.word {
                            None => part.text.into_any(),
                            Some(_) => view! {
                                <span class="inline-block whitespace-nowrap">
                                    {part.text.chars().enumerate().map(|(offset, ch)| view! {
                                        <span data-char="" style=format!("--i:{}", part.first_char + offset)>
                                            <span data-reel="">
                                                {(0..rows).map(|_| view! { <span>{like(ch).to_string()}</span> }).collect_view()}
                                                <span>{ch.to_string()}</span>
                                            </span>
                                        </span>
                                    }).collect_view()}
                                </span>
                            }
                            .into_any(),
                        })
                        .collect_view()
                }}
            </span>
        </span>
    }
}
