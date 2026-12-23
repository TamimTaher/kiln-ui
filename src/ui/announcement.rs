//! A one-line pill of product news above a hero, usually with a Badge
//! naming the kind of news.

use super::class::merge;
use leptos::prelude::*;

const PILL: &str = "group/announcement relative inline-flex min-w-0 max-w-full items-center gap-2 rounded-2xl border border-input bg-input/4 py-0.5 ps-3 pe-3 outline-none transition-colors focus-visible:border-primary focus-visible:ring-[3px] focus-visible:ring-ring/32 has-data-[slot=badge]:ps-0.5 [&_svg]:size-3.5 [&_svg]:shrink-0 [&>svg]:text-muted-foreground **:data-[slot=badge]:h-6.5 **:data-[slot=badge]:rounded-[14px] **:data-[slot=badge]:px-2 sm:**:data-[slot=badge]:text-xs";

/// The pill: a polite live region (`role="status"`), or a link with `href`.
/// Pass `role="alert"` for news that has to interrupt.
#[component]
pub fn Announcement(
    #[prop(optional, into)] href: Option<String>,
    #[prop(into, default = "status".to_string())] role: String,
    #[prop(optional, into)] class: String,
    children: Children,
) -> impl IntoView {
    match href {
        Some(href) => view! {
            <a
                href=href
                data-slot="announcement"
                class=merge(
                    &format!("{PILL} cursor-pointer hover:bg-input/12 pointer-coarse:after:absolute pointer-coarse:after:size-full pointer-coarse:after:min-h-11 pointer-coarse:after:min-w-11"),
                    &class,
                )
            >
                {children()}
            </a>
        }
        .into_any(),
        None => view! { <div role=role data-slot="announcement" class=merge(PILL, &class)>{children()}</div> }.into_any(),
    }
}

/// The line of news. Long text ends in an ellipsis; beside an icon, give
/// the text a `truncate` span of its own.
#[component]
pub fn AnnouncementTitle(#[prop(optional, into)] class: String, children: Children) -> impl IntoView {
    view! {
        <span
            data-slot="announcement-title"
            class=merge("inline-flex min-w-0 flex-1 select-none items-center gap-1 truncate text-sm font-medium [&:not(:has(>*))]:block", &class)
        >
            {children()}
        </span>
    }
}
