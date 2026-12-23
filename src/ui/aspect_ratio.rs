//! A box held at one shape, width over height, at whatever width the layout
//! gives it, so media loads without moving the page.

use super::class::merge;
use leptos::prelude::*;

/// Place an image or a video inside with `absolute inset-0 size-full`.
#[component]
pub fn AspectRatio(
    /// Width divided by height, such as `16.0 / 9.0`.
    #[prop(default = 1.0)]
    ratio: f64,
    #[prop(optional, into)] class: String,
    children: Children,
) -> impl IntoView {
    view! {
        <div data-slot="aspect-ratio" class=merge("relative aspect-(--ratio)", &class) style=format!("--ratio:{ratio}")>
            {children()}
        </div>
    }
}
