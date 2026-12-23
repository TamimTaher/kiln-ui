//! Examples of Toggle: one function each, between its markers.

use crate::site::Gallery;
use crate::icons::{Icon, BOLD, ITALIC, UNDERLINE};
use crate::ui::toggle::{Toggle, ToggleSize, ToggleVariant};
use leptos::prelude::*;

pub const GALLERY: Gallery = Gallery {
    slug: "toggle",
    title: "Toggle",
    summary: "Buttons that stay pressed: icon-only and labeled, outlined, disabled, and in three sizes.",
    examples: &[
        ("default-size-toggle", "Default Size Toggle", "Sizes", "An italic toggle at the default size, icon only."),
        ("default-toggle", "Default Toggle", "Standard", "A bold toggle with only its icon. Press it to turn it on, again to turn it off."),
        ("disabled-toggle", "Disabled Toggle", "Standard", "An underline toggle that is disabled: faded, and it ignores presses."),
        ("large-toggle", "Large Toggle", "Sizes", "An underline toggle at the large size, a bigger target for touch."),
        ("outline-toggle", "Outline Toggle", "Standard", "An italic toggle with a border, so it reads as a button before it is pressed."),
        ("small-toggle", "Small Toggle", "Sizes", "A bold toggle at the small size, for a dense toolbar."),
        ("toggle-with-text", "Toggle with Text", "Standard", "A bold toggle with the word beside its icon. The word names the button, so it needs no `label`."),
    ],
    source: include_str!("toggle.rs"),
    render,
};

fn render(slug: &str) -> AnyView {
    match slug {
        "default-size-toggle" => default_size_toggle().into_any(),
        "default-toggle" => default_toggle().into_any(),
        "disabled-toggle" => disabled_toggle().into_any(),
        "large-toggle" => large_toggle().into_any(),
        "outline-toggle" => outline_toggle().into_any(),
        "small-toggle" => small_toggle().into_any(),
        "toggle-with-text" => toggle_with_text().into_any(),
        _ => ().into_any(),
    }
}

// <default-size-toggle>
fn default_size_toggle() -> impl IntoView {
    view! {
        <Toggle label="Italic" size=ToggleSize::Md>
            <Icon d=ITALIC />
        </Toggle>
    }
}
// </default-size-toggle>

// <default-toggle>
fn default_toggle() -> impl IntoView {
    view! {
        <Toggle label="Bold">
            <Icon d=BOLD />
        </Toggle>
    }
}
// </default-toggle>

// <disabled-toggle>
fn disabled_toggle() -> impl IntoView {
    view! {
        <Toggle disabled=true label="Underline">
            <Icon d=UNDERLINE />
        </Toggle>
    }
}
// </disabled-toggle>

// <large-toggle>
fn large_toggle() -> impl IntoView {
    view! {
        <Toggle label="Underline" size=ToggleSize::Lg>
            <Icon d=UNDERLINE />
        </Toggle>
    }
}
// </large-toggle>

// <outline-toggle>
fn outline_toggle() -> impl IntoView {
    view! {
        <Toggle label="Italic" variant=ToggleVariant::Outline>
            <Icon d=ITALIC />
        </Toggle>
    }
}
// </outline-toggle>

// <small-toggle>
fn small_toggle() -> impl IntoView {
    view! {
        <Toggle label="Bold" size=ToggleSize::Sm>
            <Icon d=BOLD />
        </Toggle>
    }
}
// </small-toggle>

// <toggle-with-text>
fn toggle_with_text() -> impl IntoView {
    view! {
        <Toggle>
            <Icon d=BOLD />
            "Bold"
        </Toggle>
    }
}
// </toggle-with-text>
