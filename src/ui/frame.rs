//! A tinted shell around one section of a page: a header, one or more
//! bordered panels on the page background, and an optional footer.

use super::class::merge;
use leptos::prelude::*;

/// A `section`, so the `header` and `footer` inside belong to the frame
/// instead of becoming the page's banner and contentinfo landmarks. A panel
/// that follows another gets a 4px gap.
#[component]
pub fn Frame(#[prop(optional, into)] class: String, children: Children) -> impl IntoView {
    view! {
        <section
            data-slot="frame"
            class=merge("relative flex flex-col rounded-[18px] bg-muted/72 p-1 *:[[data-slot=frame-panel]+[data-slot=frame-panel]]:mt-1", &class)
        >
            {children()}
        </section>
    }
}

/// A bordered surface on the page background.
#[component]
pub fn FramePanel(#[prop(optional, into)] class: String, children: Children) -> impl IntoView {
    view! {
        <div data-slot="frame-panel" class=merge("relative rounded-[14px] border bg-background p-5 shadow-xs/5", &class)>
            {children()}
        </div>
    }
}

#[component]
pub fn FrameHeader(#[prop(optional, into)] class: String, children: Children) -> impl IntoView {
    view! { <header data-slot="frame-panel-header" class=merge("flex flex-col px-5 py-4", &class)>{children()}</header> }
}

/// An `h2`, which puts the frame in the page's heading outline.
#[component]
pub fn FrameTitle(#[prop(optional, into)] class: String, children: Children) -> impl IntoView {
    view! { <h2 data-slot="frame-panel-title" class=merge("text-sm font-semibold", &class)>{children()}</h2> }
}

#[component]
pub fn FrameDescription(#[prop(optional, into)] class: String, children: Children) -> impl IntoView {
    view! { <div data-slot="frame-panel-description" class=merge("text-sm text-muted-foreground", &class)>{children()}</div> }
}

#[component]
pub fn FrameFooter(#[prop(optional, into)] class: String, children: Children) -> impl IntoView {
    view! { <footer data-slot="frame-panel-footer" class=merge("px-5 py-4", &class)>{children()}</footer> }
}
