//! A surface for one subject: a title with a line under it, an action in
//! the corner, the body, and a footer for the buttons.
//!
//! Every inset and gap is `--card-spacing`, 16 pixels by default and 12 at
//! `CardSize::Sm`. Set it with a class on `Card`, such as
//! `[--card-spacing:--spacing(6)]`, and every part follows.

use super::class::merge;
use leptos::prelude::*;

#[derive(Clone, Copy, Default, PartialEq)]
pub enum CardSize {
    #[default]
    Default,
    Sm,
}

/// The surface. A leading image, picture or video sits flush with the top edge.
#[component]
pub fn Card(
    #[prop(optional)] size: CardSize,
    /// Reactive, so a demo can swap `--card-spacing` live.
    #[prop(optional, into)]
    class: MaybeProp<String>,
    children: Children,
) -> impl IntoView {
    const BASE: &str = "group/card flex max-w-full min-w-0 flex-col gap-(--card-spacing) overflow-hidden \
        rounded-[14px] bg-card py-(--card-spacing) text-sm ring-1 ring-foreground/10 \
        has-[>[data-slot=card-footer]]:pb-0 has-[>:is(img,picture,video):first-child]:pt-0 \
        [&>:is(img,picture,video):first-child]:rounded-t-[inherit] \
        [&>:is(img,picture,video):last-child]:rounded-b-[inherit]";
    view! {
        <div
            data-slot="card"
            data-size=if size == CardSize::Sm { "sm" } else { "default" }
            class=move || merge(BASE, &class.get().unwrap_or_default())
        >
            {children()}
        </div>
    }
}

/// The title and description, with a `CardAction` beside them when there is one.
#[component]
pub fn CardHeader(#[prop(optional, into)] class: String, children: Children) -> impl IntoView {
    // Below 13rem of usable header space, give the action its own row.
    const BASE: &str = "group/card-header @container/card-header grid auto-rows-min items-start gap-1 \
        rounded-t-[14px] px-(--card-spacing) [.border-b]:pb-(--card-spacing) \
        has-[>[data-slot=card-action]]:grid-cols-[minmax(0,1fr)_auto] \
        [&>:is([data-slot=card-title],[data-slot=card-description])]:col-start-1 \
        @max-[13rem]/card-header:[&>:is([data-slot=card-title],[data-slot=card-description],[data-slot=card-action])]:col-span-full \
        @min-[13rem]/card-header:[&>[data-slot=card-action]]:col-start-2 \
        @min-[13rem]/card-header:[&>[data-slot=card-action]]:row-start-1 \
        @min-[13rem]/card-header:[&>[data-slot=card-action]]:row-span-2";
    view! {
        <div
            data-slot="card-header"
            class=merge(BASE, &class)
        >
            {children()}
        </div>
    }
}

/// An `h2`. Pick another level with your own heading where the page needs it.
#[component]
pub fn CardTitle(#[prop(optional, into)] class: String, children: Children) -> impl IntoView {
    view! {
        <h2 data-slot="card-title" class=merge("min-w-0 wrap-anywhere font-medium leading-snug", &class)>
            {children()}
        </h2>
    }
}

#[component]
pub fn CardDescription(#[prop(optional, into)] class: String, children: Children) -> impl IntoView {
    view! { <div data-slot="card-description" class=merge("min-w-0 wrap-anywhere text-sm text-muted-foreground", &class)>{children()}</div> }
}

/// A button or badge at the header's inline end, below the text in narrow cards.
#[component]
pub fn CardAction(#[prop(optional, into)] class: String, children: Children) -> impl IntoView {
    view! {
        <div data-slot="card-action" class=merge("min-w-0 max-w-full self-start justify-self-end", &class)>
            {children()}
        </div>
    }
}

#[component]
pub fn CardContent(#[prop(optional, into)] class: String, children: Children) -> impl IntoView {
    view! { <div data-slot="card-content" class=merge("px-(--card-spacing)", &class)>{children()}</div> }
}

/// A muted strip along the bottom, for the card's buttons.
#[component]
pub fn CardFooter(#[prop(optional, into)] class: String, children: Children) -> impl IntoView {
    view! {
        <div
            data-slot="card-footer"
            class=merge("flex items-center rounded-b-[14px] border-t border-border bg-muted/50 p-(--card-spacing)", &class)
        >
            {children()}
        </div>
    }
}
