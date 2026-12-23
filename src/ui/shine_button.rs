//! A Button that a glint of light sweeps across once, at a slant, when
//! it's hovered or takes keyboard focus. The glint is a thin slanted
//! strip waiting off the start edge; hovering turns on a transition that
//! carries it past the end edge, and leaving puts it back at once, so it
//! never sweeps backward. Hidden with reduced motion.

use super::button::{Button, Size, Variant};
use leptos::prelude::*;

#[component]
pub fn ShineButton(
    /// The glint's color, any CSS color. Nearly half the label's color by default.
    #[prop(optional, into)]
    shine_color: Option<String>,
    /// One sweep, in milliseconds (700).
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
    let vars = [shine_color.map(|c| format!("--shine-button-color:{c}")), duration.map(|d| format!("--shine-button-duration:{d}ms"))]
        .into_iter()
        .flatten()
        .collect::<Vec<_>>()
        .join(";");
    view! {
        <Button attr:style=vars class=format!("[&>span]:rounded-[inherit] {class}") disabled=disabled pill=pill size=size variant=variant>
            <span
                aria-hidden="true"
                class="pointer-events-none absolute -inset-px overflow-hidden rounded-[inherit] motion-reduce:hidden"
                data-slot="shine-button-light"
            >
                <span class="absolute inset-y-0 -left-1/2 w-1/3 -skew-x-12 bg-[linear-gradient(90deg,transparent,var(--shine-button-color,color-mix(in_oklch,currentColor_45%,transparent)),transparent)] group-hover/button:left-[120%] group-hover/button:transition-[left] group-hover/button:duration-[var(--shine-button-duration,700ms)] group-hover/button:ease-out group-focus-visible/button:left-[120%] group-focus-visible/button:transition-[left] group-focus-visible/button:duration-[var(--shine-button-duration,700ms)] group-focus-visible/button:ease-out"></span>
            </span>
            <span class="relative inline-flex items-center gap-[inherit]">{children()}</span>
        </Button>
    }
}
