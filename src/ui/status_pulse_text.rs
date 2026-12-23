//! A status in words behind a colored dot. A ring the dot's size ripples
//! out from it and fades, on one keyframe animation, the way a live
//! indicator does. The words carry the meaning; the dot repeats it. With
//! reduced motion the dot is steady.

use leptos::prelude::*;

const STYLE: &str = "@keyframes status-pulse-text{to{scale:2.8;opacity:0}}\
[data-slot=status-pulse-text-dot]{position:relative;flex:none;width:.55em;height:.55em;border-radius:50%;background:var(--status-pulse-text-color)}\
[data-slot=status-pulse-text][data-pulse] [data-slot=status-pulse-text-dot]::after{content:'';position:absolute;inset:0;border-radius:50%;background:inherit;opacity:.7;animation:status-pulse-text 1.6s cubic-bezier(0,0,.2,1) infinite}\
[data-slot=status-pulse-text][data-tint]{color:var(--status-pulse-text-color)}\
@media (prefers-reduced-motion:reduce){[data-slot=status-pulse-text-dot]::after{animation:none!important;opacity:0!important}}";

/// What the dot's color says.
#[derive(Clone, Copy, PartialEq, Default)]
pub enum StatusTone {
    #[default]
    Success,
    Warning,
    Error,
    Info,
    Neutral,
}

#[component]
pub fn StatusPulseText(
    /// The status, in words.
    #[prop(into)]
    text: String,
    #[prop(optional)] tone: StatusTone,
    /// Whether a ring ripples out from the dot.
    #[prop(default = true)]
    pulse: bool,
    /// Colors the words as well as the dot.
    #[prop(optional)]
    tint: bool,
    #[prop(optional, into)] class: String,
) -> impl IntoView {
    let color = match tone {
        StatusTone::Success => "var(--success)",
        StatusTone::Warning => "var(--warning)",
        StatusTone::Error => "var(--destructive)",
        StatusTone::Info => "var(--info)",
        StatusTone::Neutral => "var(--muted-foreground)",
    };
    view! {
        <span
            class=format!("inline-flex items-center gap-[0.55em] {class}")
            data-pulse=pulse.then_some("")
            data-slot="status-pulse-text"
            data-tint=tint.then_some("")
            style=format!("--status-pulse-text-color:{color}")
        >
            <style>{STYLE}</style>
            <span aria-hidden="true" data-slot="status-pulse-text-dot"></span>
            {text}
        </span>
    }
}
