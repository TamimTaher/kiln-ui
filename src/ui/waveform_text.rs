//! A word with a level meter under it. Each letter stands in a column over
//! a thin bar; while playing, every bar grows and shrinks on one keyframe
//! animation whose length and head start are worked out with CSS mod()
//! from the letter's place, so they move like the bands of an equalizer.
//! Stopped, the bars are dots. With reduced motion they rest at half height.

use super::text_fx::{chars_of, parts};
use leptos::prelude::*;

const STYLE: &str = "@keyframes waveform-text{from{scale:1 .15}to{scale:1 1}}\
[data-slot=waveform-text] [data-char]{display:inline-flex;flex-direction:column;align-items:center;gap:.18em}\
[data-slot=waveform-text] [data-bar]{width:.12em;min-width:2px;height:var(--waveform-text-bar,.9em);border-radius:1em;background:var(--waveform-text-color,currentColor);opacity:.7;transform-origin:50% 0;scale:1 .08;transition:scale 300ms ease-out}\
[data-slot=waveform-text][data-playing] [data-bar]{animation:waveform-text calc((380ms + mod(var(--i) * 7,5) * 90ms) / var(--waveform-text-speed,1)) ease-in-out calc(mod(var(--i) * 13,7) * -110ms) infinite alternate}\
@media (prefers-reduced-motion:reduce){[data-slot=waveform-text][data-playing] [data-bar]{animation:none;scale:1 .5}}";

#[component]
pub fn WaveformText(
    /// The text.
    #[prop(into)]
    text: String,
    /// Whether the bars move.
    #[prop(default = Signal::stored(true), into)]
    playing: Signal<bool>,
    /// How tall the bars reach, in ems.
    #[prop(default = 0.9)]
    bar: f64,
    /// The bars' color, any CSS color. The text's own color by default.
    #[prop(optional, into)]
    color: Option<String>,
    /// Scales every bar's tempo.
    #[prop(default = 1.0)]
    speed: f64,
    #[prop(optional, into)] class: String,
) -> impl IntoView {
    let vars = format!(
        "--waveform-text-bar:{bar}em;--waveform-text-speed:{speed}{}",
        color.map(|c| format!(";--waveform-text-color:{c}")).unwrap_or_default()
    );
    view! {
        <span class=class data-playing=move || playing.get().then_some("") data-slot="waveform-text" style=vars>
            <style>{STYLE}</style>
            <span class="sr-only">{text.clone()}</span>
            <span aria-hidden="true" class="inline-flex items-start whitespace-pre">
                {parts(&text)
                    .into_iter()
                    .map(|part| match part.word {
                        None => part.text.into_any(),
                        Some(_) => chars_of(&part.text)
                            .into_iter()
                            .enumerate()
                            .map(|(offset, ch)| view! {
                                <span data-char="" style=format!("--i:{}", part.first_char + offset)>
                                    <span>{ch}</span>
                                    <span data-bar=""></span>
                                </span>
                            })
                            .collect_view()
                            .into_any(),
                    })
                    .collect_view()}
            </span>
        </span>
    }
}
