//! A Button filled with a gradient that drifts slowly from one end to the
//! other and back, for the one call to action a page leads with. The
//! gradient is three times the button's width and a keyframe animation
//! slides it. White label; the default colors keep it readable. With
//! reduced motion, or `animate` off, the gradient stays still.

use super::button::{Button, Size, Variant};
use leptos::prelude::*;

const STYLE: &str = "@keyframes gradient-button{0%,100%{background-position:0% 50%}50%{background-position:100% 50%}}";

#[component]
pub fn GradientButton(
    /// The gradient's colors as a CSS color list: `"#0ea5e9, #6366f1"`.
    /// Pick ones a white label reads on.
    #[prop(optional, into)]
    colors: Option<String>,
    /// There and back, in milliseconds (6000).
    #[prop(optional, into)]
    duration: Option<u32>,
    /// The drift. Off, the gradient stays still.
    #[prop(default = true)]
    animate: bool,
    #[prop(optional)] size: Size,
    /// Fully rounded ends.
    #[prop(optional)]
    pill: bool,
    #[prop(optional, into)] disabled: MaybeProp<bool>,
    #[prop(optional, into)] class: String,
    children: Children,
) -> impl IntoView {
    let vars = [colors.map(|c| format!("--gradient-button-colors:{c}")), duration.map(|d| format!("--gradient-button-duration:{d}ms"))]
        .into_iter()
        .flatten()
        .collect::<Vec<_>>()
        .join(";");
    let drift = if animate { "animate-[gradient-button_var(--gradient-button-duration,6s)_ease-in-out_infinite] motion-reduce:animate-none" } else { "" };
    view! {
        <Button
            attr:style=vars
            class=format!(
                "bg-[linear-gradient(110deg,var(--gradient-button-colors,#4f46e5,#7c3aed,#c026d3,#db2777))] bg-[length:300%_100%] text-white! transition-[filter,transform]! duration-200 hover:brightness-110 {drift} {class}"
            )
            disabled=disabled
            pill=pill
            size=size
            variant=Variant::Default
        >
            <style>{STYLE}</style>
            {children()}
        </Button>
    }
}
