//! A phrase running endlessly along a curve. The curve is an SVG path on a
//! grid 1000 wide, with the phrase repeated along it as a textPath. A
//! timer moves where the text starts on the path, a little each tick,
//! and wraps after the length of exactly one repeat, measured from the
//! page, so the loop has no seam. With reduced motion it holds still.

use super::text_fx::{every, reduced_motion};
use leptos::html::Span;
use leptos::prelude::*;
use leptos::wasm_bindgen::{JsCast, JsValue};
use std::sync::atomic::{AtomicUsize, Ordering};
use web_sys::js_sys::{Function, Reflect};

static NEXT_ID: AtomicUsize = AtomicUsize::new(0);

/// How often the text moves, in milliseconds.
const TICK: u32 = 30;

/// `text` with the characters HTML would read as markup written as entities.
fn escaped(text: &str) -> String {
    text.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;")
}

#[component]
pub fn CurvedLoop(
    /// The phrase, repeated along the curve. End it with a separator.
    #[prop(into)]
    text: String,
    /// How far the middle of the path sits below its ends, on a grid 1000 wide; negative arches.
    #[prop(default = 70.0)]
    curve: f64,
    /// How fast the phrase travels, in grid units a second; negative runs backward.
    #[prop(default = 70.0)]
    speed: f64,
    #[prop(optional, into)] class: String,
) -> impl IntoView {
    let id = format!("curved-loop-{}", NEXT_ID.fetch_add(1, Ordering::Relaxed));
    // Enough repeats to cover the path with one to spare, whatever the phrase's length.
    let repeats = (2600 / (text.chars().count().max(1) * 22)).max(2) + 1;
    // The ends sit high enough for the letters; the control point pulls the middle down (or up) by `curve`.
    let ends = 64.0 + (-curve).max(0.0);
    let svg = format!(
        r##"<svg viewBox="0 0 1000 {height}" focusable="false"><path id="{id}" d="M-150 {ends} Q500 {control} 1150 {ends}" fill="none"/><text><textPath href="#{id}" startOffset="0">{copies}</textPath></text></svg>"##,
        height = 90.0 + curve.abs(),
        control = ends + curve * 2.0,
        copies = escaped(&text).replace(' ', "\u{a0}").repeat(repeats),
    );
    let root = NodeRef::<Span>::new();
    if !reduced_motion() && speed != 0.0 {
        let travelled = StoredValue::new(0.0_f64);
        every(TICK, move || {
            let Some(root) = root.get_untracked() else { return };
            let Ok(Some(path_text)) = root.query_selector("textPath") else { return };
            // One repeat's length along the path: the whole text's, shared out.
            let measure = Reflect::get(&path_text, &"getComputedTextLength".into()).ok().and_then(|f| f.dyn_into::<Function>().ok());
            let total = measure.and_then(|f| f.call0(&path_text).ok()).and_then(|length: JsValue| length.as_f64()).unwrap_or(0.0);
            let unit = total / repeats as f64;
            if unit <= 0.0 {
                return;
            }
            travelled.update_value(|travelled| *travelled = (*travelled + speed * f64::from(TICK) / 1000.0).rem_euclid(unit));
            // The text starts before the path does, by up to one repeat, and slides back toward it.
            let _ = path_text.set_attribute("startOffset", &format!("{:.1}", travelled.get_value() - unit));
        });
    }
    view! {
        <span class=format!("block {class}") data-slot="curved-loop" node_ref=root>
            <span class="sr-only">{text}</span>
            <span
                aria-hidden="true"
                class="block select-none [&_svg]:block [&_svg]:w-full [&_text]:fill-current [&_text]:text-[52px]"
                inner_html=svg
            ></span>
        </span>
    }
}
