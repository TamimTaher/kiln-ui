//! Dim text with a pool of light that follows the pointer. Two backgrounds
//! are clipped to the letters: a faint flat layer, and over it a radial
//! gradient of full color centered where the pointer is, fading to
//! nothing at its edge. Away from the pointer the light rests mid-line.

use super::text_fx::track_pointer;
use leptos::prelude::*;

const STYLE: &str = "[data-slot=spotlight-text]{--c:var(--spotlight-text-color,var(--foreground));--d:color-mix(in oklab,var(--c) calc(var(--spotlight-text-dim,.2) * 100%),transparent);display:inline-block;background:radial-gradient(circle var(--spotlight-text-radius,4em) at var(--x,50%) var(--y,50%),var(--c),transparent),linear-gradient(var(--d),var(--d));-webkit-background-clip:text;background-clip:text;color:transparent}\
@media (forced-colors:active){[data-slot=spotlight-text]{background:none;color:CanvasText}}";

#[component]
pub fn SpotlightText(
    /// The text.
    #[prop(into)]
    text: String,
    /// The pool of light's radius, in ems.
    #[prop(default = 4.0)]
    radius: f64,
    /// How visible the unlit text is, from 0 to 1.
    #[prop(default = 0.2)]
    dim: f64,
    /// The light's color, any CSS color. The theme's foreground by default.
    #[prop(optional, into)]
    color: Option<String>,
    #[prop(optional, into)] class: String,
) -> impl IntoView {
    let vars = format!(
        "--spotlight-text-radius:{radius}em;--spotlight-text-dim:{dim}{}",
        color.map(|c| format!(";--spotlight-text-color:{c}")).unwrap_or_default()
    );
    view! {
        <span class=class data-slot="spotlight-text" style=vars on:pointermove=move |ev| track_pointer(&ev)>
            <style>{STYLE}</style>
            {text}
        </span>
    }
}
