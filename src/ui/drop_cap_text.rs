//! A paragraph that opens with a drop cap: the first letter stands several
//! lines tall, floated so the text wraps around it. The letter drops in,
//! then the words fade in after it. With reduced motion it is simply there.

use super::text_fx::{entrance, words, Trigger};
use leptos::prelude::*;

const STYLE: &str = "@keyframes drop-cap-text-cap{from{opacity:0;translate:0 -.35em}}\
@keyframes drop-cap-text-word{from{opacity:0}}\
[data-slot=drop-cap-text-cap]{float:inline-start;font-size:calc(var(--drop-cap-text-lines,3) * 1lh * .86);line-height:.84;font-weight:600;padding-inline-end:.08em;padding-top:.04em;animation:drop-cap-text-cap 700ms cubic-bezier(.2,.9,.3,1.2) both}\
[data-slot=drop-cap-text] [data-word]{animation:drop-cap-text-word 500ms ease-out calc(350ms + var(--i) * var(--drop-cap-text-stagger,25ms)) both}\
[data-slot=drop-cap-text][data-view=out] :is([data-word],[data-slot=drop-cap-text-cap]){animation-play-state:paused}\
@media (prefers-reduced-motion:reduce){[data-slot=drop-cap-text] :is([data-word],[data-slot=drop-cap-text-cap]){animation:none}}";

#[component]
pub fn DropCapText(
    /// The paragraph.
    #[prop(into)]
    text: String,
    /// How many lines tall the first letter stands.
    #[prop(default = 3)]
    lines: u32,
    /// The time between one word fading in and the next, in milliseconds (25).
    #[prop(optional, into)]
    stagger: Option<u32>,
    #[prop(default = Trigger::View)] trigger: Trigger,
    #[prop(optional, into)] class: String,
) -> impl IntoView {
    let (root, view) = entrance(trigger);
    let mut chars = text.chars();
    let cap = chars.next().map(String::from).unwrap_or_default();
    let rest = chars.as_str().to_string();
    let vars = format!("--drop-cap-text-lines:{lines}{}", stagger.map(|s| format!(";--drop-cap-text-stagger:{s}ms")).unwrap_or_default());
    view! {
        <span class=format!("block {class}") data-slot="drop-cap-text" data-view=view node_ref=root style=vars>
            <style>{STYLE}</style>
            <span class="sr-only">{text}</span>
            <span aria-hidden="true">
                <span data-slot="drop-cap-text-cap">{cap}</span>
                {words(&rest, "inline-block")}
            </span>
        </span>
    }
}
