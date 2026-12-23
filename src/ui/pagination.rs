//! Page links: previous, next, the numbered pages and an ellipsis for gaps.

use super::button::{Button, Size, Variant};
use super::class::merge;
use super::icon::Icon;
use super::dialog::scoped;
use super::motion_highlight::{observe_motion_surface, SELECTION_SURFACE};
use leptos::prelude::*;

const CHEVRON_LEFT: &str = "M15 18l-6-6 6-6";
const CHEVRON_RIGHT: &str = "M9 18l6-6-6-6";
const ELLIPSIS: &str = "M5 11a1 1 0 1 0 0 2a1 1 0 0 0 0-2zM12 11a1 1 0 1 0 0 2a1 1 0 0 0 0-2zM19 11a1 1 0 1 0 0 2a1 1 0 0 0 0-2z";

/// The `nav` landmark, named pagination, centered in its row.
#[component]
pub fn Pagination(
    #[prop(into, default = "pagination".to_string())] label: String,
    #[prop(optional, into)] class: String,
    children: Children,
) -> impl IntoView {
    view! {
        <nav aria-label=label data-slot="pagination" class=merge("mx-auto flex w-full justify-center", &class)>
            {children()}
        </nav>
    }
}

/// The list of pages. Wraps when the available width is narrow.
#[component]
pub fn PaginationContent(
    /// Moves one outline to whichever link is marked current.
    #[prop(optional)] animated: bool,
    #[prop(optional, into)] class: String,
    children: Children,
) -> impl IntoView {
    let node = NodeRef::<leptos::html::Ul>::new();
    if animated {
        Effect::new(move |_| {
            if let Some(root) = node.get() {
                observe_motion_surface(root.into(), "[data-slot=pagination-link][data-active]", "data-active");
            }
        });
    }
    let base = if animated { "relative isolate flex flex-wrap items-center justify-center gap-0.5" } else { "flex flex-wrap items-center justify-center gap-0.5" };
    view! {
        <ul data-slot="pagination-content" node_ref=node class=merge(base, &class)>
            {animated.then(|| view! {
                <li aria-hidden="true" role="presentation" data-slot="selection-surface" class=format!("{SELECTION_SURFACE} border border-input bg-background dark:bg-input/30") />
            })}
            {scoped(move || provide_context(PaginationMotion(animated)), children)}
        </ul>
    }
}

#[derive(Clone, Copy)]
struct PaginationMotion(bool);

/// One entry in the row.
#[component]
pub fn PaginationItem(children: Children) -> impl IntoView {
    view! { <li data-slot="pagination-item">{children()}</li> }
}

/// A page's link, a square ghost button. `active` outlines it and marks it
/// `aria-current`.
#[component]
pub fn PaginationLink(
    #[prop(into)] href: String,
    #[prop(optional, into)] active: MaybeProp<bool>,
    #[prop(default = Size::Icon)] size: Size,
    #[prop(optional, into)] class: String,
    children: Children,
) -> impl IntoView {
    let animated = use_context::<PaginationMotion>().is_some_and(|motion| motion.0);
    let selected = move || active.get().unwrap_or(false);
    let class = if animated { class } else {
        merge("data-active:border-border data-active:bg-background data-active:hover:bg-muted focus-visible:data-active:border-ring dark:data-active:border-input dark:data-active:bg-input/30 dark:data-active:hover:bg-input/50 dark:focus-visible:data-active:border-ring", &class)
    };
    view! {
        <Button
            href=href
            size=size
            variant=Variant::Ghost
            class=class
            attr:data-slot="pagination-link"
            attr:data-active=move || selected().then_some("true")
            attr:aria-current=move || selected().then_some("page")
        >
            {children()}
        </Button>
    }
}

/// The link back, named Go to previous page. The text is hidden below `sm`
/// unless `icon_only` hides it at every width.
#[component]
pub fn PaginationPrevious(
    #[prop(into)] href: String,
    #[prop(into, default = "Previous".to_string())] text: String,
    #[prop(into, default = "Go to previous page".to_string())] label: String,
    #[prop(optional)] icon_only: bool,
) -> impl IntoView {
    view! {
        <PaginationLink href=href size=if icon_only { Size::Icon } else { Size::Md }
            class=if icon_only { "" } else { "sm:ps-1.5!" } attr:aria-label=label>
            <span class="flex rtl:rotate-180"><Icon d=CHEVRON_LEFT /></span>
            {(!icon_only).then(|| view! { <span class="hidden sm:block">{text}</span> })}
        </PaginationLink>
    }
}

/// The link on, named Go to next page. The text is hidden below `sm`
/// unless `icon_only` hides it at every width.
#[component]
pub fn PaginationNext(
    #[prop(into)] href: String,
    #[prop(into, default = "Next".to_string())] text: String,
    #[prop(into, default = "Go to next page".to_string())] label: String,
    #[prop(optional)] icon_only: bool,
) -> impl IntoView {
    view! {
        <PaginationLink href=href size=if icon_only { Size::Icon } else { Size::Md }
            class=if icon_only { "" } else { "sm:pe-1.5!" } attr:aria-label=label>
            {(!icon_only).then(|| view! { <span class="hidden sm:block">{text}</span> })}
            <span class="flex rtl:rotate-180"><Icon d=CHEVRON_RIGHT /></span>
        </PaginationLink>
    }
}

/// A gap in the run of pages, hidden from screen readers.
#[component]
pub fn PaginationEllipsis(#[prop(optional, into)] class: String) -> impl IntoView {
    view! {
        <span aria-hidden="true" data-slot="pagination-ellipsis" class=merge("flex size-8 items-center justify-center [&_svg]:size-4", &class)>
            <Icon d=ELLIPSIS />
            <span class="sr-only">"More pages"</span>
        </span>
    }
}
