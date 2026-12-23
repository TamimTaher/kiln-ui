//! What takes the place of a list, a table or a page with nothing in it: an
//! icon, a title, a line on why it's empty, and the action that fills it.

use super::class::merge;
use leptos::prelude::*;

/// `Icon` puts an icon on a small muted tile. `Default` is a bare slot, for
/// an avatar or anything bigger.
#[derive(Clone, Copy, Default, PartialEq)]
pub enum EmptyMediaVariant {
    #[default]
    Default,
    Icon,
}

/// The centered column. Add `border border-dashed` for a slot people fill,
/// or a faint fill for a whole pane.
#[component]
pub fn Empty(#[prop(optional, into)] class: String, children: Children) -> impl IntoView {
    view! {
        <div
            data-slot="empty"
            class=merge("flex w-full min-w-0 max-w-full flex-1 flex-col items-center justify-center gap-4 rounded-[14px] border-dashed p-[min(1.5rem,7%)] text-center", &class)
        >
            {children()}
        </div>
    }
}

#[component]
pub fn EmptyHeader(#[prop(optional, into)] class: String, children: Children) -> impl IntoView {
    view! { <div data-slot="empty-header" class=merge("flex w-full min-w-0 max-w-sm flex-col items-center gap-2", &class)>{children()}</div> }
}

/// Mark the icon in it `aria-hidden`, since the title says the same.
#[component]
pub fn EmptyMedia(#[prop(optional)] variant: EmptyMediaVariant, #[prop(optional, into)] class: String, children: Children) -> impl IntoView {
    let (name, look) = match variant {
        EmptyMediaVariant::Default => ("default", "bg-transparent"),
        EmptyMediaVariant::Icon => ("icon", "flex size-8 shrink-0 items-center justify-center rounded-[10px] bg-muted text-foreground [&_svg:not([class*='size-'])]:size-4"),
    };
    view! {
        <div
            data-slot="empty-icon"
            data-variant=name
            class=merge(&format!("mb-2 flex max-w-full shrink-0 items-center justify-center [&_svg]:pointer-events-none [&_svg]:shrink-0 {look}"), &class)
        >
            {children()}
        </div>
    }
}

/// Not a heading. Put a heading of the right level inside it where the empty
/// state stands in for a section.
#[component]
pub fn EmptyTitle(#[prop(optional, into)] class: String, children: Children) -> impl IntoView {
    view! { <div data-slot="empty-title" class=merge("min-w-0 max-w-full wrap-break-word text-balance text-sm font-medium tracking-tight", &class)>{children()}</div> }
}

#[component]
pub fn EmptyDescription(#[prop(optional, into)] class: String, children: Children) -> impl IntoView {
    view! {
        <div
            data-slot="empty-description"
            class=merge("min-w-0 max-w-full wrap-break-word text-pretty text-sm/relaxed text-muted-foreground [&>a]:wrap-anywhere [&>a:hover]:text-primary [&>a]:underline [&>a]:underline-offset-4", &class)
        >
            {children()}
        </div>
    }
}

/// The next step: a button, a search field, or a link. A horizontal row
/// wraps when there isn't room for all of its actions.
#[component]
pub fn EmptyContent(#[prop(optional, into)] class: String, children: Children) -> impl IntoView {
    view! {
        <div data-slot="empty-content" class=merge("flex w-full min-w-0 max-w-sm flex-col flex-wrap items-center gap-2.5 text-sm", &class)>
            {children()}
        </div>
    }
}
