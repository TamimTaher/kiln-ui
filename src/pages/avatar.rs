use crate::site::Doc;
use crate::ui::avatar::*;
use crate::ui::dropdown_menu::{DropdownMenu, DropdownMenuContent, DropdownMenuGroup, DropdownMenuItem, DropdownMenuSeparator, DropdownMenuTrigger, ItemVariant};
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "avatar",
    group: "Media",
    title: "Avatar",
    icon: crate::icons::NAV_AVATAR,
    summary: "A round profile photo that shows initials when the picture is missing or broken, with a status dot and overlapping groups.",
    intro: "An avatar shows who a comment, a table row or an account belongs to: a small round photo, with the person's initials in its place when the picture is missing or fails to load. A badge adds a status dot, and a group overlaps several faces with a count for the rest. Use it wherever the screen names a person. To preview a profile on hover, put the avatar in a Hover Card trigger. A product photo or any picture that isn't a person belongs in a plain image.",
    file: "src/ui/avatar.rs",
    source: include_str!("../ui/avatar.rs"),
    depends: &[],
    extra_files: &[("src/ui/class.rs", include_str!("../ui/class.rs"))],
    crates: &["cargo add leptos --features csr", crate::site::UI_WEB],
    usage: r#"use crate::ui::avatar::*;

view! {
    <Avatar>
        <AvatarImage alt="shadcn" src="https://github.com/shadcn.png" />
        <AvatarFallback>"CN"</AvatarFallback>
    </Avatar>
}"#,
    a11y: "An avatar is a picture, not a control, so it takes no focus and has no keys. AvatarFallback is in the page only until the photo has loaded, and the photo stays hidden until then, so a screen reader meets one or the other. Two things are yours. Give AvatarImage an alt with the person's name, or an empty one when the name is printed beside it. A status dot is only a color, so put the status in words inside AvatarBadge, in a span with the sr-only class.",
    keys: &[],
    demos: &[
        ("basic", "Basic", "One avatar: the shadcn photo in grayscale, with CN as its fallback. The initials stay out of sight once the photo has loaded and take its place when the picture is missing or broken. Start here for a comment, a table row or a mention, and add a badge or a group from the demos below when the screen calls for one."),
        ("fallback", "Fallback", "An Avatar with only AvatarFallback inside, holding the initials CN, for an account that has no photo at all. The muted circle keeps a list of people lined up with the rows that do have a picture. The same initials fill an Avatar whose photo is still loading or fails, so one fallback covers all three cases."),
        ("badge", "Badge", "A green dot on the bottom corner, an AvatarBadge with a background color and nothing inside it, marks this person as online. Use it for presence in a chat list or a team roster. The dot is only a color, so add the status in words for screen readers, as the Accessibility section explains."),
        ("badge_icon", "Badge icon", "The same corner badge with a plus icon in it, on a grayscale photo, the mark that invites someone to add or change a picture. The icon is aria-hidden and the badge is a plain span, so the plus is only a picture until you put the avatar in a labeled button. At the sm size the badge hides its icon and shows a dot."),
        ("group", "Group", "Three overlapping faces in an AvatarGroup, each ringed in the page background so the edges stay apart. Everyone in the set is on screen, so there is no count. Reach for it when the whole set fits, such as the reviewers on a pull request, and add AvatarGroupCount once some people are left out."),
        ("animated_group", "Animated group", "Hover or focus a member to lift their avatar and move the shared name label. The members remain keyboard accessible."),
        ("group_count", "Group count", "The same three faces followed by a +3 circle from AvatarGroupCount. The component counts nothing: +3 is the text you put in it, so work it out from your list, the members minus the faces shown. Use it on a member list or the header of a shared document, where every face would push the row onto a second line."),
        ("group_count_icon", "Group count icon", "The trailing circle holds a plus icon instead of a number, which reads as an invitation to add someone rather than a hidden headcount. The icon is aria-hidden and the circle is not a button, so as it stands it is a picture. Put a button inside it with a label such as Invite people before you wire it to an invite dialog."),
        ("size", "Size", "The three sizes side by side: Sm at 24 pixels, the default at 32 and Lg at 40, with each image's width and height set to match. The fallback's text drops a step at Sm, and a badge or a group count follows the same size. Pick Sm for dense tables and mentions, the default for comments and lists, and Lg for a profile header."),
        ("square", "Square", "The shadcn photo in a rounded square, with CN as its fallback: a 10-pixel radius on Avatar, AvatarImage and AvatarFallback, plus on the outline the root draws with `after:`. Pick it for a company, a workspace or a bot in a list that also shows people."),
        ("dropdown", "Dropdown", "The avatar sits in a round button that opens a menu with Profile, Billing, Settings and a destructive Log out, the account control at the end of an app header. The button is the trigger, which gives the menu a real control to focus and announce, and its aria-label, Account menu, says what pressing it does."),
        ("rtl", "RTL", "In the Arabic and Hebrew previews, the status badge and overlapping avatars follow the reading direction. The Arabic count uses Arabic-Indic digits."),
    ],
    demo_source: include_str!("avatar.rs"),
    render,
    api: &[
        ("Avatar", &[("size", "AvatarSize", "Default", "Sm (24 pixels), Default (32) or Lg (40)."), ("class", "String", "\"\"", "Extra classes, such as a radius.")]),
        ("AvatarImage", &[("src", "String", "—", "The photo's address."), ("alt", "String", "—", "The person's name, or empty when it's printed beside the avatar."), ("width", "Option<u32>", "None", "Its width, to match the size."), ("height", "Option<u32>", "None", "Its height."), ("class", "String", "\"\"", "Extra classes.")]),
        ("AvatarFallback", &[("class", "String", "\"\"", "Extra classes.")]),
        ("AvatarBadge", &[("class", "String", "\"\"", "Extra classes, such as a background color.")]),
        ("AvatarGroup", &[("class", "String", "\"\"", "Extra classes.")]),
        ("AvatarGroupCount", &[("class", "String", "\"\"", "Extra classes.")]),
    ],
};

demos!(hero, basic, fallback, badge, badge_icon, group, animated_group, group_count, group_count_icon, size, square, dropdown, rtl);

// <animated_group>
fn animated_group() -> impl IntoView {
    const MEMBERS: &[AnimatedAvatarMember] = &[
        AnimatedAvatarMember { name: "Iris Chen", initials: "IC", src: None },
        AnimatedAvatarMember { name: "Sana Patel", initials: "SP", src: None },
        AnimatedAvatarMember { name: "Rowan Bell", initials: "RB", src: None },
        AnimatedAvatarMember { name: "Nina Cruz", initials: "NC", src: None },
    ];
    view! { <AnimatedAvatarGroup members=MEMBERS /> }
}
// </animated_group>

// <avatar-face>
/// One face: a photo and its initials.
fn face(src: &'static str, alt: &'static str, initials: &'static str) -> impl IntoView {
    view! {
        <Avatar>
            <AvatarImage alt=alt height=32 src=src width=32 />
            <AvatarFallback>{initials}</AvatarFallback>
        </Avatar>
    }
}
// </avatar-face>

// <hero>
fn hero() -> impl IntoView {
    view! {
        <div class="flex flex-row flex-wrap items-center gap-6 md:gap-12">
            <Avatar>
                <AvatarImage alt="@shadcn" class="grayscale" height=32 src="https://github.com/shadcn.png" width=32 />
                <AvatarFallback>"CN"</AvatarFallback>
            </Avatar>
            <Avatar>
                <AvatarImage alt="@evilrabbit" height=32 src="https://github.com/evilrabbit.png" width=32 />
                <AvatarFallback>"ER"</AvatarFallback>
                <AvatarBadge class="bg-green-600 dark:bg-green-800" />
            </Avatar>
            <AvatarGroup class="grayscale">
                {face("https://github.com/shadcn.png", "@shadcn", "CN")}
                {face("https://github.com/maxleiter.png", "@maxleiter", "LR")}
                {face("https://github.com/evilrabbit.png", "@evilrabbit", "ER")}
                <AvatarGroupCount>"+3"</AvatarGroupCount>
            </AvatarGroup>
        </div>
    }
}
// </hero>

// <basic>
fn basic() -> impl IntoView {
    view! {
        <Avatar>
            <AvatarImage alt="@shadcn" class="grayscale" height=32 src="https://github.com/shadcn.png" width=32 />
            <AvatarFallback>"CN"</AvatarFallback>
        </Avatar>
    }
}
// </basic>

// <fallback>
fn fallback() -> impl IntoView {
    view! {
        <Avatar>
            <AvatarFallback>"CN"</AvatarFallback>
        </Avatar>
    }
}
// </fallback>

// <badge>
fn badge() -> impl IntoView {
    view! {
        <Avatar>
            <AvatarImage alt="@shadcn" height=32 src="https://github.com/shadcn.png" width=32 />
            <AvatarFallback>"CN"</AvatarFallback>
            <AvatarBadge class="bg-green-600 dark:bg-green-800" />
        </Avatar>
    }
}
// </badge>

// <badge_icon>
fn badge_icon() -> impl IntoView {
    view! {
        <Avatar class="grayscale">
            <AvatarImage alt="@pranathip" height=32 src="https://github.com/pranathip.png" width=32 />
            <AvatarFallback>"PP"</AvatarFallback>
            <AvatarBadge>
                <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" aria-hidden="true"><path d=crate::icons::PLUS /></svg>
            </AvatarBadge>
        </Avatar>
    }
}
// </badge_icon>

// <group>
fn group() -> impl IntoView {
    view! {
        <AvatarGroup class="grayscale">
            {face("https://github.com/shadcn.png", "@shadcn", "CN")}
            {face("https://github.com/maxleiter.png", "@maxleiter", "LR")}
            {face("https://github.com/evilrabbit.png", "@evilrabbit", "ER")}
        </AvatarGroup>
    }
}
// </group>

// <group_count>
fn group_count() -> impl IntoView {
    view! {
        <AvatarGroup class="grayscale">
            {face("https://github.com/shadcn.png", "@shadcn", "CN")}
            {face("https://github.com/maxleiter.png", "@maxleiter", "LR")}
            {face("https://github.com/evilrabbit.png", "@evilrabbit", "ER")}
            <AvatarGroupCount>"+3"</AvatarGroupCount>
        </AvatarGroup>
    }
}
// </group_count>

// <group_count_icon>
fn group_count_icon() -> impl IntoView {
    view! {
        <AvatarGroup class="grayscale">
            {face("https://github.com/shadcn.png", "@shadcn", "CN")}
            {face("https://github.com/maxleiter.png", "@maxleiter", "LR")}
            {face("https://github.com/evilrabbit.png", "@evilrabbit", "ER")}
            <AvatarGroupCount>
                <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" aria-hidden="true"><path d=crate::icons::PLUS /></svg>
            </AvatarGroupCount>
        </AvatarGroup>
    }
}
// </group_count_icon>

// <size>
fn size() -> impl IntoView {
    view! {
        <div class="flex flex-wrap items-center gap-2 grayscale">
            <Avatar size=AvatarSize::Sm>
                <AvatarImage alt="@shadcn" height=24 src="https://github.com/shadcn.png" width=24 />
                <AvatarFallback>"CN"</AvatarFallback>
            </Avatar>
            <Avatar>
                <AvatarImage alt="@shadcn" height=32 src="https://github.com/shadcn.png" width=32 />
                <AvatarFallback>"CN"</AvatarFallback>
            </Avatar>
            <Avatar size=AvatarSize::Lg>
                <AvatarImage alt="@shadcn" height=40 src="https://github.com/shadcn.png" width=40 />
                <AvatarFallback>"CN"</AvatarFallback>
            </Avatar>
        </div>
    }
}
// </size>

// <square>
fn square() -> impl IntoView {
    view! {
        <Avatar class="rounded-[10px] after:rounded-[10px]">
            <AvatarImage alt="@shadcn" class="rounded-[10px]" height=32 src="https://github.com/shadcn.png" width=32 />
            <AvatarFallback class="rounded-[10px]">"CN"</AvatarFallback>
        </Avatar>
    }
}
// </square>

// <dropdown>
fn dropdown() -> impl IntoView {
    view! {
        <DropdownMenu>
            <DropdownMenuTrigger
                attr:aria-label="Account menu"
                class="inline-flex size-8 items-center justify-center rounded-full outline-none transition-colors hover:bg-muted focus-visible:ring-3 focus-visible:ring-ring/50"
                plain=true
            >
                {face("https://github.com/shadcn.png", "shadcn", "CN")}
            </DropdownMenuTrigger>
            <DropdownMenuContent class="w-32 max-w-full">
                <DropdownMenuGroup>
                    <DropdownMenuItem>"Profile"</DropdownMenuItem>
                    <DropdownMenuItem>"Billing"</DropdownMenuItem>
                    <DropdownMenuItem>"Settings"</DropdownMenuItem>
                </DropdownMenuGroup>
                <DropdownMenuSeparator />
                <DropdownMenuGroup>
                    <DropdownMenuItem variant=ItemVariant::Destructive>"Log out"</DropdownMenuItem>
                </DropdownMenuGroup>
            </DropdownMenuContent>
        </DropdownMenu>
    }
}
// </dropdown>

// <rtl>
// Include demo: avatar-face
fn rtl() -> impl IntoView {
    use crate::examples::rtl_locale::RtlLanguage;
    let lang = RtlLanguage::current();
    view! {
        <div class="flex flex-row flex-wrap items-center gap-6 md:gap-12" dir="rtl" role="group" aria-label=lang.text("صور الفريق", "תמונות הצוות")>
            <Avatar>
                <AvatarImage alt="@shadcn" class="grayscale" height=32 src="https://github.com/shadcn.png" width=32 />
                <AvatarFallback>"CN"</AvatarFallback>
            </Avatar>
            <Avatar>
                <AvatarImage alt="@evilrabbit" height=32 src="https://github.com/evilrabbit.png" width=32 />
                <AvatarFallback>"ER"</AvatarFallback>
                <AvatarBadge class="bg-green-600 dark:bg-green-800" />
            </Avatar>
            <AvatarGroup class="grayscale">
                {face("https://github.com/shadcn.png", "@shadcn", "CN")}
                {face("https://github.com/maxleiter.png", "@maxleiter", "LR")}
                {face("https://github.com/evilrabbit.png", "@evilrabbit", "ER")}
                <AvatarGroupCount>{lang.text("+٣", "+3")}</AvatarGroupCount>
            </AvatarGroup>
        </div>
    }
}
// </rtl>
