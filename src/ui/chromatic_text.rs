//! Text with its colors pulled apart at the edges: two text shadows, one
//! slipped each way, that a keyframe animation drifts further apart and
//! back. The text itself is untouched. With reduced motion they hold still.

use leptos::prelude::*;

const STYLE: &str = "@keyframes chromatic-text{50%{text-shadow:calc(var(--o) * -2.4) calc(var(--o) * .5) var(--a),calc(var(--o) * 2.4) calc(var(--o) * -.5) var(--b)}}\
[data-slot=chromatic-text]{--o:var(--chromatic-text-offset,.03em);--a:var(--chromatic-text-a,oklch(.65 .27 25 / .8));--b:var(--chromatic-text-b,oklch(.8 .14 205 / .8));text-shadow:calc(var(--o) * -1) 0 var(--a),var(--o) 0 var(--b)}\
[data-slot=chromatic-text][data-animate]{animation:chromatic-text var(--chromatic-text-duration,2600ms) ease-in-out infinite}\
@media (prefers-reduced-motion:reduce){[data-slot=chromatic-text]{animation:none!important}}";

#[component]
pub fn ChromaticText(
    /// The text.
    #[prop(into)]
    text: String,
    /// How far the fringes sit from the text at rest, in ems.
    #[prop(default = 0.03)]
    offset: f64,
    /// The two fringes, any CSS colors. Red and cyan by default.
    #[prop(optional)]
    colors: Option<(&'static str, &'static str)>,
    /// One drift out and back, in milliseconds (2600).
    #[prop(optional, into)]
    duration: Option<u32>,
    /// Whether the fringes drift; `false` holds them still.
    #[prop(default = true)]
    animate: bool,
    #[prop(optional, into)] class: String,
) -> impl IntoView {
    let vars = format!(
        "--chromatic-text-offset:{offset}em{}{}",
        colors.map(|(a, b)| format!(";--chromatic-text-a:{a};--chromatic-text-b:{b}")).unwrap_or_default(),
        duration.map(|d| format!(";--chromatic-text-duration:{d}ms")).unwrap_or_default(),
    );
    view! {
        <span class=class data-animate=animate.then_some("") data-slot="chromatic-text" style=vars>
            <style>{STYLE}</style>
            {text}
        </span>
    }
}
