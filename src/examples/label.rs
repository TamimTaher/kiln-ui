//! Examples of Label: one function each, between its markers.

use crate::site::Gallery;
use crate::icons::{Icon, INFO};
use crate::ui::badge::{Badge, BadgeVariant};
use crate::ui::button::{Size, Variant};
use crate::ui::label::Label;
use crate::ui::tooltip::{Tooltip, TooltipContent, TooltipTrigger};
use leptos::prelude::*;

pub const GALLERY: Gallery = Gallery {
    slug: "label",
    title: "Label",
    summary: "Labels with something beside or under them: a required mark, an optional note, a count, an error, a badge, a hint, and a section heading.",
    examples: &[
        ("error-label", "Error Label", "Standard", "A label in the destructive color with its error beside it in smaller type."),
        ("label-with-badge", "Label with Badge", "Standard", "A label with a secondary badge on the same line, marking a setting as beta."),
        ("label-with-character-count", "Label with Character Count", "Standard", "A label at one end of the row and a muted character count at the other."),
        ("label-with-description", "Label with Description", "Standard", "A label with a muted line under it that says what the field is for."),
        ("label-with-optional-indicator", "Label with Optional Indicator", "Standard", "A label followed by a muted (optional), for a field that can be left empty."),
        ("label-with-tooltip", "Label with Tooltip", "Standard", "A label with a small info button beside it. Its tooltip explains the field."),
        ("required-label", "Required Label", "Standard", "A label with a destructive asterisk. The asterisk is hidden from screen readers; put `required` on the field itself."),
        ("section-label", "Section Label", "Standard", "A label set larger and semibold, as the heading of a group of fields."),
    ],
    source: include_str!("label.rs"),
    render,
};

fn render(slug: &str) -> AnyView {
    match slug {
        "error-label" => error_label().into_any(),
        "label-with-badge" => label_with_badge().into_any(),
        "label-with-character-count" => label_with_character_count().into_any(),
        "label-with-description" => label_with_description().into_any(),
        "label-with-optional-indicator" => label_with_optional_indicator().into_any(),
        "label-with-tooltip" => label_with_tooltip().into_any(),
        "required-label" => required_label().into_any(),
        "section-label" => section_label().into_any(),
        _ => ().into_any(),
    }
}

// <error-label>
fn error_label() -> impl IntoView {
    view! {
        <div class="flex items-baseline gap-2">
            <Label class="text-destructive">"Password"</Label>
            <span class="text-xs text-destructive">"Password is too weak"</span>
        </div>
    }
}
// </error-label>

// <label-with-badge>
fn label_with_badge() -> impl IntoView {
    view! {
        <div class="flex items-center gap-2">
            <Label>"Advanced Settings"</Label>
            <Badge variant=BadgeVariant::Secondary>"Beta"</Badge>
        </div>
    }
}
// </label-with-badge>

// <label-with-character-count>
fn label_with_character_count() -> impl IntoView {
    view! {
        <div class="flex w-full max-w-xs items-center justify-between">
            <Label>"Bio"</Label>
            <span class="text-xs tabular-nums text-muted-foreground">"0/500"</span>
        </div>
    }
}
// </label-with-character-count>

// <label-with-description>
fn label_with_description() -> impl IntoView {
    view! {
        <div class="flex flex-col gap-1.5">
            <Label>"Username"</Label>
            <p class="text-sm text-muted-foreground">"This will be your public display name."</p>
        </div>
    }
}
// </label-with-description>

// <label-with-optional-indicator>
fn label_with_optional_indicator() -> impl IntoView {
    view! {
        <div class="flex items-center gap-1.5">
            <Label>"Phone Number"</Label>
            <span class="text-sm text-muted-foreground">"(optional)"</span>
        </div>
    }
}
// </label-with-optional-indicator>

// <label-with-tooltip>
fn label_with_tooltip() -> impl IntoView {
    view! {
        <div class="flex items-center gap-1">
            <Label>"API Key"</Label>
            <Tooltip>
                <TooltipTrigger variant=Variant::Ghost size=Size::IconXs class="rounded-full text-muted-foreground" attr:aria-label="About the API key">
                    <Icon d=INFO />
                </TooltipTrigger>
                <TooltipContent>"Your secret API key for authentication"</TooltipContent>
            </Tooltip>
        </div>
    }
}
// </label-with-tooltip>

// <required-label>
fn required_label() -> impl IntoView {
    view! {
        <Label class="gap-1">
            "Email"
            <span class="text-destructive" aria-hidden="true">"*"</span>
        </Label>
    }
}
// </required-label>

// <section-label>
fn section_label() -> impl IntoView {
    view! {
        <Label class="text-base font-semibold">"Personal Information"</Label>
    }
}
// </section-label>
