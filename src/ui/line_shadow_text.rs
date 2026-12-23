//! Text with a shadow drawn in fine diagonal lines. The shadow is a copy
//! of the text in a pseudo-element (its text comes from `data-text`), set
//! a little down and to the side behind the letters and filled with a
//! striped background clipped to its glyphs. A keyframe animation slides
//! the stripes by a whole number of repeats, so the loop has no seam.
//! With reduced motion the lines stand still.

use leptos::prelude::*;

const STYLE: &str = "@keyframes line-shadow-text{to{background-position:2.4em -2.4em}}\
[data-slot=line-shadow-text]{position:relative;display:inline-block;isolation:isolate;--c:var(--line-shadow-text-color,currentColor)}\
[data-slot=line-shadow-text]::after{content:attr(data-text);content:attr(data-text) / '';position:absolute;inset:0;z-index:-1;pointer-events:none;translate:var(--line-shadow-text-x,.07em) var(--line-shadow-text-y,.07em);background:linear-gradient(45deg,transparent 42%,var(--c) 42%,var(--c) 58%,transparent 58%) 0 0/.12em .12em;-webkit-background-clip:text;background-clip:text;color:transparent;animation:line-shadow-text var(--line-shadow-text-duration,14000ms) linear infinite}\
@media (prefers-reduced-motion:reduce){[data-slot=line-shadow-text]::after{animation:none}}\
@media (forced-colors:active){[data-slot=line-shadow-text]::after{display:none}}";

#[component]
pub fn LineShadowText(
    /// The text.
    #[prop(into)]
    text: String,
    /// The lines' color, any CSS color. The text's own color by default.
    #[prop(optional, into)]
    shadow_color: Option<String>,
    /// How far the shadow sits to the side, in ems.
    #[prop(default = 0.07)]
    x: f64,
    /// How far it sits below, in ems; negative is above.
    #[prop(default = 0.07)]
    y: f64,
    /// How long the lines take to run through once, in milliseconds (14000).
    #[prop(optional, into)]
    duration: Option<u32>,
    #[prop(optional, into)] class: String,
) -> impl IntoView {
    let vars = format!(
        "--line-shadow-text-x:{x}em;--line-shadow-text-y:{y}em{}{}",
        shadow_color.map(|c| format!(";--line-shadow-text-color:{c}")).unwrap_or_default(),
        duration.map(|d| format!(";--line-shadow-text-duration:{d}ms")).unwrap_or_default(),
    );
    let copy = text.clone();
    view! {
        <span class=class data-slot="line-shadow-text" data-text=copy style=vars>
            <style>{STYLE}</style>
            {text}
        </span>
    }
}
