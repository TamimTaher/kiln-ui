use crate::site::{Doc, BUTTONS_SECTION};
use crate::ui::button::{Size, Variant};
use crate::ui::liquid_button::LiquidButton;
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "liquid-button",
    group: BUTTONS_SECTION,
    title: "Liquid Button",
    icon: crate::icons::MOUSE_POINTER_CLICK,
    summary: "Fills with liquid from the bottom on hover, a wave rolling across its surface, and drains when the pointer leaves.",
    intro: "Hovering raises a level of color from the bottom of the button to the top, with a small wave running along its surface on the way up. The label changes color as the liquid passes behind it, and leaving lets it all drain out. Use it for a playful secondary action, or anywhere filling up is the point: top up, refill, pour, load. The liquid is a block lifted by a CSS transition, and its surface is a strip masked with a wave that slides sideways only while the button is hovered. With reduced motion the level just changes.",
    file: "src/ui/liquid_button.rs",
    source: include_str!("../ui/liquid_button.rs"),
    depends: &["button"],
    extra_files: &[],
    crates: &["cargo add leptos --features csr"],
    usage: r#"use crate::ui::liquid_button::LiquidButton;

view! { <LiquidButton>"Top up"</LiquidButton> }"#,
    a11y: "The liquid is decoration and hidden from assistive tech. The label changes to `text_color` when the liquid is behind it, so keep the two a pair that contrasts. Keyboard focus fills the button as hover does.",
    keys: &[("Enter", "Activates the button."), ("Space", "Activates the button.")],
    demos: &[
        ("stepped", "Stepped fill", "A line sweeps across the bottom before the color fills the button."),
        ("colors", "Colors", "`liquid_color` is the liquid and `text_color` the label once it's under it. Here water and a glass of orange juice."),
        ("sizes", "Sizes", "The wave is the same height at every size, so it reads as a ripple on a large button and a swell on a small one."),
    ],
    demo_source: include_str!("liquid_button.rs"),
    render,
    api: &[(
        "LiquidButton",
        &[
            ("liquid_color", "Option<String>", "var(--primary)", "The liquid's color."),
            ("text_color", "Option<String>", "var(--primary-foreground)", "The label's color under the liquid."),
            ("variant", "Variant", "Outline", "The Button's variant."),
            ("size", "Size", "Md", "The Button's size."),
            ("disabled", "MaybeProp<bool>", "false", "Blocks presses."),
            ("stepped", "bool", "false", "Draws a line first, then fills to the top."),
        ],
    )],
};

demos!(hero, stepped, colors, sizes);

// <stepped>
fn stepped() -> impl IntoView {
    view! { <LiquidButton stepped=true size=Size::Lg>"Refill balance"</LiquidButton> }
}
// </stepped>

// <hero>
fn hero() -> impl IntoView {
    view! { <LiquidButton size=Size::Xl>"Top up balance"</LiquidButton> }
}
// </hero>

// <colors>
fn colors() -> impl IntoView {
    view! {
        <div class="flex flex-wrap items-center justify-center gap-4">
            <LiquidButton liquid_color="#0284c7" size=Size::Lg text_color="white">"Refill water"</LiquidButton>
            <LiquidButton liquid_color="#ea580c" size=Size::Lg text_color="white" variant=Variant::Secondary>"Pour a glass"</LiquidButton>
        </div>
    }
}
// </colors>

// <sizes>
fn sizes() -> impl IntoView {
    view! {
        <div class="flex flex-wrap items-center justify-center gap-4">
            <LiquidButton size=Size::Sm>"Small"</LiquidButton>
            <LiquidButton>"Medium"</LiquidButton>
            <LiquidButton size=Size::Xl>"Extra large"</LiquidButton>
        </div>
    }
}
// </sizes>
