//! Text revealed through a circle that opens from a point, like a camera's
//! iris: one clip-path animation on the text itself, which stays real,
//! selectable text. With reduced motion the text is simply there.

use super::text_fx::{entrance, Trigger};
use leptos::prelude::*;

const STYLE: &str = "@keyframes iris-text{from{clip-path:circle(0% at var(--iris-text-x,50%) var(--iris-text-y,50%))}to{clip-path:circle(150% at var(--iris-text-x,50%) var(--iris-text-y,50%))}}\
[data-slot=iris-text]{display:inline-block;animation:iris-text var(--iris-text-duration,900ms) cubic-bezier(.4,0,.2,1) var(--iris-text-delay,0ms) both}\
[data-slot=iris-text][data-view=out]{animation-play-state:paused}\
@media (prefers-reduced-motion:reduce){[data-slot=iris-text]{animation:none}}";

#[component]
pub fn IrisText(
    /// The text.
    #[prop(into)]
    text: String,
    /// Where the circle opens from across the text, as a percentage.
    #[prop(default = 50.0)]
    origin_x: f64,
    /// Where it opens from down the text, as a percentage.
    #[prop(default = 50.0)]
    origin_y: f64,
    /// How long the circle takes to open, in milliseconds (900).
    #[prop(optional, into)]
    duration: Option<u32>,
    /// The wait before it opens, in milliseconds (0).
    #[prop(optional, into)]
    delay: Option<u32>,
    #[prop(default = Trigger::View)] trigger: Trigger,
    #[prop(optional, into)] class: String,
) -> impl IntoView {
    let (root, view) = entrance(trigger);
    let vars = format!(
        "--iris-text-x:{origin_x}%;--iris-text-y:{origin_y}%{}{}",
        duration.map(|d| format!(";--iris-text-duration:{d}ms")).unwrap_or_default(),
        delay.map(|d| format!(";--iris-text-delay:{d}ms")).unwrap_or_default(),
    );
    view! {
        <span class=class data-slot="iris-text" data-view=view node_ref=root style=vars>
            <style>{STYLE}</style>
            {text}
        </span>
    }
}
