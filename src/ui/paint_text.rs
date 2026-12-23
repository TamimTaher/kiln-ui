//! Outlined letters you color in with the pointer. Each letter is hollow,
//! a text stroke on transparent ink; moving over the text marks the
//! letters within the brush's reach as painted, and a transition fills
//! them with the paint. Paint stays, unless told to clear after the
//! pointer leaves. With reduced motion letters fill at once.

use super::text_fx::{for_each_char, letters};
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use std::time::Duration;

const STYLE: &str = "[data-slot=paint-text]{--c:var(--paint-text-color,currentColor)}\
[data-slot=paint-text] [data-char]{display:inline-block;-webkit-text-stroke:.025em var(--c);color:transparent;transition:color 350ms ease-out}\
[data-slot=paint-text] [data-char][data-painted]{color:var(--c)}\
@media (prefers-reduced-motion:reduce){[data-slot=paint-text] [data-char]{transition:none}}\
@media (forced-colors:active){[data-slot=paint-text] [data-char]{-webkit-text-stroke:0;color:CanvasText}}";

#[component]
pub fn PaintText(
    /// The text.
    #[prop(into)]
    text: String,
    /// The paint, any CSS color. The text's own color by default.
    #[prop(optional, into)]
    color: Option<String>,
    /// The brush's reach around the pointer, in pixels.
    #[prop(default = 24.0)]
    radius: f64,
    /// Clears the paint this many milliseconds after the pointer leaves; 0 keeps it.
    #[prop(optional)]
    reset_after: u32,
    /// Called once every letter is painted.
    #[prop(optional, into)]
    on_complete: Option<Callback<()>>,
    #[prop(optional, into)] class: String,
) -> impl IntoView {
    let complete = StoredValue::new(false);
    let brush = move |ev: web_sys::PointerEvent| {
        let Some(root) = ev.current_target().and_then(|target| target.dyn_into::<web_sys::Element>().ok()) else { return };
        let (x, y) = (f64::from(ev.client_x()), f64::from(ev.client_y()));
        let bare = std::cell::Cell::new(0);
        for_each_char(&root, |letter| {
            let rect = letter.get_bounding_client_rect();
            if (rect.left() + rect.width() / 2.0 - x).hypot(rect.top() + rect.height() / 2.0 - y) < radius {
                let _ = letter.set_attribute("data-painted", "");
            } else if !letter.has_attribute("data-painted") {
                bare.set(bare.get() + 1);
            }
        });
        if bare.get() == 0 && !complete.get_value() {
            complete.set_value(true);
            if let Some(on_complete) = on_complete {
                on_complete.run(());
            }
        }
    };
    let leave = move |ev: web_sys::PointerEvent| {
        let Some(root) = ev.current_target().and_then(|target| target.dyn_into::<web_sys::Element>().ok()) else { return };
        if reset_after == 0 {
            return;
        }
        set_timeout(
            move || {
                for_each_char(&root, |letter| {
                    let _ = letter.remove_attribute("data-painted");
                });
                let _ = complete.try_set_value(false);
            },
            Duration::from_millis(u64::from(reset_after)),
        );
    };
    view! {
        <span class=class data-slot="paint-text" style=color.map(|c| format!("--paint-text-color:{c}")) on:pointermove=brush on:pointerleave=leave>
            <style>{STYLE}</style>
            <span class="sr-only">{text.clone()}</span>
            <span aria-hidden="true">{letters(&text, "")}</span>
        </span>
    }
}
