use crate::icons::*;
use crate::site::Doc;
use crate::ui::button::{Button, Size, Variant};
use crate::ui::dropdown_menu::{DropdownMenu, DropdownMenuContent, DropdownMenuGroup, DropdownMenuItem, DropdownMenuTrigger};
use crate::ui::item::*;
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "item",
    group: "Layout",
    title: "Item",
    icon: crate::icons::NAV_ITEM,
    summary: "One row in a list of people, files or settings, with media at the start, a title and description, and actions at the end.",
    intro: "An item is one row of a list: an icon, avatar or thumbnail at the start, a title with a line of description, and a button or chevron at the end. Use it for team members, files, notification settings or search results, and turn the whole row into a link when it leads somewhere. When one subject needs a header, a body and a footer of its own, use a Card. For a list people pick from with the arrow keys, use a Listbox.",
    file: "src/ui/item.rs",
    source: include_str!("../ui/item.rs"),
    depends: &[],
    extra_files: &[("src/ui/class.rs", include_str!("../ui/class.rs"))],
    crates: &["cargo add leptos --features csr"],
    usage: r#"use crate::ui::item::*;

view! {
    <Item variant=ItemVariant::Outline>
        <ItemContent>
            <ItemTitle>"Basic Item"</ItemTitle>
            <ItemDescription>"A simple item with title and description."</ItemDescription>
        </ItemContent>
        <ItemActions>/* a button */</ItemActions>
    </Item>
}"#,
    a11y: "An item is a plain div with no role, and it takes focus only when you render it as a link with `href`. ItemGroup tells screen readers it is a list, and an Item inside it gets the listitem role unless it's a link. A row that is a link keeps the link's role, so wrap it in a div with `role=\"listitem\"`, as the Image demo does. Icons are hidden from screen readers, so give an icon-only button in ItemActions an `aria-label`.",
    keys: &[],
    demos: &[
        ("variant", "Variant", "Three rows with the same inbox icon. `Default` has no background and a transparent border, `Outline` shows the border, and `Muted` fills the row with a soft background. Use the default inside a container that already draws the edges, outline when each row stands alone, and muted for a quieter row under something more important."),
        ("size", "Size", "The inbox row at `Default`, `Sm` and `Xs`, each outlined so the three can be compared. `Xs` has the least padding, while `Sm` matches the default in this style. Use the default for a settings list people read line by line and `Xs` for a menu or popover, as the Dropdown demo does."),
        ("icon", "Icon", "A security alert with a shield in ItemMedia set to the `Icon` variant, a line about a login from an unknown device and a Review button in ItemActions. The icon variant sizes a bare SVG for you. Use it for status and system messages; the icon is hidden from screen readers, since the title already says what happened."),
        ("avatar", "Avatar", "Two rows built around avatars. One shows a single person with a round plus button to invite them, and the other an empty team, with overlapping avatars beside a text Invite button. Avatars go in ItemMedia on its default variant, which leaves their own size alone. The plus button carries an `aria-label`, since it has no text for a screen reader to read."),
        ("image", "Image", "Three songs, each a whole-row link with album art in ItemMedia set to the `Image` variant and the duration in a second ItemContent that keeps to the end of the row. Each link sits in a div with `role=\"listitem\"`, so it stays a link inside the group's list. The image variant crops to a square that shrinks with the item's size, the right fit for covers and file previews."),
        ("group", "Group", "People you might invite: three outlined rows in an ItemGroup, each with an avatar, a username, an email and a plus button named after that person. The group stacks the rows with an even gap and tightens it for smaller sizes. It tracks no selection, so when the point is to pick one person, the Dropdown demo's menu is the better home."),
        ("header", "Header", "Three AI models in a three-column grid, each an outlined item whose ItemHeader holds a square cover above the name and a one-line description. The header takes the item's full width, so the picture sits on top instead of beside the text. Use it for a gallery of templates, models or products, and ItemMedia when the picture should be a thumbnail at the start of the row."),
        ("link", "Link", "Two rows that are links from edge to edge, made with `href`: the documentation, with a chevron, and an external resource that opens in a new tab, with an external-link icon. Make the whole row the link when the title and description lead to one place. Keep buttons out of it, since a button inside a link is invalid HTML."),
        ("dropdown", "Dropdown", "A Select button opens a menu of three people, each menu item holding an `Xs` item with an avatar, a username and an email. The menu handles focus, the arrow keys and choosing, while the item only lays out the row. Use this when a plain text label would lose the email people want to see before they pick."),
        ("rtl", "RTL", "A basic action row and a verified-profile link in Arabic or Hebrew. The icon and chevron follow the reading direction."),
    ],
    demo_source: include_str!("item.rs"),
    render,
    api: &[
        ("ItemGroup", &[("class", "String", "\"\"", "Extra classes.")]),
        (
            "Item",
            &[
                ("variant", "ItemVariant", "Default", "`Default`, `Outline` or `Muted`."),
                ("size", "ItemSize", "Default", "`Default`, `Sm` or `Xs`."),
                ("href", "Option<String>", "None", "Makes the whole row a link."),
                ("class", "String", "\"\"", "Extra classes."),
            ],
        ),
        ("ItemMedia", &[("variant", "ItemMediaVariant", "Default", "`Icon` sizes an icon; `Image` crops a square."), ("class", "String", "\"\"", "Extra classes.")]),
        ("ItemContent", &[("class", "String", "\"\"", "Extra classes.")]),
        ("ItemTitle", &[("class", "String", "\"\"", "Extra classes.")]),
        ("ItemDescription", &[("class", "String", "\"\"", "Extra classes.")]),
        ("ItemActions", &[("class", "String", "\"\"", "Extra classes.")]),
        ("ItemHeader", &[("class", "String", "\"\"", "Extra classes.")]),
    ],
};

demos!(hero, variant, size, icon, avatar, image, group, header, link, dropdown, rtl);

// <hero>
fn hero() -> impl IntoView {
    view! {
        <div class="flex w-full max-w-md flex-col gap-6">
            <Item variant=ItemVariant::Outline>
                <ItemContent>
                    <ItemTitle>"Basic Item"</ItemTitle>
                    <ItemDescription>"A simple item with title and description."</ItemDescription>
                </ItemContent>
                <ItemActions>
                    <Button size=Size::Sm variant=Variant::Outline>"Action"</Button>
                </ItemActions>
            </Item>
            <Item href="#" size=ItemSize::Sm variant=ItemVariant::Outline>
                <ItemMedia><span class="flex [&_svg]:size-5"><Icon d=BADGE_CHECK /></span></ItemMedia>
                <ItemContent>
                    <ItemTitle>"Your profile has been verified."</ItemTitle>
                </ItemContent>
                <ItemActions><span class="flex [&_svg]:size-4"><Icon d=CHEVRON_RIGHT /></span></ItemActions>
            </Item>
        </div>
    }
}
// </hero>

// <variant>
fn variant() -> impl IntoView {
    let rows = [
        (ItemVariant::Default, "Default Variant", "Transparent background with no border."),
        (ItemVariant::Outline, "Outline Variant", "Outlined style with a visible border."),
        (ItemVariant::Muted, "Muted Variant", "Muted background for secondary content."),
    ];
    view! {
        <div class="flex w-full max-w-md flex-col gap-6">
            {rows
                .map(|(variant, title, description)| {
                    view! {
                        <Item variant=variant>
                            <ItemMedia variant=ItemMediaVariant::Icon><Icon d=INBOX /></ItemMedia>
                            <ItemContent>
                                <ItemTitle>{title}</ItemTitle>
                                <ItemDescription>{description}</ItemDescription>
                            </ItemContent>
                        </Item>
                    }
                })
                .collect_view()}
        </div>
    }
}
// </variant>

// <size>
fn size() -> impl IntoView {
    let rows = [
        (ItemSize::Default, "Default Size", "The standard size for most use cases."),
        (ItemSize::Sm, "Small Size", "A compact size for dense layouts."),
        (ItemSize::Xs, "Extra Small Size", "The most compact size available."),
    ];
    view! {
        <div class="flex w-full max-w-md flex-col gap-6">
            {rows
                .map(|(size, title, description)| {
                    view! {
                        <Item size=size variant=ItemVariant::Outline>
                            <ItemMedia variant=ItemMediaVariant::Icon><Icon d=INBOX /></ItemMedia>
                            <ItemContent>
                                <ItemTitle>{title}</ItemTitle>
                                <ItemDescription>{description}</ItemDescription>
                            </ItemContent>
                        </Item>
                    }
                })
                .collect_view()}
        </div>
    }
}
// </size>

// <icon>
fn icon() -> impl IntoView {
    view! {
        <div class="flex w-full max-w-lg flex-col gap-6">
            <Item variant=ItemVariant::Outline>
                <ItemMedia variant=ItemMediaVariant::Icon><Icon d=SHIELD_ALERT /></ItemMedia>
                <ItemContent>
                    <ItemTitle>"Security Alert"</ItemTitle>
                    <ItemDescription>"New login detected from unknown device."</ItemDescription>
                </ItemContent>
                <ItemActions>
                    <Button size=Size::Sm variant=Variant::Outline>"Review"</Button>
                </ItemActions>
            </Item>
        </div>
    }
}
// </icon>

// <avatar>
fn avatar() -> impl IntoView {
    let team = [("@shadcn", "https://github.com/shadcn.png", "hidden sm:flex"), ("@maxleiter", "https://github.com/maxleiter.png", "hidden sm:flex"), ("@evilrabbit", "https://github.com/evilrabbit.png", "flex")];
    view! {
        <div class="flex w-full max-w-lg flex-col gap-6">
            <Item variant=ItemVariant::Outline>
                <ItemMedia>
                    <span data-slot="avatar" class="relative flex size-10 shrink-0 overflow-hidden rounded-full">
                        <img alt="" class="aspect-square size-full" src="https://github.com/evilrabbit.png" />
                    </span>
                </ItemMedia>
                <ItemContent>
                    <ItemTitle>"Evil Rabbit"</ItemTitle>
                    <ItemDescription>"Last seen 5 months ago"</ItemDescription>
                </ItemContent>
                <ItemActions>
                    <Button attr:aria-label="Invite" pill=true size=Size::IconSm variant=Variant::Outline><Icon d=PLUS /></Button>
                </ItemActions>
            </Item>
            <Item variant=ItemVariant::Outline>
                <ItemMedia>
                    <div class="flex -space-x-2 *:data-[slot=avatar]:ring-2 *:data-[slot=avatar]:ring-background *:data-[slot=avatar]:grayscale">
                        {team
                            .map(|(alt, src, display)| {
                                view! {
                                    <span data-slot="avatar" class=format!("relative {display} size-8 shrink-0 overflow-hidden rounded-full")>
                                        <img alt=alt class="aspect-square size-full" src=src />
                                    </span>
                                }
                            })
                            .collect_view()}
                    </div>
                </ItemMedia>
                <ItemContent>
                    <ItemTitle>"No Team Members"</ItemTitle>
                    <ItemDescription>"Invite your team to collaborate on this project."</ItemDescription>
                </ItemContent>
                <ItemActions>
                    <Button size=Size::Sm variant=Variant::Outline>"Invite"</Button>
                </ItemActions>
            </Item>
        </div>
    }
}
// </avatar>

// <image>
fn image() -> impl IntoView {
    let music = [
        ("Midnight City Lights", "Electric Nights", "Neon Dreams", "3:45"),
        ("Coffee Shop Conversations", "Urban Stories", "The Morning Brew", "4:05"),
        ("Digital Rain", "Binary Beats", "Cyber Symphony", "3:30"),
    ];
    view! {
        <div class="flex w-full max-w-md flex-col gap-6">
            <ItemGroup class="gap-4">
                {music
                    .map(|(title, album, artist, duration)| {
                        view! {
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
                        }
                    })
                    .collect_view()}
            </ItemGroup>
        </div>
    }
}
// </image>

const PEOPLE: [(&str, &str, &str); 3] = [
    ("shadcn", "shadcn@vercel.com", "https://github.com/shadcn.png"),
    ("maxleiter", "maxleiter@vercel.com", "https://github.com/maxleiter.png"),
    ("evilrabbit", "evilrabbit@vercel.com", "https://github.com/evilrabbit.png"),
];

// <group>
fn group() -> impl IntoView {
    view! {
        <ItemGroup class="max-w-sm">
            {PEOPLE
                .map(|(username, email, avatar)| {
                    view! {
                        <Item variant=ItemVariant::Outline>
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
                    }
                })
                .collect_view()}
        </ItemGroup>
    }
}
// </group>

// <header>
fn header() -> impl IntoView {
    let models = [
        ("v0-1.5-sm", "Everyday tasks and UI generation.", "https://images.unsplash.com/photo-1650804068570-7fb2e3dbf888?q=80&w=640&auto=format&fit=crop"),
        ("v0-1.5-lg", "Advanced thinking or reasoning.", "https://images.unsplash.com/photo-1610280777472-54133d004c8c?q=80&w=640&auto=format&fit=crop"),
        ("v0-2.0-mini", "Open Source model for everyone.", "https://images.unsplash.com/photo-1602146057681-08560aee8cde?q=80&w=640&auto=format&fit=crop"),
    ];
    view! {
        <div class="flex w-full max-w-xl flex-col gap-6">
            <ItemGroup class="grid grid-cols-3 gap-4">
                {models
                    .map(|(name, description, image)| {
                        view! {
                            <Item variant=ItemVariant::Outline>
                                <ItemHeader>
                                    <img alt=name class="aspect-square w-full rounded-[calc(var(--radius)-4px)] object-cover" height="128" width="128" src=image />
                                </ItemHeader>
                                <ItemContent>
                                    <ItemTitle>{name}</ItemTitle>
                                    <ItemDescription>{description}</ItemDescription>
                                </ItemContent>
                            </Item>
                        }
                    })
                    .collect_view()}
            </ItemGroup>
        </div>
    }
}
// </header>

// <link>
fn link() -> impl IntoView {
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
                    <ItemDescription>"Opens in a new tab with security attributes."</ItemDescription>
                </ItemContent>
                <ItemActions><span class="flex [&_svg]:size-4"><Icon d=EXTERNAL_LINK /></span></ItemActions>
            </Item>
        </div>
    }
}
// </link>

// <dropdown>
fn dropdown() -> impl IntoView {
    view! {
        <DropdownMenu>
            <DropdownMenuTrigger>"Select "<Icon d=CHEVRON_DOWN /></DropdownMenuTrigger>
            <DropdownMenuContent class="w-48 max-w-full">
                <DropdownMenuGroup>
                    {PEOPLE
                        .map(|(username, email, avatar)| {
                            view! {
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
                            }
                        })
                        .collect_view()}
                </DropdownMenuGroup>
            </DropdownMenuContent>
        </DropdownMenu>
    }
}
// </dropdown>

// <rtl>
fn rtl() -> impl IntoView {
    use crate::examples::rtl_locale::RtlLanguage;
    let lang = RtlLanguage::current();
    view! {
        <div class="flex w-full max-w-md flex-col gap-6" dir="rtl">
            <Item variant=ItemVariant::Outline>
                <ItemContent>
                    <ItemTitle>{lang.text("عنصر أساسي", "פריט בסיסי")}</ItemTitle>
                    <ItemDescription>{lang.text("عنصر بسيط يحتوي على عنوان ووصف.", "פריט פשוט עם כותרת ותיאור.")}</ItemDescription>
                </ItemContent>
                <ItemActions>
                    <Button size=Size::Sm variant=Variant::Outline>{lang.text("إجراء", "פעולה")}</Button>
                </ItemActions>
            </Item>
            <Item href="#" size=ItemSize::Sm variant=ItemVariant::Outline>
                <ItemMedia><span class="flex [&_svg]:size-5"><Icon d=BADGE_CHECK /></span></ItemMedia>
                <ItemContent>
                    <ItemTitle>{lang.text("تم التحقق من ملفك الشخصي.", "הפרופיל שלך אומת.")}</ItemTitle>
                </ItemContent>
                <ItemActions><span class="flex rtl:rotate-180 [&_svg]:size-4"><Icon d=CHEVRON_RIGHT /></span></ItemActions>
            </Item>
        </div>
    }
}
// </rtl>
