//! Letters that unfold like flaps of paper: each starts turned flat
//! against its top edge, darkened, and swings down into place, one after
//! the other. With reduced motion the text is simply there.

use super::text_fx::{entrance, letters, Trigger};
use leptos::prelude::*;

const STYLE: &str = "@keyframes paper-fold-text{from{transform:perspective(20em) rotateX(-92deg);filter:brightness(.45);opacity:0}25%{opacity:1}}\
[data-slot=paper-fold-text] [data-char]{display:inline-block;transform-origin:50% 0;backface-visibility:hidden;animation:paper-fold-text var(--paper-fold-text-duration,600ms) cubic-bezier(.3,1.3,.5,1) calc(var(--i) * var(--paper-fold-text-stagger,55ms)) both}\
[data-slot=paper-fold-text][data-view=out] [data-char]{animation-play-state:paused}\
@media (prefers-reduced-motion:reduce){[data-slot=paper-fold-text] [data-char]{animation:none}}";

#[component]
pub fn PaperFoldText(
    /// The text.
    #[prop(into)]
    text: String,
    /// How long one letter takes to unfold, in milliseconds (600).
    #[prop(optional, into)]
    duration: Option<u32>,
    /// The time between one letter and the next, in milliseconds (55).
    #[prop(optional, into)]
    stagger: Option<u32>,
    #[prop(default = Trigger::View)] trigger: Trigger,
    #[prop(optional, into)] class: String,
) -> impl IntoView {
    let (root, view) = entrance(trigger);
    let vars = [duration.map(|d| format!("--paper-fold-text-duration:{d}ms")), stagger.map(|s| format!("--paper-fold-text-stagger:{s}ms"))].into_iter().flatten().collect::<Vec<_>>().join(";");
    view! {
        <span class=class data-slot="paper-fold-text" data-view=view node_ref=root style=vars>
            <style>{STYLE}</style>
            <span class="sr-only">{text.clone()}</span>
            <span aria-hidden="true">{letters(&text, "")}</span>
        </span>
    }
}
