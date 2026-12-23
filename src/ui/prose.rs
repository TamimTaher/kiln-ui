//! A wrapper that typesets the plain markup inside it, such as Markdown
//! rendered to HTML. The rules live in `prose.css` and key on elements
//! under the `typeset` class, so nothing inside needs a class.

use super::class::merge;
use leptos::prelude::*;

/// Renders a div with `typeset typeset-docs`, capped at a readable 37em.
/// For an `article`, put the classes on one yourself:
/// `<article class="typeset typeset-docs">`.
#[component]
pub fn Prose(#[prop(optional, into)] class: String, children: Children) -> impl IntoView {
    view! {
        <div class=merge("typeset typeset-docs mx-auto max-w-[37em]", &class) data-slot="prose">
            {children()}
        </div>
    }
}
