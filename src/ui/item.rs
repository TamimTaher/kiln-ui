//! One row of a list: media at the start, a title with a line of
//! description, and actions at the end.

use super::class::merge;
use leptos::either::Either;
use leptos::prelude::*;

#[derive(Clone, Copy, Default, PartialEq)]
pub enum ItemVariant {
    #[default]
    Default,
    Outline,
    Muted,
}

#[derive(Clone, Copy, Default, PartialEq)]
pub enum ItemSize {
    #[default]
    Default,
    Sm,
    Xs,
}

#[derive(Clone, Copy, Default, PartialEq)]
pub enum ItemMediaVariant {
    #[default]
    Default,
    /// Sizes a bare icon.
    Icon,
    /// A square crop that shrinks with the item's size.
    Image,
}

/// Whether a part sits straight in an `ItemGroup`, whose list needs list items.
#[derive(Clone, Copy)]
struct InGroup(bool);

/// A list of items, with an even gap that tightens for smaller sizes.
#[component]
pub fn ItemGroup(#[prop(optional, into)] class: String, children: Children) -> impl IntoView {
    provide_context(InGroup(true));
    view! {
        <div
            role="list"
            data-slot="item-group"
            class=merge("group/item-group flex w-full flex-col gap-4 has-data-[size=sm]:gap-2.5 has-data-[size=xs]:gap-2", &class)
        >
            {children()}
        </div>
    }
}

/// The row. With `href` it's a link from edge to edge, which keeps its own
/// role, so wrap it in a `role="listitem"` div inside a group.
#[component]
pub fn Item(
    #[prop(optional)] variant: ItemVariant,
    #[prop(optional)] size: ItemSize,
    #[prop(optional, into)] href: Option<String>,
    #[prop(optional, into)] class: String,
    children: Children,
) -> impl IntoView {
    let in_group = use_context::<InGroup>().is_some_and(|g| g.0);
    // What a row holds isn't in the group's list, such as a menu opened from it.
    provide_context(InGroup(false));
    let (size_name, size_class) = match size {
        ItemSize::Default => ("default", "gap-2.5 px-3 py-2.5"),
        ItemSize::Sm => ("sm", "gap-2.5 px-3 py-2.5"),
        ItemSize::Xs => ("xs", "gap-2 px-2.5 py-2 in-data-[slot=dropdown-menu-content]:p-0"),
    };
    let (variant_name, variant_class) = match variant {
        ItemVariant::Default => ("default", "border-transparent"),
        ItemVariant::Outline => ("outline", "border-border"),
        ItemVariant::Muted => ("muted", "border-transparent bg-muted/50"),
    };
    let class = merge(
        &format!("group/item flex w-full flex-wrap items-center rounded-[var(--radius)] border text-sm outline-none transition-colors duration-100 focus-visible:border-ring focus-visible:ring-[3px] focus-visible:ring-ring/50 [a]:transition-colors [a]:hover:bg-muted {size_class} {variant_class}"),
        &class,
    );
    match href {
        Some(href) => Either::Left(view! {
            <a href=href data-slot="item" data-size=size_name data-variant=variant_name class=class>{children()}</a>
        }),
        None => Either::Right(view! {
            <div role=in_group.then_some("listitem") data-slot="item" data-size=size_name data-variant=variant_name class=class>
                {children()}
            </div>
        }),
    }
}

/// An icon, avatar or thumbnail at the start. Beside a description it moves
/// to the top of the row.
#[component]
pub fn ItemMedia(#[prop(optional)] variant: ItemMediaVariant, #[prop(optional, into)] class: String, children: Children) -> impl IntoView {
    let (name, look) = match variant {
        ItemMediaVariant::Default => ("default", "bg-transparent"),
        ItemMediaVariant::Icon => ("icon", "[&_svg:not([class*='size-'])]:size-4"),
        ItemMediaVariant::Image => (
            "image",
            "size-10 overflow-hidden rounded-[calc(var(--radius)-4px)] group-data-[size=sm]/item:size-8 group-data-[size=xs]/item:size-6 [&_img]:size-full [&_img]:object-cover",
        ),
    };
    view! {
        <div
            data-slot="item-media"
            data-variant=name
            class=merge(
                &format!("flex shrink-0 items-center justify-center gap-2 group-has-data-[slot=item-description]/item:translate-y-0.5 group-has-data-[slot=item-description]/item:self-start [&_svg]:pointer-events-none {look}"),
                &class,
            )
        >
            {children()}
        </div>
    }
}

/// The title and description. A second one keeps to the end of the row.
#[component]
pub fn ItemContent(#[prop(optional, into)] class: String, children: Children) -> impl IntoView {
    view! {
        <div data-slot="item-content" class=merge("flex flex-1 flex-col gap-1 group-data-[size=xs]/item:gap-0 [&+[data-slot=item-content]]:flex-none", &class)>
            {children()}
        </div>
    }
}

#[component]
pub fn ItemTitle(#[prop(optional, into)] class: String, children: Children) -> impl IntoView {
    view! {
        <div data-slot="item-title" class=merge("line-clamp-1 flex w-fit items-center gap-2 text-sm font-medium leading-snug underline-offset-4", &class)>
            {children()}
        </div>
    }
}

#[component]
pub fn ItemDescription(#[prop(optional, into)] class: String, children: Children) -> impl IntoView {
    view! {
        <p
            data-slot="item-description"
            class=merge("line-clamp-2 text-start text-sm font-normal leading-normal text-muted-foreground group-data-[size=xs]/item:text-xs [&>a:hover]:text-primary [&>a]:underline [&>a]:underline-offset-4", &class)
        >
            {children()}
        </p>
    }
}

/// Buttons or a chevron at the end. Give an icon-only button an `aria-label`.
#[component]
pub fn ItemActions(#[prop(optional, into)] class: String, children: Children) -> impl IntoView {
    view! { <div data-slot="item-actions" class=merge("flex items-center gap-2", &class)>{children()}</div> }
}

/// A full-width band above the media and content, such as a cover image.
#[component]
pub fn ItemHeader(#[prop(optional, into)] class: String, children: Children) -> impl IntoView {
    view! { <div data-slot="item-header" class=merge("flex basis-full items-center justify-between gap-2", &class)>{children()}</div> }
}


