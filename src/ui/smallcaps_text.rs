//! A line in small capitals that tracks in: the letters start far apart
//! and out of focus and draw together to their spacing, on one keyframe
//! animation of letter spacing. The small capitals are the font's own
//! feature, or the browser's drawing of it. With reduced motion the line
//! is simply there.

use super::text_fx::{entrance, Trigger};
use leptos::prelude::*;

const STYLE: &str = "@keyframes smallcaps-text{from{letter-spacing:calc(var(--smallcaps-text-tracking,.08em) + .55em);opacity:0;filter:blur(.12em)}}\
[data-slot=smallcaps-text]{display:inline-block;font-variant-caps:small-caps;letter-spacing:var(--smallcaps-text-tracking,.08em);animation:smallcaps-text var(--smallcaps-text-duration,1100ms) cubic-bezier(.2,.7,.2,1) both}\
[data-slot=smallcaps-text][data-all]{font-variant-caps:all-small-caps}\
[data-slot=smallcaps-text][data-view=out]{animation-play-state:paused}\
@media (prefers-reduced-motion:reduce){[data-slot=smallcaps-text]{animation:none}}";

#[component]
pub fn SmallcapsText(
    /// The text.
    #[prop(into)]
    text: String,
    /// Makes the capitals small too.
    #[prop(optional)]
    all: bool,
    /// The letter spacing it settles at, in ems.
    #[prop(default = 0.08)]
    tracking: f64,
    /// How long it takes to gather, in milliseconds (1100).
    #[prop(optional, into)]
    duration: Option<u32>,
    #[prop(default = Trigger::View)] trigger: Trigger,
    #[prop(optional, into)] class: String,
) -> impl IntoView {
    let (root, view) = entrance(trigger);
    let vars = format!("--smallcaps-text-tracking:{tracking}em{}", duration.map(|d| format!(";--smallcaps-text-duration:{d}ms")).unwrap_or_default());
    view! {
        <span class=class data-all=all.then_some("") data-slot="smallcaps-text" data-view=view node_ref=root style=vars>
            <style>{STYLE}</style>
            {text}
        </span>
    }
}
