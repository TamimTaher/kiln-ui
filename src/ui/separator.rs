//! A one-pixel line in the border color that splits content into parts.

use super::class::merge;
use leptos::prelude::*;

#[derive(Clone, Copy, Default, PartialEq)]
pub enum SeparatorOrientation {
    /// Across its container.
    #[default]
    Horizontal,
    /// Upright between items in a row.
    Vertical,
}

/// A `role="separator"` line. Add `attr:aria-hidden="true"` when it's only
/// decoration, such as between a title and its own subtitle.
#[component]
pub fn Separator(#[prop(optional)] orientation: SeparatorOrientation, #[prop(optional, into)] class: String) -> impl IntoView {
    let (name, shape) = match orientation {
        SeparatorOrientation::Horizontal => ("horizontal", "h-px w-full"),
        SeparatorOrientation::Vertical => ("vertical", "h-full w-px self-stretch"),
    };
    view! {
        <div
            role="separator"
            aria-orientation=name
            data-orientation=name
            data-slot="separator"
            class=merge(&format!("shrink-0 bg-border {shape}"), &class)
        ></div>
    }
}
