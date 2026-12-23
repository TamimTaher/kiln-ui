//! A neon tube sign. Layered text shadows in one color make a tight halo
//! and a wide glow around a hot core; a slow keyframe animation swells the
//! glow, and switching the sign on plays a short stutter first. Off, the
//! tube is grey glass. With reduced motion it is simply on or off.

use leptos::prelude::*;

const STYLE: &str = "@keyframes neon-text-start{0%,12%,20%,34%{opacity:.25}8%,16%,28%,42%,100%{opacity:1}}\
@keyframes neon-text-pulse{50%{text-shadow:0 0 .06em #fff,0 0 .2em var(--c),0 0 .5em var(--c),0 0 .9em var(--c)}}\
[data-slot=neon-text]{--c:var(--neon-text-color,oklch(.72 .24 345));display:inline-block;color:color-mix(in oklab,var(--foreground) 22%,transparent);transition:color 150ms}\
[data-slot=neon-text][data-on]{color:var(--c);text-shadow:0 0 .08em color-mix(in oklab,var(--c) 40%,white),0 0 .28em var(--c),0 0 .7em var(--c),0 0 1.4em var(--c)}\
.dark [data-slot=neon-text][data-on]{color:color-mix(in oklab,var(--c) 22%,white)}\
@media (prefers-reduced-motion:no-preference){\
[data-slot=neon-text][data-on]{animation:neon-text-start 900ms steps(1) both}\
[data-slot=neon-text][data-on][data-pulse]{animation:neon-text-start 900ms steps(1) both,neon-text-pulse 3.2s ease-in-out 900ms infinite}}";

#[component]
pub fn NeonText(
    /// The text.
    #[prop(into)]
    text: String,
    /// The gas's color, any CSS color. A hot pink by default.
    #[prop(optional, into)]
    color: Option<String>,
    /// Whether the tube is lit.
    #[prop(default = Signal::stored(true), into)]
    lit: Signal<bool>,
    /// Whether the glow breathes.
    #[prop(default = true)]
    pulse: bool,
    #[prop(optional, into)] class: String,
) -> impl IntoView {
    view! {
        <span
            class=class
            data-on=move || lit.get().then_some("")
            data-pulse=pulse.then_some("")
            data-slot="neon-text"
            style=color.map(|c| format!("--neon-text-color:{c}"))
        >
            <style>{STYLE}</style>
            {text}
        </span>
    }
}
