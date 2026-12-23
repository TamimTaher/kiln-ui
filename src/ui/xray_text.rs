//! A lens that follows the pointer over a word. A second layer lies
//! exactly over the first, in flipped colors and, if given, with another
//! text; it is clipped to a circle centered where the pointer is, which a
//! transition opens on hover and closes on leave. With reduced motion the
//! lens appears without growing.

use super::text_fx::track_pointer;
use leptos::prelude::*;

const STYLE: &str = "[data-slot=xray-text]{position:relative;display:inline-block;padding:.05em .25em;white-space:nowrap}\
[data-slot=xray-text-lens]{position:absolute;inset:0;display:grid;place-items:center;background:var(--foreground);color:var(--background);border-radius:.15em;pointer-events:none;clip-path:circle(0 at var(--x,50%) var(--y,50%));transition:clip-path 160ms ease-out}\
[data-slot=xray-text]:hover [data-slot=xray-text-lens]{clip-path:circle(var(--xray-text-radius,1.6em) at var(--x,50%) var(--y,50%))}\
@media (prefers-reduced-motion:reduce){[data-slot=xray-text-lens]{transition:none}}";

#[component]
pub fn XrayText(
    /// The text.
    #[prop(into)]
    text: String,
    /// What the lens shows instead of the text.
    #[prop(optional, into)]
    reveal: Option<String>,
    /// The lens's radius, in ems.
    #[prop(default = 1.6)]
    radius: f64,
    #[prop(optional, into)] class: String,
) -> impl IntoView {
    let under = reveal.clone().unwrap_or_else(|| text.clone());
    view! {
        <span class=class data-slot="xray-text" style=format!("--xray-text-radius:{radius}em") on:pointermove=move |ev| track_pointer(&ev)>
            <style>{STYLE}</style>
            {text}
            {reveal.map(|reveal| view! { <span class="sr-only">{reveal}</span> })}
            <span aria-hidden="true" data-slot="xray-text-lens">{under}</span>
        </span>
    }
}
