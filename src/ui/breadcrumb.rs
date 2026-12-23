//! A trail of links from the home page down to the current page.

use super::class::merge;
use super::icon::Icon;
use leptos::prelude::*;

const CHEVRON_RIGHT: &str = "M9 18l6-6-6-6";
const ELLIPSIS: &str = "M5 11a1 1 0 1 0 0 2a1 1 0 0 0 0-2zM12 11a1 1 0 1 0 0 2a1 1 0 0 0 0-2zM19 11a1 1 0 1 0 0 2a1 1 0 0 0 0-2z";

/// The `nav` landmark, named breadcrumb. Pass a translated `label` on a page
/// in another language.
#[component]
pub fn Breadcrumb(
    #[prop(into, default = "breadcrumb".to_string())] label: String,
    #[prop(optional, into)] class: String,
    children: Children,
) -> impl IntoView {
    view! { <nav aria-label=label data-slot="breadcrumb" class=class>{children()}</nav> }
}

/// The ordered list of levels.
#[component]
pub fn BreadcrumbList(#[prop(optional, into)] class: String, children: Children) -> impl IntoView {
    view! {
        <ol
            data-slot="breadcrumb-list"
            class=merge("flex flex-wrap items-center gap-1.5 text-sm wrap-break-word text-muted-foreground", &class)
        >
            {children()}
        </ol>
    }
}

/// One level.
#[component]
pub fn BreadcrumbItem(#[prop(optional, into)] class: String, children: Children) -> impl IntoView {
    view! { <li data-slot="breadcrumb-item" class=merge("inline-flex items-center gap-1", &class)>{children()}</li> }
}

/// A link up to a parent. The router picks up its click, so it changes page
/// without a reload.
#[component]
pub fn BreadcrumbLink(#[prop(into)] href: String, #[prop(optional, into)] class: String, children: Children) -> impl IntoView {
    view! {
        <a href=href data-slot="breadcrumb-link" class=merge("transition-colors hover:text-foreground", &class)>
            {children()}
        </a>
    }
}

/// The current page: text, out of the tab order, marked `aria-current`.
#[component]
pub fn BreadcrumbPage(#[prop(optional, into)] class: String, children: Children) -> impl IntoView {
    view! {
        <span
            role="link"
            aria-current="page"
            aria-disabled="true"
            data-slot="breadcrumb-page"
            class=merge("font-normal text-foreground", &class)
        >
            {children()}
        </span>
    }
}

/// The mark between levels, hidden from screen readers. A chevron unless you
/// give it another.
#[component]
pub fn BreadcrumbSeparator(#[prop(optional, into)] class: String, #[prop(optional)] children: Option<Children>) -> impl IntoView {
    view! {
        <li role="presentation" aria-hidden="true" data-slot="breadcrumb-separator" class=merge("flex [&>svg]:size-3.5 rtl:[&>svg]:rotate-180", &class)>
            {match children {
                Some(children) => children(),
                None => view! { <Icon d=CHEVRON_RIGHT /> }.into_any(),
            }}
        </li>
    }
}

/// Stands in for levels that don't fit. A mark, not a control.
#[component]
pub fn BreadcrumbEllipsis(#[prop(optional, into)] class: String) -> impl IntoView {
    view! {
        <span role="presentation" aria-hidden="true" data-slot="breadcrumb-ellipsis" class=merge("flex size-5 items-center justify-center [&>svg]:size-4", &class)>
            <Icon d=ELLIPSIS />
            <span class="sr-only">"More"</span>
        </span>
    }
}
