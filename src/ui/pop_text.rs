//! Letters that pop into place: each grows from nothing, overshoots and
//! settles, one after the other, on a keyframe animation with a springy
//! curve. With reduced motion the text is simply there.

use super::text_fx::{entrance, letters, Trigger};
use leptos::prelude::*;

const STYLE: &str = "@keyframes pop-text{from{scale:0;opacity:0}40%{opacity:1}}\
[data-slot=pop-text] [data-char]{display:inline-block;animation:pop-text var(--pop-text-duration,450ms) cubic-bezier(.3,1.9,.5,1) calc(var(--i) * var(--pop-text-stagger,45ms)) both}\
[data-slot=pop-text][data-view=out] [data-char]{animation-play-state:paused}\
@media (prefers-reduced-motion:reduce){[data-slot=pop-text] [data-char]{animation:none}}";

#[component]
pub fn PopText(
    /// The text.
    #[prop(into)]
    text: String,
    /// How long one letter takes to pop in, in milliseconds (450).
    #[prop(optional, into)]
    duration: Option<u32>,
    /// The time between one letter and the next, in milliseconds (45).
    #[prop(optional, into)]
    stagger: Option<u32>,
    #[prop(default = Trigger::View)] trigger: Trigger,
    #[prop(optional, into)] class: String,
) -> impl IntoView {
    let (root, view) = entrance(trigger);
    let vars = [duration.map(|d| format!("--pop-text-duration:{d}ms")), stagger.map(|s| format!("--pop-text-stagger:{s}ms"))].into_iter().flatten().collect::<Vec<_>>().join(";");
    view! {
        <span class=class data-slot="pop-text" data-view=view node_ref=root style=vars>
            <style>{STYLE}</style>
            <span class="sr-only">{text.clone()}</span>
            <span aria-hidden="true">{letters(&text, "")}</span>
        </span>
    }
}
