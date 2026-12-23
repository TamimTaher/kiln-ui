//! A ripple that runs out from the letter you press. The press finds the
//! nearest letter and writes its place to the line, then flips a marker
//! between two identical animations so the same keyframes start again;
//! each letter's hop is delayed by how many letters it is from that
//! place. With reduced motion nothing moves.

use super::text_fx::{for_each_char, letters};
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;

// Two names for one animation: switching between them restarts it.
const STYLE: &str = "@keyframes ripple-text-a{30%{translate:0 calc(var(--ripple-text-height,.35em) * -1);scale:1.12}}\
@keyframes ripple-text-b{30%{translate:0 calc(var(--ripple-text-height,.35em) * -1);scale:1.12}}\
[data-slot=ripple-text]{cursor:pointer}\
[data-slot=ripple-text] [data-char]{display:inline-block;--away:max(var(--i) - var(--ripple-text-from,0),var(--ripple-text-from,0) - var(--i))}\
@media (prefers-reduced-motion:no-preference){\
[data-slot=ripple-text][data-ripple=a] [data-char]{animation:ripple-text-a 520ms cubic-bezier(.3,.6,.4,1) calc(var(--away) * var(--ripple-text-stagger,35ms)) both}\
[data-slot=ripple-text][data-ripple=b] [data-char]{animation:ripple-text-b 520ms cubic-bezier(.3,.6,.4,1) calc(var(--away) * var(--ripple-text-stagger,35ms)) both}}";

#[component]
pub fn RippleText(
    /// The text.
    #[prop(into)]
    text: String,
    /// How long the ripple takes to pass from one letter to the next, in milliseconds.
    #[prop(default = 35)]
    stagger: u32,
    /// How high each letter hops, in ems.
    #[prop(default = 0.35)]
    height: f64,
    #[prop(optional, into)] class: String,
) -> impl IntoView {
    // Which letter the ripple starts from, and how many there have been.
    let ripple = RwSignal::new((0_usize, 0_u32));
    let press = move |ev: web_sys::PointerEvent| {
        let Some(root) = ev.current_target().and_then(|target| target.dyn_into::<web_sys::Element>().ok()) else { return };
        let (x, y) = (f64::from(ev.client_x()), f64::from(ev.client_y()));
        // The letter nearest the press, by counting through them.
        let (place, nearest) = (std::cell::Cell::new(0_usize), std::cell::Cell::new((f64::MAX, 0_usize)));
        for_each_char(&root, |letter| {
            let rect = letter.get_bounding_client_rect();
            let distance = (rect.left() + rect.width() / 2.0 - x).hypot(rect.top() + rect.height() / 2.0 - y);
            if distance < nearest.get().0 {
                nearest.set((distance, place.get()));
            }
            place.set(place.get() + 1);
        });
        ripple.update(|(from, count)| (*from, *count) = (nearest.get().1, *count + 1));
    };
    view! {
        <span
            class=class
            data-ripple=move || match ripple.get().1 {
                0 => None,
                count if count % 2 == 1 => Some("a"),
                _ => Some("b"),
            }
            data-slot="ripple-text"
            style=move || format!("--ripple-text-from:{};--ripple-text-stagger:{stagger}ms;--ripple-text-height:{height}em", ripple.get().0)
            on:pointerdown=press
        >
            <style>{STYLE}</style>
            <span class="sr-only">{text.clone()}</span>
            <span aria-hidden="true">{letters(&text, "")}</span>
        </span>
    }
}
