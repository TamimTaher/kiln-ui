//! A band of repeating text whose speed follows the page's scroll. A timer
//! moves the strip by its own drift plus a share of how fast the page
//! scrolled since the last tick, in the direction it was scrolled, and
//! wraps after the width of exactly one repeat, measured from the page,
//! so the loop has no seam. The scroll's push fades out over a few ticks.
//! With reduced motion the band holds still.

use super::text_fx::{every, reduced_motion};
use leptos::html::Span;
use leptos::prelude::*;

/// How often the strip moves, in milliseconds.
const TICK: u32 = 16;
/// How many times the phrase is repeated.
const COPIES: usize = 8;

#[component]
pub fn ScrollVelocity(
    /// The phrase, repeated along the band. End it with a separator.
    #[prop(into)]
    text: String,
    /// The drift, in pixels a second; negative runs the other way.
    #[prop(default = 50.0)]
    speed: f64,
    /// How strongly the page's scroll speed adds to the drift; 0 ignores it.
    #[prop(default = 4.0)]
    boost: f64,
    #[prop(optional, into)] class: String,
) -> impl IntoView {
    let strip = NodeRef::<Span>::new();
    if !reduced_motion() {
        let scroll_y = || window().scroll_y().unwrap_or(0.0);
        // How far the strip has moved, the page's last scroll position, and the scroll's fading push.
        let state = StoredValue::new((0.0_f64, scroll_y(), 0.0_f64));
        every(TICK, move || {
            let Some(strip) = strip.get_untracked() else { return };
            let Some(unit) = strip.first_element_child().map(|copy| copy.get_bounding_client_rect().width()).filter(|width| *width > 0.0) else { return };
            let (mut moved, last_y, mut push) = state.get_value();
            let y = scroll_y();
            // A scroll adds its distance at once; what's left of earlier ones dies away.
            push = push * 0.9 + (y - last_y) * boost;
            moved = (moved + speed * f64::from(TICK) / 1000.0 + push * 0.1).rem_euclid(unit);
            state.set_value((moved, y, push));
            let _ = web_sys::HtmlElement::style(&strip).set_property("translate", &format!("{:.1}px 0", -moved));
        });
    }
    view! {
        <span class=format!("block overflow-hidden {class}") data-slot="scroll-velocity">
            <span class="sr-only">{text.clone()}</span>
            <span aria-hidden="true" class="flex w-max select-none whitespace-pre will-change-[translate]" dir="ltr" node_ref=strip>
                {(0..COPIES).map(|_| view! { <span class="shrink-0">{text.clone()}</span> }).collect_view()}
            </span>
        </span>
    }
}
