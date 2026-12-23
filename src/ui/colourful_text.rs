//! Every letter in a color of its own, each moving through the palette a
//! step behind its neighbor. One color keyframe animation runs on each
//! letter, started early by its place in the text, so the palette ripples
//! along the line. With reduced motion the letters keep the colors they
//! start on.

use super::text_fx::letters;
use leptos::prelude::*;

const STYLE: &str = "@keyframes colourful-text{0%,100%{color:var(--c0)}20%{color:var(--c1)}40%{color:var(--c2)}60%{color:var(--c3)}80%{color:var(--c4)}}\
[data-slot=colourful-text] [data-char]{display:inline-block;animation:colourful-text var(--colourful-text-duration,4000ms) linear calc(var(--i) * var(--colourful-text-step,180ms) * -1) infinite}\
@media (prefers-reduced-motion:reduce){[data-slot=colourful-text] [data-char]{animation-play-state:paused}}";

const BRIGHTS: [&str; 5] = ["oklch(0.68 0.22 20)", "oklch(0.78 0.17 75)", "oklch(0.74 0.19 150)", "oklch(0.7 0.16 240)", "oklch(0.68 0.23 310)"];

#[component]
pub fn ColourfulText(
    /// The text.
    #[prop(into)]
    text: String,
    /// The palette, up to five CSS colors; fewer are repeated. Five brights by default.
    #[prop(optional)]
    colors: Vec<&'static str>,
    /// One trip through the palette, in milliseconds (4000).
    #[prop(optional, into)]
    duration: Option<u32>,
    /// How far behind its neighbor each letter runs, in milliseconds (180).
    #[prop(optional, into)]
    step: Option<u32>,
    #[prop(optional, into)] class: String,
) -> impl IntoView {
    let colors = if colors.is_empty() { BRIGHTS.to_vec() } else { colors };
    let mut vars: Vec<String> = (0..5).map(|slot| format!("--c{slot}:{}", colors[slot % colors.len()])).collect();
    vars.extend(duration.map(|d| format!("--colourful-text-duration:{d}ms")));
    vars.extend(step.map(|s| format!("--colourful-text-step:{s}ms")));
    view! {
        <span class=class data-slot="colourful-text" style=vars.join(";")>
            <style>{STYLE}</style>
            <span class="sr-only">{text.clone()}</span>
            <span aria-hidden="true">{letters(&text, "")}</span>
        </span>
    }
}
