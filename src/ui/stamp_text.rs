//! A word stamped onto the page: it comes down large, lands a little
//! crooked and settles inside a double-ruled frame in ink color. The frame
//! and tilt are CSS on the text itself; the landing is one keyframe
//! animation. With reduced motion the stamp is already there.

use super::text_fx::{entrance, Trigger};
use leptos::prelude::*;

const STYLE: &str = "@keyframes stamp-text{from{scale:2.8;opacity:0;rotate:calc(var(--stamp-text-rotate,-8deg) - 10deg)}55%{scale:.93;opacity:1}75%{scale:1.03}}\
[data-slot=stamp-text]{display:inline-block;color:var(--stamp-text-color,var(--destructive));border:.12em solid;outline:.05em solid;outline-offset:.1em;border-radius:.18em;padding:.1em .45em;font-weight:800;letter-spacing:.08em;text-transform:uppercase;line-height:1.1;rotate:var(--stamp-text-rotate,-8deg);animation:stamp-text 480ms cubic-bezier(.5,0,.9,.4) var(--stamp-text-delay,0ms) both}\
[data-slot=stamp-text][data-view=out]{animation-play-state:paused}\
@media (prefers-reduced-motion:reduce){[data-slot=stamp-text]{animation:none}}";

#[component]
pub fn StampText(
    /// The text.
    #[prop(into)]
    text: String,
    /// The ink, any CSS color. The theme's destructive color by default.
    #[prop(optional, into)]
    color: Option<String>,
    /// The tilt it lands at, in degrees.
    #[prop(default = -8.0)]
    rotate: f64,
    /// The wait before it lands, in milliseconds (0).
    #[prop(optional, into)]
    delay: Option<u32>,
    #[prop(default = Trigger::View)] trigger: Trigger,
    #[prop(optional, into)] class: String,
) -> impl IntoView {
    let (root, view) = entrance(trigger);
    let vars = format!(
        "--stamp-text-rotate:{rotate}deg{}{}",
        color.map(|c| format!(";--stamp-text-color:{c}")).unwrap_or_default(),
        delay.map(|d| format!(";--stamp-text-delay:{d}ms")).unwrap_or_default(),
    );
    view! {
        <span class=class data-slot="stamp-text" data-view=view node_ref=root style=vars>
            <style>{STYLE}</style>
            {text}
        </span>
    }
}
