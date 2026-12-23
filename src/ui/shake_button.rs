//! A Button that shakes its head: set `shake` and it jolts side to side
//! once, the way a login box refuses a wrong password, then sets `shake`
//! back so the next refusal shakes again. The shake is one keyframe
//! animation and its end is what resets the signal. With reduced motion
//! it dims for a moment instead of moving. Say what went wrong in text
//! too: the shake alone tells a screen reader nothing.

use super::button::{Button, Size, Variant};
use leptos::ev;
use leptos::prelude::*;

const STYLE: &str = "@keyframes shake-button{10%,90%{translate:calc(var(--shake-button-distance,4px)*-0.25) 0}20%,80%{translate:calc(var(--shake-button-distance,4px)*0.5) 0}30%,50%,70%{translate:calc(var(--shake-button-distance,4px)*-1) 0}40%,60%{translate:var(--shake-button-distance,4px) 0}}@keyframes shake-button-still{50%{opacity:.55}}";

#[component]
pub fn ShakeButton(
    /// Set it to shake once. The button sets it back when the shake ends.
    shake: RwSignal<bool>,
    /// How far it travels to each side, in pixels (4).
    #[prop(optional, into)]
    distance: Option<u32>,
    /// The whole shake, in milliseconds (400).
    #[prop(optional, into)]
    duration: Option<u32>,
    #[prop(optional)] variant: Variant,
    #[prop(optional)] size: Size,
    #[prop(optional, into)] disabled: MaybeProp<bool>,
    #[prop(optional, into)] class: String,
    children: Children,
) -> impl IntoView {
    let vars = [distance.map(|d| format!("--shake-button-distance:{d}px")), duration.map(|d| format!("--shake-button-duration:{d}ms"))]
        .into_iter()
        .flatten()
        .collect::<Vec<_>>()
        .join(";");
    // Only the button's own animation counts, not one inside its label.
    let ended = move |ev: ev::AnimationEvent| {
        if ev.target() == ev.current_target() {
            shake.set(false);
        }
    };
    view! {
        <Button
            attr:data-shake=move || shake.get().then_some("")
            attr:style=vars
            class=format!(
                "data-shake:animate-[shake-button_var(--shake-button-duration,400ms)_ease-in-out] motion-reduce:data-shake:animate-[shake-button-still_var(--shake-button-duration,400ms)_ease-in-out] {class}"
            )
            disabled=disabled
            on:animationend=ended
            size=size
            variant=variant
        >
            <style>{STYLE}</style>
            {children()}
        </Button>
    }
}
