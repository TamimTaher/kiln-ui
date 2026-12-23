//! Examples of Item: one function each, between its markers.

use crate::site::Gallery;
use crate::icons::{Icon, BADGE_CHECK, CHEVRON_DOWN, CHEVRON_RIGHT, EXTERNAL_LINK, PLUS, SHIELD_ALERT};
use crate::ui::button::{Button, Size, Variant};
use crate::ui::dropdown_menu::{DropdownMenu, DropdownMenuContent, DropdownMenuGroup, DropdownMenuItem, DropdownMenuTrigger};
use crate::ui::item::{Item, ItemActions, ItemContent, ItemDescription, ItemGroup, ItemHeader, ItemMedia, ItemMediaVariant, ItemSize, ItemTitle, ItemVariant};
use crate::ui::separator::Separator;
use leptos::prelude::*;

pub const GALLERY: Gallery = Gallery {
    slug: "item",
    title: "Item",
    summary: "Rows that hold a title, a line of detail, and something at either end: an avatar, an icon, a picture, a button or a chevron.",
    examples: &[
        ("basic-item", "Basic Item", "Standard", "An outlined row with a title, a description and one button."),
        ("item-as-link", "Item as Link", "Interactive", "Two rows that are links: one within the site, with a chevron, and one that opens elsewhere, with the icon that says so."),
        ("item-group", "Item Group", "Layout", "Three people in one list with a line between them. Each has an avatar, a name, an email and a button to invite them."),
        ("item-in-dropdown", "Item in Dropdown", "Interactive", "A menu whose rows are items: each person's avatar, name and email."),
        ("item-sizes", "Item Sizes", "Layout", "The default size with a description and a button, above the small size as a one-line link."),
        ("item-with-avatar", "Item with Avatar", "Media", "A person's row: avatar, name, when they were last seen, and a round button to invite them."),
        ("item-with-header", "Item with Header", "Layout", "Three cards in a grid, each a picture over a name and a line about it."),
        ("item-with-icon-media", "Item with Icon Media", "Media", "An alert as a row: an icon in a tile, what happened, and a button to look into it."),
        ("item-with-image-media", "Item with Image Media", "Media", "Three songs as links, each with its cover, the album, the artist and how long it runs."),
        ("item-with-media-and-icon", "Item with Media and Icon", "Standard", "A small one-line link with an icon before the words and a chevron after them."),
    ],
    source: include_str!("item.rs"),
    render,
};

fn render(slug: &str) -> AnyView {
    match slug {
        "basic-item" => basic_item().into_any(),
        "item-as-link" => item_as_link().into_any(),
        "item-group" => item_group().into_any(),
        "item-in-dropdown" => item_in_dropdown().into_any(),
        "item-sizes" => item_sizes().into_any(),
        "item-with-avatar" => item_with_avatar().into_any(),
        "item-with-header" => item_with_header().into_any(),
        "item-with-icon-media" => item_with_icon_media().into_any(),
        "item-with-image-media" => item_with_image_media().into_any(),
        "item-with-media-and-icon" => item_with_media_and_icon().into_any(),
        _ => ().into_any(),
    }
}

const PEOPLE: [(&str, &str, &str); 3] = [
    ("shadcn", "shadcn@vercel.com", "https://github.com/shadcn.png"),
    ("maxleiter", "maxleiter@vercel.com", "https://github.com/maxleiter.png"),
    ("evilrabbit", "evilrabbit@vercel.com", "https://github.com/evilrabbit.png"),
];

// <basic-item>
fn basic_item() -> impl IntoView {
    view! {
        <Item variant=ItemVariant::Outline class="w-full max-w-md">
            <ItemContent>
                <ItemTitle>"Basic Item"</ItemTitle>
                <ItemDescription>"A simple item with title and description."</ItemDescription>
            </ItemContent>
            <ItemActions>
                <Button size=Size::Sm variant=Variant::Outline>"Action"</Button>
            </ItemActions>
        </Item>
    }
}
// </basic-item>

// <item-as-link>
fn item_as_link() -> impl IntoView {
    view! {
        <div class="flex w-full max-w-md flex-col gap-4">
            <Item href="#">
                <ItemContent>
                    <ItemTitle>"Visit our documentation"</ItemTitle>
                    <ItemDescription>"Learn how to get started with our components."</ItemDescription>
                </ItemContent>
                <ItemActions><span class="flex [&_svg]:size-4"><Icon d=CHEVRON_RIGHT /></span></ItemActions>
            </Item>
            <Item href="#" variant=ItemVariant::Outline attr:target="_blank" attr:rel="noopener noreferrer">
                <ItemContent>
                    <ItemTitle>"External resource"</ItemTitle>
                    <ItemDescription>"Opens in a new tab."</ItemDescription>
                </ItemContent>
                <ItemActions><span class="flex [&_svg]:size-4"><Icon d=EXTERNAL_LINK /></span></ItemActions>
            </Item>
        </div>
    }
}
// </item-as-link>

// <item-group>
fn item_group() -> impl IntoView {
    view! {
        <ItemGroup class="w-full max-w-sm">
            {PEOPLE
                .iter()
                .enumerate()
                .map(|(n, &(username, email, avatar))| view! {
                    {(n > 0).then(|| view! { <Separator /> })}
                    <Item>
                        <ItemMedia>
                            <span data-slot="avatar" class="relative flex size-8 shrink-0 overflow-hidden rounded-full">
                                <img alt="" class="aspect-square size-full grayscale" src=avatar />
                            </span>
                        </ItemMedia>
                        <ItemContent class="gap-1">
                            <ItemTitle>{username}</ItemTitle>
                            <ItemDescription>{email}</ItemDescription>
                        </ItemContent>
                        <ItemActions>
                            <Button attr:aria-label=format!("Invite {username}") pill=true size=Size::Icon variant=Variant::Ghost><Icon d=PLUS /></Button>
                        </ItemActions>
                    </Item>
                })
                .collect_view()}
        </ItemGroup>
    }
}
// </item-group>

// <item-in-dropdown>
fn item_in_dropdown() -> impl IntoView {
    view! {
        <DropdownMenu>
            <DropdownMenuTrigger>"Select "<Icon d=CHEVRON_DOWN /></DropdownMenuTrigger>
            <DropdownMenuContent class="w-56 max-w-full">
                <DropdownMenuGroup>
                    {PEOPLE
                        .map(|(username, email, avatar)| view! {
                            <DropdownMenuItem>
                                <Item class="w-full p-2" size=ItemSize::Xs>
                                    <ItemMedia>
                                        <span data-slot="avatar" class="relative flex size-[--spacing(6.5)] shrink-0 overflow-hidden rounded-full">
                                            <img alt="" class="aspect-square size-full grayscale" src=avatar />
                                        </span>
                                    </ItemMedia>
                                    <ItemContent class="gap-0">
                                        <ItemTitle>{username}</ItemTitle>
                                        <ItemDescription class="leading-none">{email}</ItemDescription>
                                    </ItemContent>
                                </Item>
                            </DropdownMenuItem>
                        })
                        .collect_view()}
                </DropdownMenuGroup>
            </DropdownMenuContent>
        </DropdownMenu>
    }
}
// </item-in-dropdown>

// <item-sizes>
fn item_sizes() -> impl IntoView {
    view! {
        <div class="flex w-full max-w-md flex-col gap-4">
            <Item variant=ItemVariant::Outline>
                <ItemContent>
                    <ItemTitle>"Default Size Item"</ItemTitle>
                    <ItemDescription>"Room for a title, a description and an action."</ItemDescription>
                </ItemContent>
                <ItemActions>
                    <Button size=Size::Sm variant=Variant::Outline>"Action"</Button>
                </ItemActions>
            </Item>
            <Item href="#" size=ItemSize::Sm variant=ItemVariant::Outline>
                <ItemContent>
                    <ItemTitle>"Small Size Item"</ItemTitle>
                </ItemContent>
                <ItemActions><span class="flex [&_svg]:size-4"><Icon d=CHEVRON_RIGHT /></span></ItemActions>
            </Item>
        </div>
    }
}
// </item-sizes>

// <item-with-avatar>
fn item_with_avatar() -> impl IntoView {
    view! {
        <Item variant=ItemVariant::Outline class="w-full max-w-md">
            <ItemMedia>
                <span data-slot="avatar" class="relative flex size-10 shrink-0 overflow-hidden rounded-full">
                    <img alt="" class="aspect-square size-full" src="https://avatar.vercel.sh/hayden" />
                </span>
            </ItemMedia>
            <ItemContent>
                <ItemTitle>"Hayden Bleasel"</ItemTitle>
                <ItemDescription>"Last seen 5 months ago"</ItemDescription>
            </ItemContent>
            <ItemActions>
                <Button attr:aria-label="Invite Hayden Bleasel" pill=true size=Size::IconSm variant=Variant::Outline><Icon d=PLUS /></Button>
            </ItemActions>
        </Item>
    }
}
// </item-with-avatar>

// <item-with-header>
fn item_with_header() -> impl IntoView {
    let models = [
        ("v0-1.5-sm", "Everyday tasks and UI generation.", "https://images.unsplash.com/photo-1650804068570-7fb2e3dbf888?q=80&w=640&auto=format&fit=crop"),
        ("v0-1.5-lg", "Advanced thinking or reasoning.", "https://images.unsplash.com/photo-1610280777472-54133d004c8c?q=80&w=640&auto=format&fit=crop"),
        ("v0-2.0-mini", "Open Source model for everyone.", "https://images.unsplash.com/photo-1602146057681-08560aee8cde?q=80&w=640&auto=format&fit=crop"),
    ];
    view! {
        <ItemGroup class="grid w-full max-w-xl grid-cols-3 gap-4">
            {models
                .map(|(name, description, image)| view! {
                    <Item variant=ItemVariant::Outline>
                        <ItemHeader>
                            <img alt=name class="aspect-square w-full rounded-[calc(var(--radius)-4px)] object-cover" height="128" width="128" src=image />
                        </ItemHeader>
                        <ItemContent>
                            <ItemTitle>{name}</ItemTitle>
                            <ItemDescription>{description}</ItemDescription>
                        </ItemContent>
                    </Item>
                })
                .collect_view()}
        </ItemGroup>
    }
}
// </item-with-header>

// <item-with-icon-media>
fn item_with_icon_media() -> impl IntoView {
    view! {
        <Item variant=ItemVariant::Outline class="w-full max-w-md">
            <ItemMedia variant=ItemMediaVariant::Icon>
                <Icon d=SHIELD_ALERT />
            </ItemMedia>
            <ItemContent>
                <ItemTitle>"Security Alert"</ItemTitle>
                <ItemDescription>"New login detected from unknown device."</ItemDescription>
            </ItemContent>
            <ItemActions>
                <Button size=Size::Sm variant=Variant::Outline>"Review"</Button>
            </ItemActions>
        </Item>
    }
}
// </item-with-icon-media>

// <item-with-image-media>
fn item_with_image_media() -> impl IntoView {
    let music = [
        ("Midnight City Lights", "Electric Nights", "Neon Dreams", "3:45"),
        ("Coffee Shop Conversations", "Urban Stories", "The Morning Brew", "4:05"),
        ("Digital Rain", "Binary Beats", "Cyber Symphony", "3:30"),
    ];
    view! {
        <ItemGroup class="w-full max-w-md gap-4">
            {music
                .map(|(title, album, artist, duration)| view! {
                    <div role="listitem">
                        <Item href="#" variant=ItemVariant::Outline>
                            <ItemMedia variant=ItemMediaVariant::Image>
                                <img alt="" class="object-cover grayscale" height="32" width="32" src=format!("https://avatar.vercel.sh/{title}") />
                            </ItemMedia>
                            <ItemContent>
                                <ItemTitle class="line-clamp-1">{title}" - "<span class="text-muted-foreground">{album}</span></ItemTitle>
                                <ItemDescription>{artist}</ItemDescription>
                            </ItemContent>
                            <ItemContent class="flex-none text-center">
                                <ItemDescription>{duration}</ItemDescription>
                            </ItemContent>
                        </Item>
                    </div>
                })
                .collect_view()}
        </ItemGroup>
    }
}
// </item-with-image-media>

// <item-with-media-and-icon>
fn item_with_media_and_icon() -> impl IntoView {
    view! {
        <Item href="#" size=ItemSize::Sm variant=ItemVariant::Outline class="w-full max-w-md">
            <ItemMedia><span class="flex [&_svg]:size-5"><Icon d=BADGE_CHECK /></span></ItemMedia>
            <ItemContent>
                <ItemTitle>"Your profile has been verified."</ItemTitle>
            </ItemContent>
            <ItemActions><span class="flex [&_svg]:size-4"><Icon d=CHEVRON_RIGHT /></span></ItemActions>
        </Item>
    }
}
// </item-with-media-and-icon>
