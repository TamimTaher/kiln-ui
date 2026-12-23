//! Hollow lettering that fills from the baseline up. The outline is a text
//! stroke on transparent letters; the fill is a flat background clipped to
//! the glyphs, as tall as nothing at rest and grown to full height by a
//! transition on hover, or when a link around it has keyboard focus. With
//! reduced motion the fill appears at once.

use leptos::prelude::*;

const STYLE: &str = "[data-slot=outline-text]{--c:var(--outline-text-color,currentColor);display:inline-block;-webkit-text-stroke:var(--outline-text-stroke,.03em) var(--c);color:transparent;background:linear-gradient(var(--outline-text-fill,var(--c)),var(--outline-text-fill,var(--c))) 0 100%/100% 0% no-repeat;-webkit-background-clip:text;background-clip:text;transition:background-size var(--outline-text-duration,450ms) cubic-bezier(.3,.7,.2,1)}\
[data-slot=outline-text]:is(:hover,[data-filled]),:focus-visible>[data-slot=outline-text]{background-size:100% 100%}\
@media (prefers-reduced-motion:reduce){[data-slot=outline-text]{transition:none}}\
@media (forced-colors:active){[data-slot=outline-text]{-webkit-text-stroke:0;background:none;color:CanvasText}}";

#[component]
pub fn OutlineText(
    /// The text.
    #[prop(into)]
    text: String,
    /// The outline's width, in ems.
    #[prop(default = 0.03)]
    stroke: f64,
    /// The outline's color, any CSS color. The text's own color by default.
    #[prop(optional, into)]
    color: Option<String>,
    /// The color that rises through the letters. The outline's color by default.
    #[prop(optional, into)]
    fill_color: Option<String>,
    /// Starts the text filled.
    #[prop(optional)]
    filled: bool,
    /// How long the fill takes, in milliseconds (450).
    #[prop(optional, into)]
    duration: Option<u32>,
    #[prop(optional, into)] class: String,
) -> impl IntoView {
    // The stroke takes the text's color, so that is read before the letters turn transparent.
    let vars = format!(
        "--outline-text-stroke:{stroke}em{}{}{}",
        color.map(|c| format!(";--outline-text-color:{c}")).unwrap_or_default(),
        fill_color.map(|c| format!(";--outline-text-fill:{c}")).unwrap_or_default(),
        duration.map(|d| format!(";--outline-text-duration:{d}ms")).unwrap_or_default(),
    );
    view! {
        <span class=class data-filled=filled.then_some("") data-slot="outline-text" style=vars>
            <style>{STYLE}</style>
            {text}
        </span>
    }
}
