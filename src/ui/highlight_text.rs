//! Text marked with a highlighter that draws across it: a background the
//! `highlight-text` keyframes grow from nothing to the text's full width,
//! from where the text starts reading (the right, for Arabic or Hebrew).
//! Each line of wrapped text gets its own rounded mark. With reduced motion
//! the mark is simply there.

use super::text_fx::{in_view, motion_visible, Trigger};
use leptos::html::Span;
use leptos::prelude::*;

const STYLE: &str = "@keyframes highlight-text{from{background-size:0% 100%}}";
const DRAW: &str = "animate-[highlight-text_var(--highlight-text-duration,1000ms)_cubic-bezier(0.45,0,0.2,1)_var(--highlight-text-delay,0ms)_both]";

/// The marker by default: the theme's primary color, light.
const MARKER: &str = "color-mix(in oklab, var(--primary) 25%, transparent)";

#[component]
pub fn HighlightText(
    /// The text.
    #[prop(into)]
    text: String,
    /// The marker's color, any CSS color; keep it light enough for the text to read on it.
    #[prop(optional, into)]
    highlight_color: Option<String>,
    /// How long the marker takes to cross the text, in milliseconds (1000).
    #[prop(optional, into)]
    duration: Option<u32>,
    /// The wait before the marker starts, in milliseconds (0).
    #[prop(optional, into)]
    delay: Option<u32>,
    /// When it draws: on mount, or once it scrolls into view.
    #[prop(default = Trigger::Mount)]
    trigger: Trigger,
    /// Draws again whenever the phrase reenters the visible viewport.
    #[prop(optional)] replay_on_view: bool,
    #[prop(optional, into)] class: String,
) -> impl IntoView {
    let root = NodeRef::<Span>::new();
    let seen: Signal<bool> = if replay_on_view { motion_visible(root) } else { in_view(root, trigger == Trigger::Mount).into() };
    let replay = if replay_on_view { "motion-safe:group-data-[view=out]/highlight-text:animate-none motion-safe:group-data-[view=out]/highlight-text:bg-size-[0%_100%]" } else { "" };
    let vars = format!(
        "--highlight-text-color:{}{}{}",
        highlight_color.as_deref().unwrap_or(MARKER),
        delay.map(|d| format!(";--highlight-text-delay:{d}ms")).unwrap_or_default(),
        duration.map(|d| format!(";--highlight-text-duration:{d}ms")).unwrap_or_default(),
    );
    view! {
        <span class=format!("group/highlight-text {class}") data-slot="highlight-text" data-view=move || if seen.get() { "in" } else { "out" } node_ref=root>
            <style>{STYLE}</style>
            <span
                class=format!("-mx-[0.12em] {DRAW} {replay} whitespace-pre-line rounded-[0.2em] bg-[linear-gradient(var(--highlight-text-color),var(--highlight-text-color))] bg-left bg-size-[100%_100%] box-decoration-clone bg-no-repeat px-[0.12em] motion-reduce:animate-none forced-colors:bg-none group-data-[view=out]/highlight-text:[animation-play-state:paused] [&:dir(rtl)]:bg-right")
                data-slot="highlight-text-mark"
                dir="auto"
                style=vars
            >
                {text}
            </span>
        </span>
    }
}
