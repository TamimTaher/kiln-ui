//! A hand-drawn mark that draws itself around a phrase. The mark is one
//! SVG path on a 100 by 100 grid, stretched over the phrase's box with a
//! stroke that doesn't stretch with it, and drawn by animating its dash
//! from nothing to its whole length. With reduced motion it is already drawn.

use super::text_fx::{entrance, Trigger};
use leptos::prelude::*;

const STYLE: &str = "@keyframes annotation-text{from{stroke-dashoffset:1}}\
[data-slot=annotation-text-mark] svg{position:absolute;inset:0;width:100%;height:100%;overflow:visible}\
[data-slot=annotation-text-mark] path{fill:none;stroke:var(--annotation-text-color,currentColor);stroke-linecap:round;stroke-linejoin:round;stroke-dasharray:1;animation:annotation-text var(--annotation-text-duration,700ms) ease-out var(--annotation-text-delay,0ms) both}\
[data-slot=annotation-text][data-view=out] path{animation-play-state:paused}\
@media (prefers-reduced-motion:reduce){[data-slot=annotation-text-mark] path{animation:none}}";

/// The mark drawn on the phrase.
#[derive(Clone, Copy, PartialEq, Default)]
pub enum Annotation {
    #[default]
    Underline,
    Circle,
    Box,
    Strike,
    Brackets,
}

impl Annotation {
    /// The mark's path on a 100 by 100 grid over the phrase, a little unsteady on purpose.
    fn path(self) -> &'static str {
        match self {
            Annotation::Underline => "M1 96 C 22 90, 58 101, 99 93",
            Annotation::Circle => "M54 3 C 22 -2, 0 22, 2 52 C 4 86, 30 100, 58 98 C 86 96, 101 74, 98 44 C 95 18, 74 2, 40 8",
            Annotation::Box => "M2 9 L98 4 L97 96 L3 93 L5 1",
            Annotation::Strike => "M0 56 C 30 48, 68 62, 100 50",
            Annotation::Brackets => "M9 3 L2 5 L3 96 L10 98 M91 3 L98 5 L97 96 L90 98",
        }
    }
}

#[component]
pub fn AnnotationText(
    /// The text.
    #[prop(into)]
    text: String,
    #[prop(optional)] kind: Annotation,
    /// The ink, any CSS color. The text's own color by default.
    #[prop(optional, into)]
    color: Option<String>,
    /// The stroke's width, in pixels.
    #[prop(default = 2.0)]
    stroke: f64,
    /// How long the mark takes to draw, in milliseconds (700).
    #[prop(optional, into)]
    duration: Option<u32>,
    /// The wait before it draws, in milliseconds (0).
    #[prop(optional, into)]
    delay: Option<u32>,
    #[prop(default = Trigger::View)] trigger: Trigger,
    #[prop(optional, into)] class: String,
) -> impl IntoView {
    let (root, view) = entrance(trigger);
    let vars = [
        color.map(|c| format!("--annotation-text-color:{c}")),
        duration.map(|d| format!("--annotation-text-duration:{d}ms")),
        delay.map(|d| format!("--annotation-text-delay:{d}ms")),
    ]
    .into_iter()
    .flatten()
    .collect::<Vec<_>>()
    .join(";");
    let mark = format!(
        r#"<svg viewBox="0 0 100 100" preserveAspectRatio="none" focusable="false"><path d="{}" pathLength="1" stroke-width="{stroke}" vector-effect="non-scaling-stroke"/></svg>"#,
        kind.path()
    );
    view! {
        <span class=format!("relative inline-block {class}") data-slot="annotation-text" data-view=view node_ref=root style=vars>
            <style>{STYLE}</style>
            {text}
            // A little larger than the phrase, so a circle or a box clears the letters.
            <span aria-hidden="true" class="pointer-events-none absolute -inset-x-[0.2em] -inset-y-[0.08em]" data-slot="annotation-text-mark" inner_html=mark></span>
        </span>
    }
}
