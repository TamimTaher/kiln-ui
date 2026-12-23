//! A sign with a bad connection: each letter glows and stutters dark on a
//! rhythm of its own. All run one keyframe animation, but its length and
//! its head start are worked out with CSS mod() from each letter's place,
//! so no two keep time. With reduced motion every letter stays lit.

use super::text_fx::letters;
use leptos::prelude::*;

const STYLE: &str = "@keyframes flickering-text{0%,17%,21%,24%,52%,56%,100%{opacity:1}19%,23%,54%{opacity:.22}}\
[data-slot=flickering-text]{color:var(--flickering-text-color,currentColor);text-shadow:0 0 .25em color-mix(in oklab,var(--flickering-text-color,currentColor) 70%,transparent),0 0 .9em color-mix(in oklab,var(--flickering-text-color,currentColor) 45%,transparent)}\
[data-slot=flickering-text] [data-char]{display:inline-block;animation:flickering-text calc((2.3s + mod(var(--i) * 7,5) * .6s) / var(--flickering-text-speed,1)) linear calc(mod(var(--i) * 13,11) * -.41s) infinite}\
@media (prefers-reduced-motion:reduce){[data-slot=flickering-text] [data-char]{animation:none}}";

#[component]
pub fn FlickeringText(
    /// The text.
    #[prop(into)]
    text: String,
    /// The light, any CSS color. The text's own color by default.
    #[prop(optional, into)]
    color: Option<String>,
    /// Scales every letter's rhythm; higher flickers more often.
    #[prop(default = 1.0)]
    speed: f64,
    #[prop(optional, into)] class: String,
) -> impl IntoView {
    let vars = format!("--flickering-text-speed:{speed}{}", color.map(|c| format!(";--flickering-text-color:{c}")).unwrap_or_default());
    view! {
        <span class=class data-slot="flickering-text" style=vars>
            <style>{STYLE}</style>
            <span class="sr-only">{text.clone()}</span>
            <span aria-hidden="true">{letters(&text, "")}</span>
        </span>
    }
}
