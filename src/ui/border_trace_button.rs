//! A Button with a light that runs around its border, to mark the one
//! action on a page worth a second look. The light is a conic gradient
//! masked down to the border; a registered angle property turns it, so
//! nothing re-renders. Hidden with reduced motion.

use super::button::{Button, Size, Variant};
use leptos::prelude::*;

const STYLE: &str = "@property --border-trace-angle{syntax:'<angle>';inherits:false;initial-value:0deg}@keyframes border-trace-button{to{--border-trace-angle:360deg}}";

#[component]
pub fn BorderTraceButton(
    /// The light's color, any CSS color. The primary color by default.
    #[prop(optional, into)]
    trace_color: Option<String>,
    /// One lap, in milliseconds (3000).
    #[prop(optional, into)]
    duration: Option<u32>,
    #[prop(default = Variant::Outline)] variant: Variant,
    #[prop(optional)] size: Size,
    #[prop(optional, into)] disabled: MaybeProp<bool>,
    #[prop(optional, into)] class: String,
    children: Children,
) -> impl IntoView {
    let vars = [trace_color.map(|c| format!("--border-trace-color:{c}")), duration.map(|d| format!("--border-trace-duration:{d}ms"))]
        .into_iter()
        .flatten()
        .collect::<Vec<_>>()
        .join(";");
    view! {
        // The wrapper passes the button's corners down to the light.
        <Button class=format!("[&>span]:rounded-[inherit] {class}") disabled=disabled size=size variant=variant>
            <span
                aria-hidden="true"
                class="pointer-events-none absolute -inset-px animate-[border-trace-button_var(--border-trace-duration,3s)_linear_infinite] rounded-[inherit] p-[1.5px] [background:conic-gradient(from_var(--border-trace-angle),transparent_0_70%,var(--border-trace-color,var(--primary))_100%)] [mask:linear-gradient(#000_0_0)_content-box_exclude,linear-gradient(#000_0_0)] group-disabled/button:hidden motion-reduce:hidden"
                data-slot="border-trace-button-trace"
                style=vars
            >
                <style>{STYLE}</style>
            </span>
            {children()}
        </Button>
    }
}
