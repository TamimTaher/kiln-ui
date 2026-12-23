//! A small ring that turns while something finishes, in the color of the
//! text around it.

use super::class::merge;
use leptos::prelude::*;

/// A 16 pixel turning ring, a `role="status"` named Loading. Pass a `label`
/// that says what is loading, or `decorative` when the words beside it
/// already say so. It holds still when reduced motion is asked for.
#[component]
pub fn Spinner(
    #[prop(into, default = "Loading".to_string())] label: String,
    /// Hides it from screen readers, for a spinner beside words that
    /// already say what is happening.
    #[prop(optional)]
    decorative: bool,
    #[prop(optional, into)] class: String,
) -> impl IntoView {
    view! {
        <svg
            viewBox="0 0 24 24"
            fill="none"
            stroke="currentColor"
            stroke-width="2"
            stroke-linecap="round"
            stroke-linejoin="round"
            role=(!decorative).then_some("status")
            aria-label=(!decorative).then_some(label)
            aria-hidden=decorative.then_some("true")
            data-slot="spinner"
            class=merge("size-4 shrink-0 animate-spin motion-reduce:animate-none", &class)
        >
            <path d="M21 12a9 9 0 1 1-6.219-8.56" />
        </svg>
    }
}
