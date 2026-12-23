//! A Button drawn like a neon tube: an outline and a label in one bright
//! color, each with a glow of that color around it. On hover and keyboard
//! focus the tube fills and the glow widens. `flicker` makes it stutter
//! now and then like a worn sign, not with reduced motion. Made for dark
//! surfaces; on a light one the glow has little to shine against.

use super::button::{Button, Size, Variant};
use leptos::prelude::*;

const STYLE: &str = "@keyframes neon-button{0%,18%,22%,25%,53%,57%,100%{opacity:1}20%,24%,55%{opacity:.45}}";

#[component]
pub fn NeonButton(
    /// The tube's color, any CSS color. A cyan by default.
    #[prop(optional, into)]
    color: Option<String>,
    /// Stutters now and then, like a worn sign.
    #[prop(optional)]
    flicker: bool,
    #[prop(optional)] size: Size,
    /// Fully rounded ends.
    #[prop(optional)]
    pill: bool,
    #[prop(optional, into)] disabled: MaybeProp<bool>,
    #[prop(optional, into)] class: String,
    children: Children,
) -> impl IntoView {
    let flicker = if flicker { "motion-safe:animate-[neon-button_2.6s_linear_infinite]" } else { "" };
    view! {
        <Button
            attr:style=color.map(|c| format!("--neon-button-color:{c}"))
            class=format!(
                "border-(--neon-button-color)! bg-transparent! text-(--neon-button-color)! shadow-[0_0_0.6rem_var(--neon-button-color),inset_0_0_0.6rem_color-mix(in_oklch,var(--neon-button-color)_55%,transparent)] transition-[background-color,color,box-shadow,text-shadow,transform]! duration-200 [--neon-button-color:oklch(0.8_0.15_200)] [text-shadow:0_0_0.5em_var(--neon-button-color)] hover:bg-(--neon-button-color)! hover:text-black! hover:shadow-[0_0_0.5rem_var(--neon-button-color),0_0_1.8rem_var(--neon-button-color)] hover:[text-shadow:none] focus-visible:bg-(--neon-button-color)! focus-visible:text-black! focus-visible:shadow-[0_0_0.5rem_var(--neon-button-color),0_0_1.8rem_var(--neon-button-color)] focus-visible:[text-shadow:none] {flicker} {class}"
            )
            disabled=disabled
            pill=pill
            size=size
            variant=Variant::Outline
        >
            <style>{STYLE}</style>
            {children()}
        </Button>
    }
}
