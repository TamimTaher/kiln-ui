use crate::site::{Doc, BUTTONS_SECTION};
use crate::ui::button::{Size, Variant};
use crate::ui::spotlight_button::SpotlightButton;
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "spotlight-button",
    group: BUTTONS_SECTION,
    title: "Spotlight Button",
    icon: crate::icons::MOUSE_POINTER_CLICK,
    summary: "A soft spot of light follows the pointer across the button, as if you were holding a torch over it.",
    intro: "Move the pointer over the button and a round glow moves with it, brightest right under the pointer and fading out around it. It fades in on hover and out when you leave. It makes large buttons feel alive under the hand without any motion of their own. Use it for wide calls to action, cards that act as buttons, and toolbars on dark surfaces. Each pointer move writes its position into two CSS variables and a radial gradient is centered there, so nothing re-renders. Keyboard focus lights the middle of the button. On touch screens there's no pointer to follow, and the button is simply a Button.",
    file: "src/ui/spotlight_button.rs",
    source: include_str!("../ui/spotlight_button.rs"),
    depends: &["button"],
    extra_files: &[],
    crates: &["cargo add leptos --features csr", crate::site::UI_WEB],
    usage: r#"use crate::ui::spotlight_button::SpotlightButton;

view! { <SpotlightButton>"Explore the gallery"</SpotlightButton> }"#,
    a11y: "The light is decoration and hidden from assistive tech. It sits under the label and lightens the face behind it a little, so check the label's contrast with the light at its brightest if you set a strong `spotlight_color`. It only moves when the pointer does, so reduced motion leaves it as it is.",
    keys: &[("Enter", "Activates the button."), ("Space", "Activates the button.")],
    demos: &[
        ("variants", "Variants", "The light takes the label's color at a third of its strength, so it's a pale glow on the default button and a shadowed one on the outline and secondary ones."),
        ("tune", "Color and Radius", "`spotlight_color` sets the light's color and `radius` its reach in pixels; the default is 80. A small radius is a torch, a large one a wash across the whole face."),
    ],
    demo_source: include_str!("spotlight_button.rs"),
    render,
    api: &[(
        "SpotlightButton",
        &[
            ("spotlight_color", "Option<String>", "32% of the label's color", "The light's color."),
            ("radius", "Option<u32>", "80", "The light's radius, in pixels."),
            ("variant", "Variant", "Default", "The Button's variant."),
            ("size", "Size", "Md", "The Button's size."),
            ("disabled", "MaybeProp<bool>", "false", "Blocks presses."),
            ("--spotlight-button-x / -y", "CSS variable", "50%", "Where the pointer is over the button."),
        ],
    )],
};

demos!(hero, variants, tune);

// <hero>
fn hero() -> impl IntoView {
    view! { <SpotlightButton class="px-10!" size=Size::Xl>"Explore the gallery"</SpotlightButton> }
}
// </hero>

// <variants>
fn variants() -> impl IntoView {
    view! {
        <div class="flex flex-wrap items-center justify-center gap-4">
            <SpotlightButton size=Size::Lg variant=Variant::Outline>"Outline"</SpotlightButton>
            <SpotlightButton size=Size::Lg variant=Variant::Secondary>"Secondary"</SpotlightButton>
            <SpotlightButton size=Size::Lg variant=Variant::Ghost>"Ghost"</SpotlightButton>
        </div>
    }
}
// </variants>

// <tune>
fn tune() -> impl IntoView {
    view! {
        <div class="flex flex-wrap items-center justify-center gap-4">
            <SpotlightButton class="px-8!" radius=40u32 size=Size::Xl spotlight_color="oklch(0.8 0.15 200 / 0.6)">"A small torch"</SpotlightButton>
            <SpotlightButton class="px-8!" radius=160u32 size=Size::Xl spotlight_color="oklch(0.75 0.18 330 / 0.5)">"A wide wash"</SpotlightButton>
        </div>
    }
}
// </tune>
