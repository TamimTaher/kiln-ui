//! Renders its children only once it has mounted in the browser, with a
//! fallback until then. In a server-rendered app that keeps browser-only
//! code (window, local storage, the user's clock) off the server; in this
//! client-only build it shows the fallback for one frame.

use leptos::prelude::*;

#[component]
pub fn ClientOnly(
    /// What renders until it has mounted.
    #[prop(optional, into)]
    fallback: ViewFn,
    /// What renders once it has mounted, built only then.
    children: ChildrenFn,
) -> impl IntoView {
    let ready = RwSignal::new(false);
    // Effects run after mount, never on the server.
    Effect::new(move |_| ready.set(true));
    view! { <Show when=move || ready.get() fallback=fallback.clone()>{children()}</Show> }
}
