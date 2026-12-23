//! A paragraph whose words go from faint to full as it scrolls up the
//! screen. A scroll listener works out how far the paragraph's top has
//! travelled between two heights and writes that, 0 to 1, as a CSS
//! variable; each word's opacity is worked out from it and the word's
//! place, a few words fading at a time. With reduced motion the text is
//! at full strength.

use super::text_fx::{counts, words};
use leptos::ev;
use leptos::html::Span;
use leptos::prelude::*;

const STYLE: &str = "[data-slot=text-reveal] [data-word]{opacity:clamp(var(--text-reveal-dim,.18),calc((var(--text-reveal-progress,0) * (var(--n) + 3) - var(--i)) / 3),1)}\
@media (prefers-reduced-motion:reduce){[data-slot=text-reveal] [data-word]{opacity:1}}";

/// How far the reveal has run, 0 to 1, for a paragraph whose top is `top`
/// pixels down a screen `viewport` tall: 0 until the top passes `start`,
/// 1 once it reaches `end` (both fractions of the screen from its top).
pub fn progress(top: f64, viewport: f64, start: f64, end: f64) -> f64 {
    let span = ((start - end) * viewport).max(1.0);
    ((start * viewport - top) / span).clamp(0.0, 1.0)
}

#[component]
pub fn TextReveal(
    /// The text.
    #[prop(into)]
    text: String,
    /// Where on the screen the reveal begins, as a fraction of its height from the top.
    #[prop(default = 0.85)]
    start: f64,
    /// Where it is complete.
    #[prop(default = 0.35)]
    end: f64,
    /// The opacity of words not yet revealed.
    #[prop(default = 0.18)]
    dim: f64,
    #[prop(optional, into)] class: String,
) -> impl IntoView {
    let root = NodeRef::<Span>::new();
    let measure = move || {
        let Some(root) = root.get_untracked() else { return };
        let viewport = window().inner_height().ok().and_then(|height| height.as_f64()).unwrap_or(1.0);
        let done = progress(root.get_bounding_client_rect().top(), viewport, start, end);
        let _ = web_sys::HtmlElement::style(&root).set_property("--text-reveal-progress", &format!("{done:.3}"));
    };
    let scroll = window_event_listener(ev::scroll, move |_| measure());
    let resize = window_event_listener(ev::resize, move |_| measure());
    on_cleanup(move || {
        scroll.remove();
        resize.remove();
    });
    Effect::new(move |_| {
        root.track();
        measure();
    });
    view! {
        <span class=class data-slot="text-reveal" node_ref=root style=format!("--n:{};--text-reveal-dim:{dim}", counts(&text).0)>
            <style>{STYLE}</style>
            {words(&text, "")}
        </span>
    }
}

#[cfg(test)]
mod tests {
    use super::progress;

    #[test]
    fn the_reveal_runs_between_the_two_heights() {
        // A screen 1000 tall: begins at 850, done at 350.
        assert_eq!(progress(900.0, 1000.0, 0.85, 0.35), 0.0);
        assert_eq!(progress(600.0, 1000.0, 0.85, 0.35), 0.5);
        assert_eq!(progress(100.0, 1000.0, 0.85, 0.35), 1.0);
    }
}
