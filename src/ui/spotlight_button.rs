//! A Button lit by a soft spot of light that follows the pointer across
//! it. Each pointer move writes where it is into two CSS variables on the
//! button; the light is a radial gradient centered there, faded in on
//! hover: no state and no re-render. Keyboard focus lights the middle.
//! The light is drawn in the label's color, so it shows on every variant.

use super::button::{Button, Size, Variant};
use leptos::ev;
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;

#[component]
pub fn SpotlightButton(
    /// The light's color, any CSS color. A third of the label's color by default.
    #[prop(optional, into)]
    spotlight_color: Option<String>,
    /// The light's radius, in pixels (80).
    #[prop(optional, into)]
    radius: Option<u32>,
    #[prop(optional)] variant: Variant,
    #[prop(optional)] size: Size,
    #[prop(optional, into)] disabled: MaybeProp<bool>,
    #[prop(optional, into)] class: String,
    /// The label; the light passes under it.
    children: Children,
) -> impl IntoView {
    let light = NodeRef::<leptos::html::Span>::new();
    let moved = move |ev: ev::PointerEvent| {
        let Some(node) = light.get_untracked() else { return };
        let Some(button) = ev.current_target().and_then(|t| t.dyn_into::<web_sys::Element>().ok()) else { return };
        let rect = button.get_bounding_client_rect();
        let style = web_sys::HtmlElement::style(&node);
        let _ = style.set_property("--spotlight-button-x", &format!("{}px", ev.client_x() as f64 - rect.left()));
        let _ = style.set_property("--spotlight-button-y", &format!("{}px", ev.client_y() as f64 - rect.top()));
    };
    let vars = [spotlight_color.map(|c| format!("--spotlight-button-color:{c}")), radius.map(|r| format!("--spotlight-button-radius:{r}px"))]
        .into_iter()
        .flatten()
        .collect::<Vec<_>>()
        .join(";");
    view! {
        <Button attr:style=vars class=format!("[&>span]:rounded-[inherit] {class}") disabled=disabled on:pointermove=moved size=size variant=variant>
            <span
                aria-hidden="true"
                class="pointer-events-none absolute -inset-px rounded-[inherit] bg-[radial-gradient(circle_var(--spotlight-button-radius,5rem)_at_var(--spotlight-button-x,50%)_var(--spotlight-button-y,50%),var(--spotlight-button-color,color-mix(in_oklch,currentColor_32%,transparent)),transparent)] opacity-0 transition-opacity duration-300 group-hover/button:opacity-100 group-focus-visible/button:opacity-100"
                data-slot="spotlight-button-light"
                node_ref=light
            ></span>
            <span class="relative inline-flex items-center gap-[inherit]">{children()}</span>
        </Button>
    }
}
