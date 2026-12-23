//! One word melting into the next. Both sit in the same grid cell; on each
//! turn the old one blurs out as the new one blurs in, under an SVG filter
//! that hardens blurred edges, so the two fuse into one shape on the way.
//! The filter is on only while a change is under way: the text is crisp
//! at rest. With reduced motion the words swap in place.

use super::text_fx::{every, graphemes_of};
use leptos::prelude::*;

const STYLE: &str = "@keyframes morph-text-in{from{opacity:0;filter:blur(.3em)}}\
@keyframes morph-text-out{from{opacity:1}to{opacity:0;filter:blur(.3em)}}\
[data-slot=morph-text] [data-word]{grid-area:1/1;text-align:center}\
@media (prefers-reduced-motion:no-preference){\
[data-slot=morph-text] [data-word=in]{animation:morph-text-in var(--morph-text-morph,900ms) ease-in-out both}\
[data-slot=morph-text] [data-word=out]{animation:morph-text-out var(--morph-text-morph,900ms) ease-in-out both}\
[data-slot=morph-text][data-morphing] [data-slot=morph-text-stage]{filter:url(#morph-text-goo)}}\
@media (prefers-reduced-motion:reduce){[data-slot=morph-text] [data-word=out]{opacity:0}}";

/// Hardens alpha: what is more than about 40% there becomes solid, the rest nothing.
const GOO: &str = r#"<filter id="morph-text-goo"><feColorMatrix in="SourceGraphic" type="matrix" values="1 0 0 0 0  0 1 0 0 0  0 0 1 0 0  0 0 0 28 -11"/></filter>"#;

const SWAP_STYLE: &str = "@keyframes text-swap-in{from{opacity:0;filter:blur(3px);translate:0 var(--text-swap-y,.5em)}}\
@keyframes text-swap-out{to{opacity:0;filter:blur(3px);translate:0 calc(-1 * var(--text-swap-y,.5em))}}\
@keyframes text-swap-move{from{translate:calc(var(--text-swap-distance,0)*1ch) 0}}";

// A longest common subsequence keeps shared letters in their original order.
fn shared_letters(before: &[String], after: &[String]) -> Vec<Option<usize>> {
    let mut lengths = vec![vec![0usize; after.len() + 1]; before.len() + 1];
    for i in (0..before.len()).rev() {
        for j in (0..after.len()).rev() {
            lengths[i][j] = if before[i] == after[j] { 1 + lengths[i + 1][j + 1] } else { lengths[i + 1][j].max(lengths[i][j + 1]) };
        }
    }
    let mut matches = vec![None; after.len()];
    let (mut i, mut j) = (0, 0);
    while i < before.len() && j < after.len() {
        if before[i] == after[j] {
            matches[j] = Some(i);
            i += 1;
            j += 1;
        } else if lengths[i + 1][j] >= lengths[i][j + 1] {
            i += 1;
        } else {
            j += 1;
        }
    }
    matches
}

/// Animates changed graphemes. Shared characters can glide to new positions.
#[component]
pub fn SwappingText(
    #[prop(into)] text: Signal<String>,
    /// Matches shared letters in order and moves them between fixed-width slots.
    #[prop(optional)] reflow: bool,
    #[prop(optional)] down: bool,
    #[prop(default = 40)] stagger: u32,
    #[prop(optional, into)] class: String,
) -> impl IntoView {
    let initial = graphemes_of(&text.get_untracked());
    let state = RwSignal::new((initial.clone(), initial));
    Effect::watch(move || text.get(), move |next, _, _| {
        state.update(|(before, after)| *before = std::mem::replace(after, graphemes_of(next)));
    }, false);
    view! {
        <span class=format!("relative inline-grid max-w-full {class}") data-slot="swapping-text"
            style:--text-swap-y=if down { "-.5em" } else { ".5em" }>
            <style>{SWAP_STYLE}</style>
            <span class="sr-only">{move || text.get()}</span>
            {move || state.with(|(before, after)| {
                let matches = if reflow { shared_letters(before, after) } else {
                    after.iter().enumerate().map(|(j, c)| (before.get(j) == Some(c)).then_some(j)).collect()
                };
                let mut moved = vec![false; before.len()];
                for index in matches.iter().flatten() { moved[*index] = true; }
                let style = if reflow { "relative inline-grid grid-flow-col auto-cols-[1ch] font-mono whitespace-pre" } else { "relative inline-grid grid-flow-col whitespace-pre" };
                view! {
                    <span class=style aria-hidden="true">
                        {(0..before.len().max(after.len())).map(|j| {
                            let old = before.get(j).filter(|_| !moved[j]).cloned();
                            let glyph = after.get(j).cloned();
                            let linked = matches.get(j).copied().flatten();
                            let incoming = match linked {
                                Some(i) if i != j => "motion-safe:animate-[text-swap-move_330ms_cubic-bezier(.23,1,.32,1)_both]",
                                Some(_) => "",
                                None => "motion-safe:animate-[text-swap-in_200ms_ease-out_both]",
                            };
                            view! {
                                <span class="inline-grid" data-slot="text-swap-cell">
                                    {old.map(|old| view! {
                                        <span class="col-start-1 row-start-1 opacity-0 motion-safe:opacity-100 motion-safe:animate-[text-swap-out_200ms_ease-out_forwards]"
                                            style:animation-delay=format!("{}ms", j as u64 * u64::from(stagger))>{old}</span>
                                    })}
                                    {glyph.map(|glyph| view! {
                                        <span class=format!("col-start-1 row-start-1 {incoming}") data-glyph=""
                                            data-shared=linked.is_some().then_some("")
                                            style:--text-swap-distance=linked.map(|i| (i as i64 - j as i64).to_string())
                                            style:animation-delay=linked.is_none().then(|| format!("{}ms", j as u64 * u64::from(stagger)))>{glyph}</span>
                                    })}
                                </span>
                            }
                        }).collect_view()}
                    </span>
                }
            })}
        </span>
    }
}

#[component]
pub fn MorphText(
    /// The words, shown in turn from the first.
    texts: Vec<&'static str>,
    /// How long each word stays, in milliseconds.
    #[prop(default = 2400)]
    duration: u32,
    /// How long the melt from one word to the next takes, in milliseconds.
    #[prop(default = 900)]
    morph: u32,
    #[prop(optional, into)] class: String,
) -> impl IntoView {
    let count = texts.len().max(1);
    let turn = RwSignal::new(0_usize);
    let morphing = RwSignal::new(false);
    if count > 1 {
        every(duration, move || {
            morphing.set(true);
            turn.update(|turn| *turn += 1);
        });
    }
    let spoken = texts.join(", ");
    let copies = texts.clone();
    view! {
        <span class=format!("relative {class}") data-morphing=move || morphing.get().then_some("") data-slot="morph-text" style=format!("--morph-text-morph:{morph}ms")>
            <style>{STYLE}</style>
            <svg aria-hidden="true" class="pointer-events-none absolute size-0" inner_html=GOO></svg>
            <span class="sr-only">{spoken}</span>
            <span aria-hidden="true" class="inline-grid whitespace-pre" data-slot="morph-text-stage">
                // Every word, unseen in one cell: the widest sets the width.
                {copies.into_iter().map(|text| view! { <span class="invisible" data-word="">{text}</span> }).collect_view()}
                {move || {
                    let turn = turn.get();
                    let current = texts.get(turn % count).copied().unwrap_or_default();
                    let previous = if turn > 0 { texts.get((turn - 1) % count).copied().unwrap_or_default() } else { "" };
                    view! {
                        <span data-word="in" on:animationend=move |_| morphing.set(false)>{current}</span>
                        <span class="pointer-events-none" data-word="out">{previous}</span>
                    }
                }}
            </span>
        </span>
    }
}
