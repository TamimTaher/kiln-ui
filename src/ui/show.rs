//! Children while a condition holds, a fallback while it doesn't, with no
//! `if` in the markup. A thin, named wrapper over Leptos's own `Show`.

use leptos::prelude::*;

#[component]
pub fn Show(
    /// Shows the children while true, the fallback while false.
    #[prop(into)]
    when: Signal<bool>,
    /// What shows while `when` is false.
    #[prop(optional, into)]
    fallback: ViewFn,
    children: ChildrenFn,
) -> impl IntoView {
    view! { <leptos::prelude::Show when=move || when.get() fallback=fallback>{children()}</leptos::prelude::Show> }
}
