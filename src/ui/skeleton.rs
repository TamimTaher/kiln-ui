//! A muted, pulsing block shaped like content on its way, so the layout
//! holds still while data loads.

use super::class::merge;
use leptos::prelude::*;

/// A placeholder block. Size it with classes like the content it stands in
/// for. It says nothing to a screen reader, so mark the loading region
/// `aria-busy` and give it a status line.
#[component]
pub fn Skeleton(#[prop(optional, into)] class: String) -> impl IntoView {
    view! { <div data-slot="skeleton" class=merge("animate-pulse rounded-lg bg-muted motion-reduce:animate-none", &class)></div> }
}
