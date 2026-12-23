//! Letters dropped from above. One keyframe animation runs on every
//! letter: a fall on a curve that speeds up, then three bounces, each
//! lower, each rising on a slowing curve and falling on a quickening one.
//! When a letter lets go and how it is tilted are worked out with CSS
//! mod() from its place, so they scatter. Pressing the word draws the
//! letters anew, which drops them again. With reduced motion the word is
//! simply there.

use super::text_fx::{entrance, letters, Trigger};
use leptos::prelude::*;

const STYLE: &str = "@keyframes gravity-text{0%{translate:0 calc(var(--gravity-text-height,5em) * -1);rotate:calc((mod(var(--i) * 5,7) - 3) * 9deg);opacity:0;animation-timing-function:cubic-bezier(.5,0,1,.6)}8%{opacity:1}46%{translate:0 0;rotate:0deg;animation-timing-function:cubic-bezier(0,.5,.5,1)}60%{translate:0 calc(var(--gravity-text-height,5em) * -.16);animation-timing-function:cubic-bezier(.5,0,1,.6)}74%{translate:0 0;animation-timing-function:cubic-bezier(0,.5,.5,1)}83%{translate:0 calc(var(--gravity-text-height,5em) * -.05);animation-timing-function:cubic-bezier(.5,0,1,.6)}92%{translate:0 0}96%{translate:0 calc(var(--gravity-text-height,5em) * -.012)}}\
[data-slot=gravity-text]{cursor:pointer}\
[data-slot=gravity-text] [data-char]{display:inline-block;animation:gravity-text var(--gravity-text-duration,1400ms) linear calc(mod(var(--i) * 7,9) * 55ms) both}\
[data-slot=gravity-text][data-view=out] [data-char]{animation-play-state:paused}\
@media (prefers-reduced-motion:reduce){[data-slot=gravity-text] [data-char]{animation:none}}";

#[component]
pub fn GravityText(
    /// The text.
    #[prop(into)]
    text: String,
    /// How far above the line the letters start, in ems.
    #[prop(default = 5.0)]
    height: f64,
    /// How long one letter takes to fall and settle, in milliseconds (1400).
    #[prop(optional, into)]
    duration: Option<u32>,
    #[prop(default = Trigger::View)] trigger: Trigger,
    #[prop(optional, into)] class: String,
) -> impl IntoView {
    let (root, view) = entrance(trigger);
    let again = RwSignal::new(0_u32);
    let vars = format!("--gravity-text-height:{height}em{}", duration.map(|d| format!(";--gravity-text-duration:{d}ms")).unwrap_or_default());
    let spoken = text.clone();
    view! {
        <span class=class data-slot="gravity-text" data-view=view node_ref=root style=vars on:click=move |_| again.update(|again| *again += 1)>
            <style>{STYLE}</style>
            <span class="sr-only">{spoken}</span>
            <span aria-hidden="true">
                {move || {
                    again.track();
                    letters(&text, "")
                }}
            </span>
        </span>
    }
}
