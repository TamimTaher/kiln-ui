//! Examples of Spinner: one function each, between its markers.

use crate::site::Gallery;
use crate::ui::button::{Button, Size, Variant};
use crate::ui::empty::{Empty, EmptyContent, EmptyDescription, EmptyHeader, EmptyMedia, EmptyMediaVariant, EmptyTitle};
use crate::ui::input_group::{AddonAlign, InputGroup, InputGroupAddon, InputGroupInput, InputGroupTextarea};
use crate::ui::item::{Item, ItemActions, ItemContent, ItemDescription, ItemMedia, ItemMediaVariant, ItemTitle};
use crate::ui::progress::Progress;
use crate::ui::spinner::Spinner;
use leptos::prelude::*;

pub const GALLERY: Gallery = Gallery {
    slug: "spinner",
    title: "Spinner",
    summary: "The sign that something is underway: alone in three sizes and three colors, beside text, inside buttons, and in a field, a row and an empty state.",
    examples: &[
        ("default-spinner", "Default Spinner", "Standard", "The spinner as it comes: 16 pixels, in the color of the text around it, announced as Loading."),
        ("spinner-inline-with-text", "Inline with Text", "Inline", "A spinner and a few words on one line. The words carry the meaning, so the spinner is decorative."),
        ("large-spinner", "Large Spinner", "Standard", "A 32-pixel spinner, for the middle of an empty page or panel."),
        ("spinner-loading-button", "Loading Button", "Button", "A disabled button with a spinner before its label."),
        ("spinner-loading-icon-button", "Loading Icon Button", "Button", "A disabled square button holding only a spinner. `aria-label` names it."),
        ("spinner-loading-outline-button", "Loading Outline Button", "Button", "The outline button, disabled, with a spinner before Processing."),
        ("spinner-loading-secondary-button", "Loading Secondary Button", "Button", "The secondary button, disabled, with a spinner before Saving Changes."),
        ("spinner-loading-small-button", "Loading Small Button", "Button", "A small disabled button with a 12-pixel spinner to match."),
        ("muted-spinner", "Muted Spinner", "Standard", "A spinner in the muted text color, for a wait that shouldn't draw the eye."),
        ("primary-color-spinner", "Primary Color Spinner", "Standard", "A spinner in the primary color, which follows your theme."),
        ("small-spinner", "Small Spinner", "Standard", "A 12-pixel spinner for a tight spot in a line of text."),
        ("spinner-after-text", "Spinner After Text", "Inline", "The words first, then a small spinner."),
        ("spinner-before-text", "Spinner Before Text", "Inline", "A small spinner, then muted words."),
        ("spinner-in-empty-state", "Spinner in Empty State", "Applications", "A whole panel given over to waiting: a spinner, what is happening, a warning, and a way out."),
        ("spinner-in-input-group", "Spinner in Input Group", "Applications", "Two disabled fields with a spinner inside them, one at the end of an input and one under a textarea beside the word Validating."),
        ("spinner-in-item", "Spinner in Item", "Applications", "A download as a row: a spinner, how much has arrived, a Cancel button, and a bar under it."),
        ("spinner-in-list-item", "Spinner in List Item", "Inline", "A row with a muted spinner, what is loading, and a line asking you to wait."),
    ],
    source: include_str!("spinner.rs"),
    render,
};

fn render(slug: &str) -> AnyView {
    match slug {
        "default-spinner" => default_spinner().into_any(),
        "spinner-inline-with-text" => spinner_inline_with_text().into_any(),
        "large-spinner" => large_spinner().into_any(),
        "spinner-loading-button" => spinner_loading_button().into_any(),
        "spinner-loading-icon-button" => spinner_loading_icon_button().into_any(),
        "spinner-loading-outline-button" => spinner_loading_outline_button().into_any(),
        "spinner-loading-secondary-button" => spinner_loading_secondary_button().into_any(),
        "spinner-loading-small-button" => spinner_loading_small_button().into_any(),
        "muted-spinner" => muted_spinner().into_any(),
        "primary-color-spinner" => primary_color_spinner().into_any(),
        "small-spinner" => small_spinner().into_any(),
        "spinner-after-text" => spinner_after_text().into_any(),
        "spinner-before-text" => spinner_before_text().into_any(),
        "spinner-in-empty-state" => spinner_in_empty_state().into_any(),
        "spinner-in-input-group" => spinner_in_input_group().into_any(),
        "spinner-in-item" => spinner_in_item().into_any(),
        "spinner-in-list-item" => spinner_in_list_item().into_any(),
        _ => ().into_any(),
    }
}

// <default-spinner>
fn default_spinner() -> impl IntoView {
    view! {
        <Spinner />
    }
}
// </default-spinner>

// <spinner-inline-with-text>
fn spinner_inline_with_text() -> impl IntoView {
    view! {
        <p class="flex items-center gap-2 text-sm" role="status">
            <Spinner decorative=true />
            "Loading data..."
        </p>
    }
}
// </spinner-inline-with-text>

// <large-spinner>
fn large_spinner() -> impl IntoView {
    view! {
        <Spinner class="size-8" />
    }
}
// </large-spinner>

// <spinner-loading-button>
fn spinner_loading_button() -> impl IntoView {
    view! {
        <Button disabled=true>
            <Spinner decorative=true />
            "Loading..."
        </Button>
    }
}
// </spinner-loading-button>

// <spinner-loading-icon-button>
fn spinner_loading_icon_button() -> impl IntoView {
    view! {
        <Button disabled=true size=Size::Icon attr:aria-label="Loading">
            <Spinner decorative=true />
        </Button>
    }
}
// </spinner-loading-icon-button>

// <spinner-loading-outline-button>
fn spinner_loading_outline_button() -> impl IntoView {
    view! {
        <Button disabled=true variant=Variant::Outline>
            <Spinner decorative=true />
            "Processing"
        </Button>
    }
}
// </spinner-loading-outline-button>

// <spinner-loading-secondary-button>
fn spinner_loading_secondary_button() -> impl IntoView {
    view! {
        <Button disabled=true variant=Variant::Secondary>
            <Spinner decorative=true />
            "Saving Changes"
        </Button>
    }
}
// </spinner-loading-secondary-button>

// <spinner-loading-small-button>
fn spinner_loading_small_button() -> impl IntoView {
    view! {
        <Button disabled=true size=Size::Sm>
            <Spinner decorative=true class="size-3" />
            "Please Wait"
        </Button>
    }
}
// </spinner-loading-small-button>

// <muted-spinner>
fn muted_spinner() -> impl IntoView {
    view! {
        <Spinner class="text-muted-foreground" />
    }
}
// </muted-spinner>

// <primary-color-spinner>
fn primary_color_spinner() -> impl IntoView {
    view! {
        <Spinner class="text-primary" />
    }
}
// </primary-color-spinner>

// <small-spinner>
fn small_spinner() -> impl IntoView {
    view! {
        <Spinner class="size-3" />
    }
}
// </small-spinner>

// <spinner-after-text>
fn spinner_after_text() -> impl IntoView {
    view! {
        <p class="flex items-center gap-2 text-sm" role="status">
            "Processing your request"
            <Spinner decorative=true class="size-3" />
        </p>
    }
}
// </spinner-after-text>

// <spinner-before-text>
fn spinner_before_text() -> impl IntoView {
    view! {
        <p class="flex items-center gap-2 text-sm text-muted-foreground" role="status">
            <Spinner decorative=true class="size-3" />
            "Syncing your changes"
        </p>
    }
}
// </spinner-before-text>

// <spinner-in-empty-state>
fn spinner_in_empty_state() -> impl IntoView {
    view! {
        <Empty class="w-full max-w-sm">
            <EmptyHeader>
                <EmptyMedia variant=EmptyMediaVariant::Icon><Spinner decorative=true /></EmptyMedia>
                <EmptyTitle>"Processing your request"</EmptyTitle>
                <EmptyDescription>"Please wait while we process your request. Do not refresh the page."</EmptyDescription>
            </EmptyHeader>
            <EmptyContent>
                <Button variant=Variant::Outline size=Size::Sm>"Cancel"</Button>
            </EmptyContent>
        </Empty>
    }
}
// </spinner-in-empty-state>

// <spinner-in-input-group>
fn spinner_in_input_group() -> impl IntoView {
    view! {
        <div class="grid w-full max-w-sm gap-4">
            <InputGroup>
                <InputGroupInput attr:aria-label="Message" attr:disabled=true attr:placeholder="Send a message..." />
                <InputGroupAddon align=AddonAlign::InlineEnd>
                    <Spinner />
                </InputGroupAddon>
            </InputGroup>
            <InputGroup>
                <InputGroupTextarea attr:aria-label="Message" attr:disabled=true attr:placeholder="Send a message..." />
                <InputGroupAddon align=AddonAlign::BlockEnd>
                    <span role="status" class="flex items-center gap-2">
                        <Spinner decorative=true />
                        "Validating..."
                    </span>
                </InputGroupAddon>
            </InputGroup>
        </div>
    }
}
// </spinner-in-input-group>

// <spinner-in-item>
fn spinner_in_item() -> impl IntoView {
    view! {
        <div class="flex w-full max-w-md flex-col gap-2 rounded-[10px] border border-border p-1">
            <Item>
                <ItemMedia variant=ItemMediaVariant::Icon><Spinner decorative=true /></ItemMedia>
                <ItemContent>
                    <ItemTitle>"Downloading..."</ItemTitle>
                    <ItemDescription>"129 MB / 1000 MB"</ItemDescription>
                </ItemContent>
                <ItemActions>
                    <Button variant=Variant::Outline size=Size::Sm>"Cancel"</Button>
                </ItemActions>
            </Item>
            <Progress aria_label="Download progress" value=75.0 class="mx-3 mb-3 w-auto" />
        </div>
    }
}
// </spinner-in-item>

// <spinner-in-list-item>
fn spinner_in_list_item() -> impl IntoView {
    view! {
        <div class="flex w-full max-w-sm items-center gap-3 rounded-lg border border-border p-3" role="status">
            <Spinner decorative=true class="text-muted-foreground" />
            <div class="text-sm">
                <p class="font-medium">"Loading user profile"</p>
                <p class="text-muted-foreground">"Please wait while we fetch your data."</p>
            </div>
        </div>
    }
}
// </spinner-in-list-item>
