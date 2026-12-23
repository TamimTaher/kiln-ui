//! Code that writes itself in token by token, in its syntax colors from the
//! start. The tokens come from `highlight.rs`; each fades in on a keyframe
//! animation delayed by its place. The code stays real text, in order.
//! With reduced motion it is simply there.

use super::highlight::{tokens_for, Lang};
use super::text_fx::{entrance, Trigger};
use leptos::prelude::*;

const STYLE: &str = "@keyframes syntax-text{from{opacity:0}}\
[data-slot=syntax-text] [data-token]{animation:syntax-text 250ms ease-out calc(var(--i) * var(--syntax-text-stagger,35ms)) both}\
[data-slot=syntax-text][data-view=out] [data-token]{animation-play-state:paused}\
@media (prefers-reduced-motion:reduce){[data-slot=syntax-text] [data-token]{animation:none}}";

#[component]
pub fn SyntaxText(
    /// The code. Its line breaks and indentation are kept.
    #[prop(into)]
    code: String,
    /// The language it is colored as.
    #[prop(optional)]
    lang: Lang,
    /// The time between one token and the next, in milliseconds (35).
    #[prop(optional, into)]
    stagger: Option<u32>,
    #[prop(default = Trigger::View)] trigger: Trigger,
    #[prop(optional, into)] class: String,
) -> impl IntoView {
    let (root, view) = entrance(trigger);
    // Only tokens with ink are numbered: whitespace takes no turn.
    let mut index = 0;
    let tokens = tokens_for(lang, &code)
        .into_iter()
        .map(|(kind, text)| {
            if text.trim().is_empty() {
                return text.to_string().into_any();
            }
            index += 1;
            view! { <span class=kind.class() data-token="" style=format!("--i:{}", index - 1)>{text.to_string()}</span> }.into_any()
        })
        .collect_view();
    view! {
        <span
            class=format!("block whitespace-pre text-start font-mono text-sm {class}")
            data-slot="syntax-text"
            data-view=view
            dir="ltr"
            node_ref=root
            style=stagger.map(|s| format!("--syntax-text-stagger:{s}ms"))
        >
            <style>{STYLE}</style>
            {tokens}
        </span>
    }
}
