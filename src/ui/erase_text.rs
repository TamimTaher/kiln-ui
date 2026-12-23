//! Text you can rub out with the pointer. Moving over it marks each letter
//! within the eraser's reach as erased, which fades and blurs it away with
//! a transition; a timer unmarks the letter after a wait and it fades
//! back. With reduced motion nothing is erased.

use super::text_fx::{for_each_char, letters, reduced_motion};
use leptos::prelude::*;
use std::time::Duration;

const STYLE: &str = "[data-slot=erase-text] [data-char]{display:inline-block;transition:opacity 700ms ease-out,filter 700ms ease-out}\
[data-slot=erase-text] [data-char][data-erased]{opacity:0;filter:blur(.18em);transition-duration:140ms}";

#[component]
pub fn EraseText(
    /// The text.
    #[prop(into)]
    text: String,
    /// The eraser's reach around the pointer, in pixels.
    #[prop(default = 28.0)]
    radius: f64,
    /// How long a letter stays erased, in milliseconds; 0 keeps it erased.
    #[prop(default = 1800)]
    restore: u32,
    #[prop(optional, into)] class: String,
) -> impl IntoView {
    let still = reduced_motion();
    let rub = move |ev: web_sys::PointerEvent| {
        use leptos::wasm_bindgen::JsCast;
        let Some(root) = ev.current_target().and_then(|target| target.dyn_into::<web_sys::Element>().ok()) else { return };
        if still {
            return;
        }
        let (x, y) = (f64::from(ev.client_x()), f64::from(ev.client_y()));
        for_each_char(&root, |letter| {
            let rect = letter.get_bounding_client_rect();
            let reached = (rect.left() + rect.width() / 2.0 - x).hypot(rect.top() + rect.height() / 2.0 - y) < radius;
            if !reached || letter.has_attribute("data-erased") {
                return;
            }
            let _ = letter.set_attribute("data-erased", "");
            if restore > 0 {
                set_timeout(move || { let _ = letter.remove_attribute("data-erased"); }, Duration::from_millis(u64::from(restore)));
            }
        });
    };
    view! {
        <span class=class data-slot="erase-text" on:pointermove=rub>
            <style>{STYLE}</style>
            <span class="sr-only">{text.clone()}</span>
            <span aria-hidden="true">{letters(&text, "")}</span>
        </span>
    }
}
