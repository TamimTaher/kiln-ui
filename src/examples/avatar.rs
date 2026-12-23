//! Examples of Avatar: one function each, between its markers.

use crate::site::Gallery;
use crate::icons::{Icon, CHECK, USER};
use crate::ui::avatar::{Avatar, AvatarBadge, AvatarFallback, AvatarImage};
use leptos::prelude::*;

pub const GALLERY: Gallery = Gallery {
    slug: "avatar",
    title: "Avatar",
    summary: "A person's picture, round or square: with a fallback, a status dot, a count, a verified check, or nothing but initials or an icon.",
    examples: &[
        ("avatar-square", "Avatar Square", "Square", "A photo, with initials standing by in case it's missing or fails to load. With square corners."),
        ("avatar-standard", "Avatar Standard", "Standard", "A photo, with initials standing by in case it's missing or fails to load."),
        ("avatar-with-count-indicator-square", "Avatar with Count Indicator Square", "Square", "A photo with a red count at its top corner. Hidden words tell a screen reader what is being counted. With square corners."),
        ("avatar-with-count-indicator-standard", "Avatar with Count Indicator Standard", "Standard", "A photo with a red count at its top corner. Hidden words tell a screen reader what is being counted."),
        ("avatar-with-offline-indicator-square", "Avatar with Offline Indicator Square", "Square", "A photo with a muted dot at its bottom corner, and the word Offline for screen readers. With square corners."),
        ("avatar-with-offline-indicator-standard", "Avatar with Offline Indicator Standard", "Standard", "A photo with a muted dot at its bottom corner, and the word Offline for screen readers."),
        ("avatar-with-online-indicator-square", "Avatar with Online Indicator Square", "Square", "A photo with a green dot at its bottom corner, and the word Online for screen readers. With square corners."),
        ("avatar-with-online-indicator-standard", "Avatar with Online Indicator Standard", "Standard", "A photo with a green dot at its bottom corner, and the word Online for screen readers."),
        ("avatar-with-placeholder-icon-square", "Avatar with Placeholder Icon Square", "Square", "No photo and no initials: a person icon on the muted background. With square corners."),
        ("avatar-with-placeholder-icon-standard", "Avatar with Placeholder Icon Standard", "Standard", "No photo and no initials: a person icon on the muted background."),
        ("avatar-with-placeholder-initials-square", "Avatar with Placeholder Initials Square", "Square", "No photo: the person's initials on the muted background. With square corners."),
        ("avatar-with-placeholder-initials-standard", "Avatar with Placeholder Initials Standard", "Standard", "No photo: the person's initials on the muted background."),
        ("avatar-with-verification-check-square", "Avatar with Verification Check Square", "Square", "A photo with a check badge at its bottom corner, and the word Verified for screen readers. With square corners."),
        ("avatar-with-verification-check-standard", "Avatar with Verification Check Standard", "Standard", "A photo with a check badge at its bottom corner, and the word Verified for screen readers."),
    ],
    source: include_str!("avatar.rs"),
    render,
};

fn render(slug: &str) -> AnyView {
    match slug {
        "avatar-square" => avatar_square().into_any(),
        "avatar-standard" => avatar_standard().into_any(),
        "avatar-with-count-indicator-square" => avatar_with_count_indicator_square().into_any(),
        "avatar-with-count-indicator-standard" => avatar_with_count_indicator_standard().into_any(),
        "avatar-with-offline-indicator-square" => avatar_with_offline_indicator_square().into_any(),
        "avatar-with-offline-indicator-standard" => avatar_with_offline_indicator_standard().into_any(),
        "avatar-with-online-indicator-square" => avatar_with_online_indicator_square().into_any(),
        "avatar-with-online-indicator-standard" => avatar_with_online_indicator_standard().into_any(),
        "avatar-with-placeholder-icon-square" => avatar_with_placeholder_icon_square().into_any(),
        "avatar-with-placeholder-icon-standard" => avatar_with_placeholder_icon_standard().into_any(),
        "avatar-with-placeholder-initials-square" => avatar_with_placeholder_initials_square().into_any(),
        "avatar-with-placeholder-initials-standard" => avatar_with_placeholder_initials_standard().into_any(),
        "avatar-with-verification-check-square" => avatar_with_verification_check_square().into_any(),
        "avatar-with-verification-check-standard" => avatar_with_verification_check_standard().into_any(),
        _ => ().into_any(),
    }
}

// <avatar-square>
fn avatar_square() -> impl IntoView {
    view! {
        <Avatar class="rounded-[10px] after:rounded-[10px]">
            <AvatarImage alt="@shadcn" class="rounded-[10px]" src="https://github.com/shadcn.png" />
            <AvatarFallback class="rounded-[10px]">"CN"</AvatarFallback>
        </Avatar>
    }
}
// </avatar-square>

// <avatar-standard>
fn avatar_standard() -> impl IntoView {
    view! {
        <Avatar>
            <AvatarImage alt="@shadcn" src="https://github.com/shadcn.png" />
            <AvatarFallback>"CN"</AvatarFallback>
        </Avatar>
    }
}
// </avatar-standard>

// <avatar-with-count-indicator-square>
fn avatar_with_count_indicator_square() -> impl IntoView {
    view! {
        <div class="relative w-fit">
            <Avatar class="rounded-[10px] after:rounded-[10px]">
                <AvatarImage alt="@shadcn" class="rounded-[10px]" src="https://github.com/shadcn.png" />
                <AvatarFallback class="rounded-[10px]">"CN"</AvatarFallback>
            </Avatar>
            <span class="absolute -end-1.5 -top-1.5 flex h-4 min-w-4 items-center justify-center rounded-full bg-destructive px-1 text-[10px] font-medium text-white ring-2 ring-background">
                "3"
                <span class="sr-only">" unread messages"</span>
            </span>
        </div>
    }
}
// </avatar-with-count-indicator-square>

// <avatar-with-count-indicator-standard>
fn avatar_with_count_indicator_standard() -> impl IntoView {
    view! {
        <div class="relative w-fit">
            <Avatar>
                <AvatarImage alt="@shadcn" src="https://github.com/shadcn.png" />
                <AvatarFallback>"CN"</AvatarFallback>
            </Avatar>
            <span class="absolute -end-1.5 -top-1.5 flex h-4 min-w-4 items-center justify-center rounded-full bg-destructive px-1 text-[10px] font-medium text-white ring-2 ring-background">
                "3"
                <span class="sr-only">" unread messages"</span>
            </span>
        </div>
    }
}
// </avatar-with-count-indicator-standard>

// <avatar-with-offline-indicator-square>
fn avatar_with_offline_indicator_square() -> impl IntoView {
    view! {
        <Avatar class="rounded-[10px] after:rounded-[10px]">
            <AvatarImage alt="@shadcn" class="rounded-[10px]" src="https://github.com/shadcn.png" />
            <AvatarFallback class="rounded-[10px]">"CN"</AvatarFallback>
            <AvatarBadge class="bg-muted-foreground"><span class="sr-only">"Offline"</span></AvatarBadge>
        </Avatar>
    }
}
// </avatar-with-offline-indicator-square>

// <avatar-with-offline-indicator-standard>
fn avatar_with_offline_indicator_standard() -> impl IntoView {
    view! {
        <Avatar>
            <AvatarImage alt="@shadcn" src="https://github.com/shadcn.png" />
            <AvatarFallback>"CN"</AvatarFallback>
            <AvatarBadge class="bg-muted-foreground"><span class="sr-only">"Offline"</span></AvatarBadge>
        </Avatar>
    }
}
// </avatar-with-offline-indicator-standard>

// <avatar-with-online-indicator-square>
fn avatar_with_online_indicator_square() -> impl IntoView {
    view! {
        <Avatar class="rounded-[10px] after:rounded-[10px]">
            <AvatarImage alt="@shadcn" class="rounded-[10px]" src="https://github.com/shadcn.png" />
            <AvatarFallback class="rounded-[10px]">"CN"</AvatarFallback>
            <AvatarBadge class="bg-green-600 dark:bg-green-800"><span class="sr-only">"Online"</span></AvatarBadge>
        </Avatar>
    }
}
// </avatar-with-online-indicator-square>

// <avatar-with-online-indicator-standard>
fn avatar_with_online_indicator_standard() -> impl IntoView {
    view! {
        <Avatar>
            <AvatarImage alt="@shadcn" src="https://github.com/shadcn.png" />
            <AvatarFallback>"CN"</AvatarFallback>
            <AvatarBadge class="bg-green-600 dark:bg-green-800"><span class="sr-only">"Online"</span></AvatarBadge>
        </Avatar>
    }
}
// </avatar-with-online-indicator-standard>

// <avatar-with-placeholder-icon-square>
fn avatar_with_placeholder_icon_square() -> impl IntoView {
    view! {
        <Avatar class="rounded-[10px] after:rounded-[10px]">
            <AvatarFallback class="rounded-[10px]"><span class="flex text-muted-foreground [&_svg]:size-4"><Icon d=USER /></span><span class="sr-only">"No photo"</span></AvatarFallback>
        </Avatar>
    }
}
// </avatar-with-placeholder-icon-square>

// <avatar-with-placeholder-icon-standard>
fn avatar_with_placeholder_icon_standard() -> impl IntoView {
    view! {
        <Avatar>
            <AvatarFallback><span class="flex text-muted-foreground [&_svg]:size-4"><Icon d=USER /></span><span class="sr-only">"No photo"</span></AvatarFallback>
        </Avatar>
    }
}
// </avatar-with-placeholder-icon-standard>

// <avatar-with-placeholder-initials-square>
fn avatar_with_placeholder_initials_square() -> impl IntoView {
    view! {
        <Avatar class="rounded-[10px] after:rounded-[10px]">
            <AvatarFallback class="rounded-[10px]">"CN"</AvatarFallback>
        </Avatar>
    }
}
// </avatar-with-placeholder-initials-square>

// <avatar-with-placeholder-initials-standard>
fn avatar_with_placeholder_initials_standard() -> impl IntoView {
    view! {
        <Avatar>
            <AvatarFallback>"CN"</AvatarFallback>
        </Avatar>
    }
}
// </avatar-with-placeholder-initials-standard>

// <avatar-with-verification-check-square>
fn avatar_with_verification_check_square() -> impl IntoView {
    view! {
        <Avatar class="rounded-[10px] after:rounded-[10px]">
            <AvatarImage alt="@shadcn" class="rounded-[10px]" src="https://github.com/shadcn.png" />
            <AvatarFallback class="rounded-[10px]">"CN"</AvatarFallback>
            <AvatarBadge class="bg-blue-600 text-white">
                <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="3" stroke-linecap="round" aria-hidden="true"><path d=CHECK /></svg>
                <span class="sr-only">"Verified"</span>
            </AvatarBadge>
        </Avatar>
    }
}
// </avatar-with-verification-check-square>

// <avatar-with-verification-check-standard>
fn avatar_with_verification_check_standard() -> impl IntoView {
    view! {
        <Avatar>
            <AvatarImage alt="@shadcn" src="https://github.com/shadcn.png" />
            <AvatarFallback>"CN"</AvatarFallback>
            <AvatarBadge class="bg-blue-600 text-white">
                <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="3" stroke-linecap="round" aria-hidden="true"><path d=CHECK /></svg>
                <span class="sr-only">"Verified"</span>
            </AvatarBadge>
        </Avatar>
    }
}
// </avatar-with-verification-check-standard>
