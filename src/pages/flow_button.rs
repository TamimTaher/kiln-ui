use crate::site::{Doc, BUTTONS_SECTION};
use crate::ui::button::{Size, Variant};
use crate::ui::flow_button::FlowButton;
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "flow-button",
    group: BUTTONS_SECTION,
    title: "Flow Button",
    icon: crate::icons::MOUSE_POINTER_CLICK,
    summary: "Fills with color from the exact point the pointer came in and drains toward the point it leaves, so hover feels poured.",
    intro: "Move onto the button from the left and color floods in from the left; leave by the top and it drains toward the top. The fill follows where you came from, which makes a plain hover feel like it's answering you. Use it for outline buttons that should turn solid on hover: navigation, secondary calls to action, a row of filters. Entering and leaving each write one point into two CSS variables, and a CSS transition grows a clipped circle from there, so nothing re-renders. Keyboard focus fills from the middle. With reduced motion the fill just appears.",
    file: "src/ui/flow_button.rs",
    source: include_str!("../ui/flow_button.rs"),
    depends: &["button"],
    extra_files: &[],
    crates: &["cargo add leptos --features csr", crate::site::UI_WEB],
    usage: r#"use crate::ui::flow_button::FlowButton;

view! { <FlowButton>"Get in touch"</FlowButton> }"#,
    a11y: "The fill is decoration and hidden from assistive tech. The label changes color with the fill, so it stays readable on it: keep `fill_color` and `text_color` a pair that contrasts. Keyboard focus fills the button too, and the focus ring stays.",
    keys: &[("Enter", "Activates the button."), ("Space", "Activates the button.")],
    demos: &[
        ("colors", "Colors", "`fill_color` is what flows in and `text_color` is the label's color on top of it. The defaults are the primary color and its foreground. Here one fills with the accent color and one with the destructive one."),
        ("sizes", "Sizes", "The fill takes the same time whatever the size, so a large button flows faster across than a small one."),
    ],
    demo_source: include_str!("flow_button.rs"),
    render,
    api: &[(
        "FlowButton",
        &[
            ("fill_color", "Option<String>", "var(--primary)", "The fill's color."),
            ("text_color", "Option<String>", "var(--primary-foreground)", "The label's color over the fill."),
            ("variant", "Variant", "Outline", "The Button's variant."),
            ("size", "Size", "Md", "The Button's size."),
            ("disabled", "MaybeProp<bool>", "false", "Blocks presses."),
            ("--flow-button-x / -y", "CSS variable", "50%", "Where the pointer last crossed the edge."),
        ],
    )],
};

demos!(hero, colors, sizes);

// <hero>
fn hero() -> impl IntoView {
    view! { <FlowButton size=Size::Lg>"Get in touch"</FlowButton> }
}
// </hero>

// <colors>
fn colors() -> impl IntoView {
    view! {
        <div class="flex flex-wrap items-center justify-center gap-4">
            <FlowButton fill_color="var(--accent)" text_color="white">"View pricing"</FlowButton>
            <FlowButton fill_color="var(--destructive)" text_color="white" variant=Variant::Ghost>"Leave team"</FlowButton>
        </div>
    }
}
// </colors>

// <sizes>
fn sizes() -> impl IntoView {
    view! {
        <div class="flex flex-wrap items-center justify-center gap-4">
            <FlowButton size=Size::Sm>"Small"</FlowButton>
            <FlowButton>"Medium"</FlowButton>
            <FlowButton size=Size::Xl>"Extra large"</FlowButton>
        </div>
    }
}
// </sizes>
