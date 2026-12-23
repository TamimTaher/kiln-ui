//! A Button that leans toward the pointer while it's over it and springs
//! back when it leaves. Each pointer move writes the offset into two CSS
//! variables on the button, which translate it: a short transition while
//! it follows, and an overshooting curve for the release, which reads as a
//! spring. No pull on touch, while disabled, or with reduced motion.

use super::button::{Button, Size, Variant};
use leptos::ev;
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;

/// How much of the pointer's distance from the center the button travels.
#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub enum MagneticIntensity {
    /// A sixth.
    Subtle,
    /// A third.
    #[default]
    Medium,
    /// A half: for a large button with room around it.
    Strong,
}

#[component]
pub fn MagneticButton(
    #[prop(optional)] intensity: MagneticIntensity,
    #[prop(optional)] variant: Variant,
    #[prop(optional)] size: Size,
    #[prop(optional, into)] disabled: MaybeProp<bool>,
    #[prop(optional, into)] class: String,
    children: Children,
) -> impl IntoView {
    let pull = match intensity {
        MagneticIntensity::Subtle => 0.16,
        MagneticIntensity::Medium => 0.3,
        MagneticIntensity::Strong => 0.5,
    };
    // The offset last written, to measure from where the button rests.
    let offset = StoredValue::new((0.0, 0.0));
    let write = move |node: &web_sys::HtmlElement, x: f64, y: f64| {
        offset.set_value((x, y));
        let _ = node.style().set_property("--magnetic-button-x", &format!("{x}px"));
        let _ = node.style().set_property("--magnetic-button-y", &format!("{y}px"));
        let _ = node.toggle_attribute_with_force("data-pulled", x != 0.0 || y != 0.0);
    };
    let node_of = |ev: &ev::PointerEvent| ev.current_target().and_then(|t| t.dyn_into::<web_sys::HtmlElement>().ok());
    let moved = move |ev: ev::PointerEvent| {
        if ev.pointer_type() == "touch" {
            return;
        }
        let Some(node) = node_of(&ev) else { return };
        let rect = node.get_bounding_client_rect();
        let (ox, oy) = offset.get_value();
        let x = ev.client_x() as f64 - (rect.left() - ox + rect.width() / 2.0);
        let y = ev.client_y() as f64 - (rect.top() - oy + rect.height() / 2.0);
        write(&node, x * pull, y * pull);
    };
    let left = move |ev: ev::PointerEvent| {
        if let Some(node) = node_of(&ev) {
            write(&node, 0.0, 0.0);
        }
    };
    view! {
        <Button
            class=format!(
                "translate-x-[var(--magnetic-button-x,0px)] translate-y-[var(--magnetic-button-y,0px)] transition-[translate,scale]! duration-500 ease-[cubic-bezier(0.34,1.8,0.64,1)] disabled:translate-none data-pulled:duration-150 data-pulled:ease-out motion-reduce:translate-none {class}"
            )
            disabled=disabled
            on:pointerleave=left
            on:pointermove=moved
            size=size
            variant=variant
        >
            {children()}
        </Button>
    }
}
