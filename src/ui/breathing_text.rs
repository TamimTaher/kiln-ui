//! Text that breathes. One slow keyframe animation on the text swells it a
//! little, eases its letters apart, thickens them and brightens them, and
//! lets all four settle back: in for half the cycle, out for the other
//! half. With reduced motion the text is still.

use leptos::prelude::*;

const STYLE: &str = "@keyframes breathing-text{50%{scale:var(--breathing-text-scale,1.06);letter-spacing:.05em;opacity:1;font-weight:var(--breathing-text-max,700)}}\
[data-slot=breathing-text]{display:inline-block;opacity:.7;font-weight:var(--breathing-text-min,350);animation:breathing-text var(--breathing-text-duration,8000ms) ease-in-out infinite}\
@media (prefers-reduced-motion:reduce){[data-slot=breathing-text]{animation:none;opacity:1}}";

#[component]
pub fn BreathingText(
    /// The text.
    #[prop(into)]
    text: String,
    /// One whole breath, in and out, in milliseconds (8000).
    #[prop(optional, into)]
    duration: Option<u32>,
    /// How large it swells at the top of the breath.
    #[prop(default = 1.06)]
    scale: f64,
    /// The font weight at rest.
    #[prop(default = 350)]
    min_weight: u32,
    /// The font weight at the top of the breath.
    #[prop(default = 700)]
    max_weight: u32,
    #[prop(optional, into)] class: String,
) -> impl IntoView {
    let vars = format!(
        "--breathing-text-scale:{scale};--breathing-text-min:{min_weight};--breathing-text-max:{max_weight}{}",
        duration.map(|d| format!(";--breathing-text-duration:{d}ms")).unwrap_or_default()
    );
    view! {
        <span class=class data-slot="breathing-text" style=vars>
            <style>{STYLE}</style>
            {text}
        </span>
    }
}
