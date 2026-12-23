//! Text set around a circle, turning slowly. Every character sits at the
//! ring's center and is turned by its share of the circle, then pushed
//! out by the radius, so it stands on the ring with its feet inward. One
//! keyframe animation turns the whole ring; it stops while hovered. With
//! reduced motion the ring doesn't turn.

use leptos::prelude::*;

const STYLE: &str = "@keyframes circular-text{to{rotate:360deg}}\
[data-slot=circular-text]{position:relative;display:inline-block;width:calc(var(--circular-text-radius,4.5em) * 2 + 1.4em);aspect-ratio:1;animation:circular-text var(--circular-text-duration,16000ms) linear infinite}\
[data-slot=circular-text][data-reverse]{animation-direction:reverse}\
[data-slot=circular-text]:hover{animation-play-state:paused}\
[data-slot=circular-text] [data-char]{position:absolute;left:50%;top:50%;white-space:pre;transform:translate(-50%,-50%) rotate(calc(var(--i) * 360deg / var(--n))) translateY(calc(var(--circular-text-radius,4.5em) * -1))}\
@media (prefers-reduced-motion:reduce){[data-slot=circular-text]{animation:none}}";

#[component]
pub fn CircularText(
    /// The phrase, set once round the circle.
    #[prop(into)]
    text: String,
    /// The circle's radius, in ems of the text's size.
    #[prop(default = 4.5)]
    radius: f64,
    /// One full turn, in milliseconds (16000).
    #[prop(optional, into)]
    duration: Option<u32>,
    /// Turns counterclockwise.
    #[prop(optional)]
    reverse: bool,
    #[prop(optional, into)] class: String,
) -> impl IntoView {
    let vars = format!(
        "--n:{};--circular-text-radius:{radius}em{}",
        text.chars().count().max(1),
        duration.map(|d| format!(";--circular-text-duration:{d}ms")).unwrap_or_default()
    );
    view! {
        <span class=class data-reverse=reverse.then_some("") data-slot="circular-text" style=vars>
            <style>{STYLE}</style>
            <span class="sr-only">{text.clone()}</span>
            <span aria-hidden="true">
                {text.chars().enumerate().map(|(index, ch)| view! { <span data-char="" style=format!("--i:{index}")>{ch.to_string()}</span> }).collect_view()}
            </span>
        </span>
    }
}
