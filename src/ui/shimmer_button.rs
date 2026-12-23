//! A Button with a soft band of light that crosses it every few seconds,
//! on its own, to keep an upgrade or a new feature quietly in view. The
//! band is a gradient strip that a keyframe animation carries across and
//! then rests. It's drawn in the label's color, so it shows on every
//! variant. Hidden with reduced motion.

use super::button::{Button, Size, Variant};
use leptos::prelude::*;

/// Across in the first 60% of the loop, then a rest out of sight.
const STYLE: &str = "@keyframes shimmer-button{0%{translate:-100% 0}60%,100%{translate:100% 0}}";

#[component]
pub fn ShimmerButton(
    /// The band's color, any CSS color. A third of the label's color by default.
    #[prop(optional, into)]
    shimmer_color: Option<String>,
    /// One crossing and its rest, in milliseconds (2500).
    #[prop(optional, into)]
    duration: Option<u32>,
    #[prop(optional)] variant: Variant,
    #[prop(optional)] size: Size,
    /// Fully rounded ends.
    #[prop(optional)]
    pill: bool,
    #[prop(optional, into)] disabled: MaybeProp<bool>,
    #[prop(optional, into)] class: String,
    children: Children,
) -> impl IntoView {
    let vars = [shimmer_color.map(|c| format!("--shimmer-button-color:{c}")), duration.map(|d| format!("--shimmer-button-duration:{d}ms"))]
        .into_iter()
        .flatten()
        .collect::<Vec<_>>()
        .join(";");
    view! {
        <Button attr:style=vars class=format!("[&>span]:rounded-[inherit] {class}") disabled=disabled pill=pill size=size variant=variant>
            <span
                aria-hidden="true"
                class="pointer-events-none absolute -inset-px overflow-hidden rounded-[inherit] group-disabled/button:hidden motion-reduce:hidden"
                data-slot="shimmer-button-light"
            >
                <style>{STYLE}</style>
                <span class="absolute inset-0 -translate-x-full animate-[shimmer-button_var(--shimmer-button-duration,2.5s)_ease-in-out_infinite] bg-[linear-gradient(100deg,transparent_30%,var(--shimmer-button-color,color-mix(in_oklch,currentColor_35%,transparent))_50%,transparent_70%)]"></span>
            </span>
            <span class="relative inline-flex items-center gap-[inherit]">{children()}</span>
        </Button>
    }
}
