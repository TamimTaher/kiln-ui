//! Examples of Badge: one function each, between its markers.

use crate::site::Gallery;
use crate::icons::{Icon, STAR};
use crate::ui::badge::{Badge, BadgeVariant};
use leptos::prelude::*;

pub const GALLERY: Gallery = Gallery {
    slug: "badge",
    title: "Badge",
    summary: "Small labels for a status, a tag or a count, in four variants: plain, with an icon before or after, as a link, and as a round number.",
    examples: &[
        ("badge-with-icon-on-left-destructive", "Badge with Icon on Left Destructive", "Destructive", "A star before the word, in the destructive color, for an error or something that needs fixing."),
        ("badge-with-icon-on-right-destructive", "Badge with Icon on Right Destructive", "Destructive", "The word first and a star after it, in the destructive color, for an error or something that needs fixing."),
        ("badge-with-link-destructive", "Badge with Link Destructive", "Destructive", "A badge that is a link, underlined on hover, in the destructive color, for an error or something that needs fixing."),
        ("badge-with-text-destructive", "Badge with Text Destructive", "Destructive", "Nothing but the word, in the destructive color, for an error or something that needs fixing."),
        ("circular-badge-with-count-destructive", "Circular Badge with Count Destructive", "Destructive", "A round badge holding a number, with hidden words saying what is counted, in the destructive color, for an error or something that needs fixing."),
        ("badge-with-icon-on-left-outline", "Badge with Icon on Left Outline", "Outline", "A star before the word, in a border and no fill, for quiet metadata."),
        ("badge-with-icon-on-right-outline", "Badge with Icon on Right Outline", "Outline", "The word first and a star after it, in a border and no fill, for quiet metadata."),
        ("badge-with-link-outline", "Badge with Link Outline", "Outline", "A badge that is a link, underlined on hover, in a border and no fill, for quiet metadata."),
        ("badge-with-text-outline", "Badge with Text Outline", "Outline", "Nothing but the word, in a border and no fill, for quiet metadata."),
        ("circular-badge-with-count-outline", "Circular Badge with Count Outline", "Outline", "A round badge holding a number, with hidden words saying what is counted, in a border and no fill, for quiet metadata."),
        ("badge-with-icon-on-left-secondary", "Badge with Icon on Left Secondary", "Secondary", "A star before the word, in the muted fill, for a neutral state such as Draft."),
        ("badge-with-icon-on-right-secondary", "Badge with Icon on Right Secondary", "Secondary", "The word first and a star after it, in the muted fill, for a neutral state such as Draft."),
        ("badge-with-link-secondary", "Badge with Link Secondary", "Secondary", "A badge that is a link, underlined on hover, in the muted fill, for a neutral state such as Draft."),
        ("badge-with-text-secondary", "Badge with Text Secondary", "Secondary", "Nothing but the word, in the muted fill, for a neutral state such as Draft."),
        ("circular-badge-with-count-secondary", "Circular Badge with Count Secondary", "Secondary", "A round badge holding a number, with hidden words saying what is counted, in the muted fill, for a neutral state such as Draft."),
        ("badge-with-icon-on-left-standard", "Badge with Icon on Left Standard", "Standard", "A star before the word, in the primary color, for a status or a tag."),
        ("badge-with-icon-on-right-standard", "Badge with Icon on Right Standard", "Standard", "The word first and a star after it, in the primary color, for a status or a tag."),
        ("badge-with-link-standard", "Badge with Link Standard", "Standard", "A badge that is a link, underlined on hover, in the primary color, for a status or a tag."),
        ("badge-with-text-standard", "Badge with Text Standard", "Standard", "Nothing but the word, in the primary color, for a status or a tag."),
        ("circular-badge-with-count-standard", "Circular Badge with Count Standard", "Standard", "A round badge holding a number, with hidden words saying what is counted, in the primary color, for a status or a tag."),
    ],
    source: include_str!("badge.rs"),
    render,
};

fn render(slug: &str) -> AnyView {
    match slug {
        "badge-with-icon-on-left-destructive" => badge_with_icon_on_left_destructive().into_any(),
        "badge-with-icon-on-right-destructive" => badge_with_icon_on_right_destructive().into_any(),
        "badge-with-link-destructive" => badge_with_link_destructive().into_any(),
        "badge-with-text-destructive" => badge_with_text_destructive().into_any(),
        "circular-badge-with-count-destructive" => circular_badge_with_count_destructive().into_any(),
        "badge-with-icon-on-left-outline" => badge_with_icon_on_left_outline().into_any(),
        "badge-with-icon-on-right-outline" => badge_with_icon_on_right_outline().into_any(),
        "badge-with-link-outline" => badge_with_link_outline().into_any(),
        "badge-with-text-outline" => badge_with_text_outline().into_any(),
        "circular-badge-with-count-outline" => circular_badge_with_count_outline().into_any(),
        "badge-with-icon-on-left-secondary" => badge_with_icon_on_left_secondary().into_any(),
        "badge-with-icon-on-right-secondary" => badge_with_icon_on_right_secondary().into_any(),
        "badge-with-link-secondary" => badge_with_link_secondary().into_any(),
        "badge-with-text-secondary" => badge_with_text_secondary().into_any(),
        "circular-badge-with-count-secondary" => circular_badge_with_count_secondary().into_any(),
        "badge-with-icon-on-left-standard" => badge_with_icon_on_left_standard().into_any(),
        "badge-with-icon-on-right-standard" => badge_with_icon_on_right_standard().into_any(),
        "badge-with-link-standard" => badge_with_link_standard().into_any(),
        "badge-with-text-standard" => badge_with_text_standard().into_any(),
        "circular-badge-with-count-standard" => circular_badge_with_count_standard().into_any(),
        _ => ().into_any(),
    }
}

// <badge-with-icon-on-left-destructive>
fn badge_with_icon_on_left_destructive() -> impl IntoView {
    view! {
        <Badge variant=BadgeVariant::Destructive>
            <span data-icon="inline-start" class="flex"><Icon d=STAR /></span>
            "Badge"
        </Badge>
    }
}
// </badge-with-icon-on-left-destructive>

// <badge-with-icon-on-right-destructive>
fn badge_with_icon_on_right_destructive() -> impl IntoView {
    view! {
        <Badge variant=BadgeVariant::Destructive>
            "Badge"
            <span data-icon="inline-end" class="flex"><Icon d=STAR /></span>
        </Badge>
    }
}
// </badge-with-icon-on-right-destructive>

// <badge-with-link-destructive>
fn badge_with_link_destructive() -> impl IntoView {
    view! {
        <Badge href="#link" variant=BadgeVariant::Destructive class="hover:underline">"Badge"</Badge>
    }
}
// </badge-with-link-destructive>

// <badge-with-text-destructive>
fn badge_with_text_destructive() -> impl IntoView {
    view! {
        <Badge variant=BadgeVariant::Destructive>"Badge"</Badge>
    }
}
// </badge-with-text-destructive>

// <circular-badge-with-count-destructive>
fn circular_badge_with_count_destructive() -> impl IntoView {
    view! {
        <Badge variant=BadgeVariant::Destructive class="size-5 justify-center rounded-full p-0 tabular-nums">
            "3"
            <span class="sr-only">" notifications"</span>
        </Badge>
    }
}
// </circular-badge-with-count-destructive>

// <badge-with-icon-on-left-outline>
fn badge_with_icon_on_left_outline() -> impl IntoView {
    view! {
        <Badge variant=BadgeVariant::Outline>
            <span data-icon="inline-start" class="flex"><Icon d=STAR /></span>
            "Badge"
        </Badge>
    }
}
// </badge-with-icon-on-left-outline>

// <badge-with-icon-on-right-outline>
fn badge_with_icon_on_right_outline() -> impl IntoView {
    view! {
        <Badge variant=BadgeVariant::Outline>
            "Badge"
            <span data-icon="inline-end" class="flex"><Icon d=STAR /></span>
        </Badge>
    }
}
// </badge-with-icon-on-right-outline>

// <badge-with-link-outline>
fn badge_with_link_outline() -> impl IntoView {
    view! {
        <Badge href="#link" variant=BadgeVariant::Outline class="hover:underline">"Badge"</Badge>
    }
}
// </badge-with-link-outline>

// <badge-with-text-outline>
fn badge_with_text_outline() -> impl IntoView {
    view! {
        <Badge variant=BadgeVariant::Outline>"Badge"</Badge>
    }
}
// </badge-with-text-outline>

// <circular-badge-with-count-outline>
fn circular_badge_with_count_outline() -> impl IntoView {
    view! {
        <Badge variant=BadgeVariant::Outline class="size-5 justify-center rounded-full p-0 tabular-nums">
            "3"
            <span class="sr-only">" notifications"</span>
        </Badge>
    }
}
// </circular-badge-with-count-outline>

// <badge-with-icon-on-left-secondary>
fn badge_with_icon_on_left_secondary() -> impl IntoView {
    view! {
        <Badge variant=BadgeVariant::Secondary>
            <span data-icon="inline-start" class="flex"><Icon d=STAR /></span>
            "Badge"
        </Badge>
    }
}
// </badge-with-icon-on-left-secondary>

// <badge-with-icon-on-right-secondary>
fn badge_with_icon_on_right_secondary() -> impl IntoView {
    view! {
        <Badge variant=BadgeVariant::Secondary>
            "Badge"
            <span data-icon="inline-end" class="flex"><Icon d=STAR /></span>
        </Badge>
    }
}
// </badge-with-icon-on-right-secondary>

// <badge-with-link-secondary>
fn badge_with_link_secondary() -> impl IntoView {
    view! {
        <Badge href="#link" variant=BadgeVariant::Secondary class="hover:underline">"Badge"</Badge>
    }
}
// </badge-with-link-secondary>

// <badge-with-text-secondary>
fn badge_with_text_secondary() -> impl IntoView {
    view! {
        <Badge variant=BadgeVariant::Secondary>"Badge"</Badge>
    }
}
// </badge-with-text-secondary>

// <circular-badge-with-count-secondary>
fn circular_badge_with_count_secondary() -> impl IntoView {
    view! {
        <Badge variant=BadgeVariant::Secondary class="size-5 justify-center rounded-full p-0 tabular-nums">
            "3"
            <span class="sr-only">" notifications"</span>
        </Badge>
    }
}
// </circular-badge-with-count-secondary>

// <badge-with-icon-on-left-standard>
fn badge_with_icon_on_left_standard() -> impl IntoView {
    view! {
        <Badge>
            <span data-icon="inline-start" class="flex"><Icon d=STAR /></span>
            "Badge"
        </Badge>
    }
}
// </badge-with-icon-on-left-standard>

// <badge-with-icon-on-right-standard>
fn badge_with_icon_on_right_standard() -> impl IntoView {
    view! {
        <Badge>
            "Badge"
            <span data-icon="inline-end" class="flex"><Icon d=STAR /></span>
        </Badge>
    }
}
// </badge-with-icon-on-right-standard>

// <badge-with-link-standard>
fn badge_with_link_standard() -> impl IntoView {
    view! {
        <Badge href="#link" class="hover:underline">"Badge"</Badge>
    }
}
// </badge-with-link-standard>

// <badge-with-text-standard>
fn badge_with_text_standard() -> impl IntoView {
    view! {
        <Badge>"Badge"</Badge>
    }
}
// </badge-with-text-standard>

// <circular-badge-with-count-standard>
fn circular_badge_with_count_standard() -> impl IntoView {
    view! {
        <Badge class="size-5 justify-center rounded-full p-0 tabular-nums">
            "3"
            <span class="sr-only">" notifications"</span>
        </Badge>
    }
}
// </circular-badge-with-count-standard>
