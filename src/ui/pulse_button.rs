//! A Button that sends rings out from its edge, one after another, to
//! draw the eye to the next step: a new feature, a call waiting, the
//! button a tour points at. Each ring is a box shadow that spreads and
//! fades, so it follows the button's shape and takes no room. Turn it off
//! with `pulsing` once the point is made. No rings with reduced motion.

use super::button::{Button, Size, Variant};
use leptos::prelude::*;

const STYLE: &str = "@keyframes pulse-button{from{box-shadow:0 0 0 0 color-mix(in oklch,var(--pulse-button-color,var(--primary)) 55%,transparent)}to{box-shadow:0 0 0 var(--pulse-button-spread,12px) transparent}}";

const RING: &str = "pointer-events-none absolute -inset-px animate-[pulse-button_var(--pulse-button-duration,1.8s)_ease-out_infinite] rounded-[inherit]";

#[component]
pub fn PulseButton(
    /// Whether the rings run. On by default.
    #[prop(optional, into)]
    pulsing: MaybeProp<bool>,
    /// The rings' color, any CSS color. The primary color by default.
    #[prop(optional, into)]
    color: Option<String>,
    /// One ring, from edge to gone, in milliseconds (1800).
    #[prop(optional, into)]
    duration: Option<u32>,
    /// How far a ring travels, in pixels (12).
    #[prop(optional, into)]
    spread: Option<u32>,
    #[prop(optional)] variant: Variant,
    #[prop(optional)] size: Size,
    /// Fully rounded ends.
    #[prop(optional)]
    pill: bool,
    #[prop(optional, into)] class: String,
    children: Children,
) -> impl IntoView {
    let vars = [
        color.map(|c| format!("--pulse-button-color:{c}")),
        duration.map(|d| format!("--pulse-button-duration:{d}ms")),
        spread.map(|s| format!("--pulse-button-spread:{s}px")),
    ]
    .into_iter()
    .flatten()
    .collect::<Vec<_>>()
    .join(";");
    view! {
        <Button attr:style=vars class=format!("[&>span]:rounded-[inherit] {class}") pill=pill size=size variant=variant>
            <span
                aria-hidden="true"
                class="contents motion-reduce:hidden"
                class:hidden=move || !pulsing.get().unwrap_or(true)
                data-slot="pulse-button-rings"
            >
                <style>{STYLE}</style>
                <span class=RING></span>
                // The second ring leaves half a beat after the first.
                <span class=format!("{RING} [animation-delay:calc(var(--pulse-button-duration,1.8s)/2)]")></span>
            </span>
            {children()}
        </Button>
    }
}
