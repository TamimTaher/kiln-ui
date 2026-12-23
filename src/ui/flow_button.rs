//! A Button that fills with color from the point where the pointer came
//! in, and drains toward the point where it leaves. Entering and leaving
//! each write that point into two CSS variables; the fill is a circle
//! clipped around it that a CSS transition grows and shrinks. Keyboard
//! focus fills from the center. With reduced motion the fill just appears.

use super::button::{Button, Size, Variant};
use leptos::ev;
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;

#[component]
pub fn FlowButton(
    /// The fill's color, any CSS color. The primary color by default.
    #[prop(optional, into)]
    fill_color: Option<String>,
    /// The label's color over the fill. The primary foreground by default.
    #[prop(optional, into)]
    text_color: Option<String>,
    #[prop(default = Variant::Outline)] variant: Variant,
    #[prop(optional)] size: Size,
    #[prop(optional, into)] disabled: MaybeProp<bool>,
    #[prop(optional, into)] class: String,
    /// The label; the fill spreads under it.
    children: Children,
) -> impl IntoView {
    let fill = NodeRef::<leptos::html::Span>::new();
    // Where the pointer crossed the button's edge, coming or going.
    let crossed = move |ev: ev::PointerEvent| {
        let Some(node) = fill.get_untracked() else { return };
        let Some(button) = ev.current_target().and_then(|t| t.dyn_into::<web_sys::Element>().ok()) else { return };
        let rect = button.get_bounding_client_rect();
        let style = web_sys::HtmlElement::style(&node);
        let _ = style.set_property("--flow-button-x", &format!("{}px", ev.client_x() as f64 - rect.left()));
        let _ = style.set_property("--flow-button-y", &format!("{}px", ev.client_y() as f64 - rect.top()));
    };
    let vars = [fill_color.map(|c| format!("--flow-button-fill:{c}")), text_color.map(|c| format!("--flow-button-text:{c}"))]
        .into_iter()
        .flatten()
        .collect::<Vec<_>>()
        .join(";");
    view! {
        <Button class=format!("[&>span]:rounded-[inherit] {class}") disabled=disabled on:pointerenter=crossed on:pointerleave=crossed size=size variant=variant>
            <span class="contents" data-slot="flow-button-colors" style=vars>
                <span
                    aria-hidden="true"
                    class="pointer-events-none absolute -inset-px rounded-[inherit] bg-(--flow-button-fill,var(--primary)) transition-[clip-path] duration-500 ease-out [clip-path:circle(0%_at_var(--flow-button-x,50%)_var(--flow-button-y,50%))] group-hover/button:[clip-path:circle(150%_at_var(--flow-button-x,50%)_var(--flow-button-y,50%))] group-focus-visible/button:[clip-path:circle(150%_at_var(--flow-button-x,50%)_var(--flow-button-y,50%))] motion-reduce:transition-none"
                    data-slot="flow-button-fill"
                    node_ref=fill
                ></span>
                <span class="relative inline-flex items-center gap-[inherit] transition-colors duration-300 group-hover/button:text-(--flow-button-text,var(--primary-foreground)) group-focus-visible/button:text-(--flow-button-text,var(--primary-foreground))">
                    {children()}
                </span>
            </span>
        </Button>
    }
}
