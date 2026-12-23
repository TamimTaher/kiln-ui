//! A word you can drag about. Pressing captures the pointer; while it is
//! down, how far it has moved is written to the word as an offset, and
//! every letter moves to that offset on a springy transition delayed by
//! its place, so they follow one after another. Letting go sets the offset
//! back to nothing. With reduced motion they move together, without spring.

use super::text_fx::letters;
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;

const STYLE: &str = "[data-slot=inertia-text]{display:inline-block;cursor:grab;touch-action:none;user-select:none;-webkit-user-select:none}\
[data-slot=inertia-text][data-dragging]{cursor:grabbing}\
[data-slot=inertia-text] [data-char]{display:inline-block;translate:var(--inertia-text-x,0px) var(--inertia-text-y,0px);transition:translate 650ms cubic-bezier(.2,1.6,.4,1) calc(var(--i) * var(--inertia-text-lag,22ms))}\
@media (prefers-reduced-motion:reduce){[data-slot=inertia-text] [data-char]{transition:none}}";

#[component]
pub fn InertiaText(
    /// The text.
    #[prop(into)]
    text: String,
    /// How far behind its neighbor each letter follows, in milliseconds.
    #[prop(default = 22)]
    lag: u32,
    #[prop(optional, into)] class: String,
) -> impl IntoView {
    // Where the press began; `None` while nothing is held.
    let origin = RwSignal::new(None::<(f64, f64)>);
    let offset = RwSignal::new((0.0, 0.0));
    let press = move |ev: web_sys::PointerEvent| {
        if let Some(word) = ev.current_target().and_then(|target| target.dyn_into::<web_sys::Element>().ok()) {
            let _ = word.set_pointer_capture(ev.pointer_id());
        }
        origin.set(Some((f64::from(ev.client_x()), f64::from(ev.client_y()))));
    };
    let drag = move |ev: web_sys::PointerEvent| {
        if let Some((x, y)) = origin.get_untracked() {
            offset.set((f64::from(ev.client_x()) - x, f64::from(ev.client_y()) - y));
        }
    };
    let release = move |_: web_sys::PointerEvent| {
        origin.set(None);
        offset.set((0.0, 0.0));
    };
    view! {
        <span
            class=class
            data-dragging=move || origin.get().is_some().then_some("")
            data-slot="inertia-text"
            style=move || {
                let (x, y) = offset.get();
                format!("--inertia-text-x:{x:.0}px;--inertia-text-y:{y:.0}px;--inertia-text-lag:{lag}ms")
            }
            on:pointerdown=press
            on:pointermove=drag
            on:pointerup=release
            on:pointercancel=release
        >
            <style>{STYLE}</style>
            <span class="sr-only">{text.clone()}</span>
            <span aria-hidden="true">{letters(&text, "")}</span>
        </span>
    }
}
