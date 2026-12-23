//! A small rounded label of a word or two: a status, a count or a category.

use super::class::merge;
use leptos::prelude::*;

#[allow(dead_code)] // A library enum: an app is not expected to use every variant.
#[derive(Clone, Copy, Default, PartialEq)]
pub enum BadgeVariant {
    #[default]
    Default,
    Secondary,
    Destructive,
    Outline,
    Ghost,
    Link,
    Info,
    Success,
    Warning,
}

#[allow(dead_code)] // A library enum: an app is not expected to use every size.
#[derive(Clone, Copy, Default, PartialEq)]
pub enum BadgeSize {
    Sm,
    #[default]
    Md,
    Lg,
}

/// The classes of a badge, for an element of your own that should look like
/// one.
pub fn badge_class(variant: BadgeVariant, size: BadgeSize, pill: bool) -> String {
    let look = match variant {
        BadgeVariant::Default => "border-transparent bg-primary text-primary-foreground [a&]:hover:bg-primary/80",
        BadgeVariant::Secondary => "border-transparent bg-secondary text-secondary-foreground [a&]:hover:bg-secondary/80",
        BadgeVariant::Destructive => "border-transparent bg-destructive/10 text-destructive dark:bg-destructive/20 [a&]:hover:bg-destructive/20",
        BadgeVariant::Outline => "border-border text-foreground [a&]:hover:bg-muted [a&]:hover:text-muted-foreground",
        BadgeVariant::Ghost => "border-transparent hover:bg-muted hover:text-muted-foreground dark:hover:bg-muted/50",
        BadgeVariant::Link => "border-transparent text-primary underline-offset-4 hover:underline",
        BadgeVariant::Info => "border-info/20 bg-info/10 text-info-foreground [a&]:hover:bg-info/20",
        BadgeVariant::Success => "border-success/20 bg-success/10 text-success-foreground [a&]:hover:bg-success/20",
        BadgeVariant::Warning => "border-warning/20 bg-warning/10 text-warning-foreground [a&]:hover:bg-warning/20",
    };
    let size = match size {
        BadgeSize::Sm => "h-5 min-w-5 px-1",
        BadgeSize::Md => "",
        BadgeSize::Lg => "h-6.5 min-w-6.5 px-2 text-sm",
    };
    // Each variant sets its own border color: a order-transparent here
    // would outrank theirs.
    format!(
        "group/badge inline-flex h-5 w-fit shrink-0 items-center justify-center gap-1 overflow-hidden whitespace-nowrap rounded-[26px] border px-2 py-0.5 text-xs font-medium transition-all focus-visible:border-ring focus-visible:ring-[3px] focus-visible:ring-ring/50 has-data-[icon=inline-end]:pe-1.5 has-data-[icon=inline-start]:ps-1.5 [&_svg]:pointer-events-none [&_svg]:size-3! {look} {size} {}",
        if pill { "rounded-full" } else { "" }
    )
}

/// A badge: a span, or a link with `href`. Wrap an icon in a span with
/// `data-icon="inline-start"` or `"inline-end"` to trim that side's padding.
#[component]
pub fn Badge(
    #[prop(optional)] variant: BadgeVariant,
    #[prop(optional)] size: BadgeSize,
    #[prop(optional)] pill: bool,
    #[prop(optional, into)] href: Option<String>,
    #[prop(optional, into)] class: String,
    children: Children,
) -> impl IntoView {
    let class = merge(&badge_class(variant, size, pill), &class);
    match href {
        Some(href) => view! { <a href=href data-slot="badge" class=class>{children()}</a> }.into_any(),
        None => view! { <span data-slot="badge" class=class>{children()}</span> }.into_any(),
    }
}
