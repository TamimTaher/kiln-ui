//! Examples of Toggle Group: one function each, between its markers.

use crate::site::Gallery;
use crate::icons::{Icon, ALIGN_CENTER, ALIGN_LEFT, ALIGN_RIGHT, BOLD, ITALIC, UNDERLINE};
use crate::ui::toggle::{ToggleSize, ToggleVariant};
use crate::ui::toggle_group::{ToggleGroup, ToggleGroupItem};
use leptos::prelude::*;

pub const GALLERY: Gallery = Gallery {
    slug: "toggle-group",
    title: "Toggle Group",
    summary: "Rows of toggles that work together: text formatting where several can be on, alignment where only one can, in three sizes.",
    examples: &[
        ("default-size-toggle-group", "Default Size Toggle Group", "Sizes", "Bold, italic and underline in an outlined group at the default size."),
        ("default-toggle-group", "Default Toggle Group", "Standard", "Bold, italic and underline. Any of them can be on at once, and none is to begin with."),
        ("disabled-toggle-group", "Disabled Toggle Group", "Standard", "The formatting group with `disabled` on the group: every button is faded and none can be pressed."),
        ("large-toggle-group", "Large Toggle Group", "Sizes", "The outlined formatting group at the large size."),
        ("outline-toggle-group", "Outline Toggle Group", "Standard", "The formatting group with a border around each button while it is off."),
        ("single-selection-toggle-group", "Single Selection Toggle Group", "Standard", "Align left, center and right. Without `multiple`, pressing one releases the others."),
        ("small-toggle-group", "Small Toggle Group", "Sizes", "The outlined formatting group at the small size, for a compact toolbar."),
    ],
    source: include_str!("toggle_group.rs"),
    render,
};

fn render(slug: &str) -> AnyView {
    match slug {
        "default-size-toggle-group" => default_size_toggle_group().into_any(),
        "default-toggle-group" => default_toggle_group().into_any(),
        "disabled-toggle-group" => disabled_toggle_group().into_any(),
        "large-toggle-group" => large_toggle_group().into_any(),
        "outline-toggle-group" => outline_toggle_group().into_any(),
        "single-selection-toggle-group" => single_selection_toggle_group().into_any(),
        "small-toggle-group" => small_toggle_group().into_any(),
        _ => ().into_any(),
    }
}

// <default-size-toggle-group>
fn default_size_toggle_group() -> impl IntoView {
    view! {
        <ToggleGroup label="Text formatting" multiple=true size=ToggleSize::Md variant=ToggleVariant::Outline>
            <ToggleGroupItem value="bold" label="Bold"><Icon d=BOLD /></ToggleGroupItem>
            <ToggleGroupItem value="italic" label="Italic"><Icon d=ITALIC /></ToggleGroupItem>
            <ToggleGroupItem value="underline" label="Underline"><Icon d=UNDERLINE /></ToggleGroupItem>
        </ToggleGroup>
    }
}
// </default-size-toggle-group>

// <default-toggle-group>
fn default_toggle_group() -> impl IntoView {
    view! {
        <ToggleGroup label="Text formatting" multiple=true>
            <ToggleGroupItem value="bold" label="Bold"><Icon d=BOLD /></ToggleGroupItem>
            <ToggleGroupItem value="italic" label="Italic"><Icon d=ITALIC /></ToggleGroupItem>
            <ToggleGroupItem value="underline" label="Underline"><Icon d=UNDERLINE /></ToggleGroupItem>
        </ToggleGroup>
    }
}
// </default-toggle-group>

// <disabled-toggle-group>
fn disabled_toggle_group() -> impl IntoView {
    view! {
        <ToggleGroup disabled=true label="Text formatting" multiple=true>
            <ToggleGroupItem value="bold" label="Bold"><Icon d=BOLD /></ToggleGroupItem>
            <ToggleGroupItem value="italic" label="Italic"><Icon d=ITALIC /></ToggleGroupItem>
            <ToggleGroupItem value="underline" label="Underline"><Icon d=UNDERLINE /></ToggleGroupItem>
        </ToggleGroup>
    }
}
// </disabled-toggle-group>

// <large-toggle-group>
fn large_toggle_group() -> impl IntoView {
    view! {
        <ToggleGroup label="Text formatting" multiple=true size=ToggleSize::Lg variant=ToggleVariant::Outline>
            <ToggleGroupItem value="bold" label="Bold"><Icon d=BOLD /></ToggleGroupItem>
            <ToggleGroupItem value="italic" label="Italic"><Icon d=ITALIC /></ToggleGroupItem>
            <ToggleGroupItem value="underline" label="Underline"><Icon d=UNDERLINE /></ToggleGroupItem>
        </ToggleGroup>
    }
}
// </large-toggle-group>

// <outline-toggle-group>
fn outline_toggle_group() -> impl IntoView {
    view! {
        <ToggleGroup label="Text formatting" multiple=true variant=ToggleVariant::Outline>
            <ToggleGroupItem value="bold" label="Bold"><Icon d=BOLD /></ToggleGroupItem>
            <ToggleGroupItem value="italic" label="Italic"><Icon d=ITALIC /></ToggleGroupItem>
            <ToggleGroupItem value="underline" label="Underline"><Icon d=UNDERLINE /></ToggleGroupItem>
        </ToggleGroup>
    }
}
// </outline-toggle-group>

// <single-selection-toggle-group>
fn single_selection_toggle_group() -> impl IntoView {
    view! {
        <ToggleGroup label="Text alignment" variant=ToggleVariant::Outline>
            <ToggleGroupItem value="left" label="Align left"><Icon d=ALIGN_LEFT /></ToggleGroupItem>
            <ToggleGroupItem value="center" label="Align center"><Icon d=ALIGN_CENTER /></ToggleGroupItem>
            <ToggleGroupItem value="right" label="Align right"><Icon d=ALIGN_RIGHT /></ToggleGroupItem>
        </ToggleGroup>
    }
}
// </single-selection-toggle-group>

// <small-toggle-group>
fn small_toggle_group() -> impl IntoView {
    view! {
        <ToggleGroup label="Text formatting" multiple=true size=ToggleSize::Sm variant=ToggleVariant::Outline>
            <ToggleGroupItem value="bold" label="Bold"><Icon d=BOLD /></ToggleGroupItem>
            <ToggleGroupItem value="italic" label="Italic"><Icon d=ITALIC /></ToggleGroupItem>
            <ToggleGroupItem value="underline" label="Underline"><Icon d=UNDERLINE /></ToggleGroupItem>
        </ToggleGroup>
    }
}
// </small-toggle-group>
