use crate::site::{Doc, BUTTONS_SECTION};
use crate::ui::button::Size;
use crate::ui::gradient_button::GradientButton;
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "gradient-button",
    group: BUTTONS_SECTION,
    title: "Gradient Button",
    icon: crate::icons::MOUSE_POINTER_CLICK,
    summary: "A button filled with a gradient that drifts slowly from end to end, for the one call to action a page leads with.",
    intro: "The fill is a gradient wider than the button, sliding slowly one way and then back, so the colors under the label keep changing without ever jumping. Hovering brightens it a little. Use it once on a page, on the action everything else points to: sign up, get started, buy. The label is white, and the default colors are all dark enough for white text to read on. It's a Button with a background image and one CSS animation. With reduced motion, or with `animate` off, the gradient stays still.",
    file: "src/ui/gradient_button.rs",
    source: include_str!("../ui/gradient_button.rs"),
    depends: &["button"],
    extra_files: &[],
    crates: &["cargo add leptos --features csr"],
    usage: r#"use crate::ui::gradient_button::GradientButton;

view! { <GradientButton>"Get started"</GradientButton> }"#,
    a11y: "It's announced and pressed as any Button. The label is white over every part of the gradient as it drifts, so each color you pass needs enough contrast with white, not only the first. Yellows and light greens usually don't have it.",
    keys: &[("Enter", "Activates the button."), ("Space", "Activates the button.")],
    demos: &[
        ("colors", "Colors", "`colors` is a CSS color list, two or more. Here a sea of blues, and a sunset that stays dark enough for the white label."),
        ("still", "Still", "`animate` false keeps the gradient in place, for a second gradient button on the same page or a calmer design. `duration` is the time there and back in milliseconds; the default is 6000. `pill` rounds the ends."),
    ],
    demo_source: include_str!("gradient_button.rs"),
    render,
    api: &[(
        "GradientButton",
        &[
            ("colors", "Option<String>", "indigo to pink", "The gradient's colors, as a CSS list."),
            ("duration", "Option<u32>", "6000", "There and back, in milliseconds."),
            ("animate", "bool", "true", "The drift."),
            ("size", "Size", "Md", "The Button's size."),
            ("pill", "bool", "false", "Fully rounded ends."),
            ("disabled", "MaybeProp<bool>", "false", "Blocks presses."),
        ],
    )],
};

demos!(hero, colors, still);

// <hero>
fn hero() -> impl IntoView {
    view! { <GradientButton size=Size::Lg>"Get started"</GradientButton> }
}
// </hero>

// <colors>
fn colors() -> impl IntoView {
    view! {
        <div class="flex flex-wrap items-center justify-center gap-4">
            <GradientButton colors="#0369a1, #1d4ed8, #4338ca, #0e7490">"Dive in"</GradientButton>
            <GradientButton colors="#b91c1c, #c2410c, #be185d">"Book a table"</GradientButton>
        </div>
    }
}
// </colors>

// <still>
fn still() -> impl IntoView {
    view! {
        <div class="flex flex-wrap items-center justify-center gap-4">
            <GradientButton animate=false>"Still"</GradientButton>
            <GradientButton duration=2500u32 pill=true>"A quicker drift"</GradientButton>
        </div>
    }
}
// </still>
