//! A changing word in a rounded box that resizes to fit it. Hidden copies
//! of every word are measured; when the word changes, the box's width
//! moves to the new one on a CSS transition while the word fades up. With
//! reduced motion both change at once.

use super::text_fx::every;
use leptos::html::Span;
use leptos::prelude::*;

const STYLE: &str = "@keyframes container-text-flip{from{opacity:0;filter:blur(6px);translate:0 .3em}}";

#[component]
pub fn ContainerTextFlip(
    /// The words, shown in turn from the first.
    words: Vec<&'static str>,
    /// How long each word stays, in milliseconds.
    #[prop(default = 2600)]
    duration: u32,
    #[prop(optional, into)] class: String,
) -> impl IntoView {
    let count = words.len().max(1);
    let turn = RwSignal::new(0_usize);
    every(duration, move || turn.update(|turn| *turn += 1));
    // The current word's width, read from its hidden copy.
    let sizer = NodeRef::<Span>::new();
    let width = RwSignal::new(None::<f64>);
    Effect::new(move |_| {
        let index = turn.get() % count;
        let Some(sizer) = sizer.get() else { return };
        if let Ok(Some(word)) = sizer.query_selector(&format!("[data-word='{index}']")) {
            width.set(Some(word.get_bounding_client_rect().width()));
        }
    });
    let spoken = words.join(", ");
    let copies = words.clone();
    view! {
        <span class=format!("relative inline-flex rounded-[0.4em] bg-muted px-[0.4em] {class}") data-slot="container-text-flip">
            <style>{STYLE}</style>
            <span class="sr-only">{spoken}</span>
            // Every word, unseen and out of the flow, to be measured.
            <span aria-hidden="true" class="invisible absolute whitespace-pre" node_ref=sizer>
                {copies.into_iter().enumerate().map(|(index, word)| view! { <span data-word=index.to_string()>{word}</span> }).collect_view()}
            </span>
            <span
                aria-hidden="true"
                class="inline-block overflow-x-clip whitespace-pre transition-[width] duration-500 ease-[cubic-bezier(0.3,1.2,0.4,1)] motion-reduce:transition-none"
                style=move || width.get().map(|width| format!("width:{width:.1}px"))
            >
                {move || {
                    let word = words.get(turn.get() % count).copied().unwrap_or_default();
                    view! { <span class="inline-block motion-safe:animate-[container-text-flip_450ms_ease-out_both]">{word}</span> }
                }}
            </span>
        </span>
    }
}
