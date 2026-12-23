//! A Button with a border of turning colors and a soft glow of the same
//! colors behind it, which brightens on hover and keyboard focus. Two
//! copies of one conic gradient, one sharp and one blurred, sit behind a
//! plain surface; a registered angle property turns them both. With
//! reduced motion the colors stay still.

use super::button::{Button, Size, Variant};
use leptos::prelude::*;

const STYLE: &str = "@property --glow-border-angle{syntax:'<angle>';inherits:false;initial-value:0deg}@keyframes glow-border-button{to{--glow-border-angle:360deg}}";

/// The gradient, turning. Both layers run it from the same moment, so they stay in step.
const COLORS: &str = "pointer-events-none absolute rounded-[inherit] animate-[glow-border-button_var(--glow-border-duration,4s)_linear_infinite] [background:conic-gradient(from_var(--glow-border-angle),var(--glow-border-colors,#f472b6,#a78bfa,#38bdf8,#34d399,#f472b6))] motion-reduce:animate-none";

#[component]
pub fn GlowBorderButton(
    /// The border's colors as a CSS color list, the first repeated last so
    /// the loop has no seam: `"#f472b6, #38bdf8, #f472b6"`.
    #[prop(optional, into)]
    colors: Option<String>,
    /// One turn, in milliseconds (4000).
    #[prop(optional, into)]
    duration: Option<u32>,
    /// The blurred glow behind the button.
    #[prop(default = true)]
    glow: bool,
    #[prop(optional)] size: Size,
    #[prop(optional, into)] disabled: MaybeProp<bool>,
    #[prop(optional, into)] class: String,
    children: Children,
) -> impl IntoView {
    let vars = [colors.map(|c| format!("--glow-border-colors:{c}")), duration.map(|d| format!("--glow-border-duration:{d}ms"))]
        .into_iter()
        .flatten()
        .collect::<Vec<_>>()
        .join(";");
    view! {
        // The button's own border and background step aside for the layers below.
        <Button attr:style=vars class=format!("border-transparent! bg-transparent! [&>span]:rounded-[inherit] {class}") disabled=disabled size=size variant=Variant::Outline>
            <style>{STYLE}</style>
            {glow.then(|| view! {
                <span
                    aria-hidden="true"
                    class=format!("{COLORS} -inset-0.5 opacity-50 blur-md transition-opacity duration-300 group-hover/button:opacity-90 group-focus-visible/button:opacity-90")
                    data-slot="glow-border-button-glow"
                ></span>
            })}
            <span aria-hidden="true" class=format!("{COLORS} -inset-px") data-slot="glow-border-button-border"></span>
            <span aria-hidden="true" class="pointer-events-none absolute inset-[0.5px] rounded-[inherit] bg-background" data-slot="glow-border-button-surface"></span>
            <span class="relative inline-flex items-center gap-[inherit]">{children()}</span>
        </Button>
    }
}
