use crate::site::{Doc, BUTTONS_SECTION};
use crate::ui::button::{Size, Variant};
use crate::ui::flip_button::FlipButton;
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "flip-button",
    group: BUTTONS_SECTION,
    title: "Flip Button",
    icon: crate::icons::MOUSE_POINTER_CLICK,
    summary: "Flips to a second face with its own label and colors on hover, to show the price behind Buy or the catch behind Subscribe.",
    intro: "Hovering tips the label away and swings a second face in over the button, in its own colors and with its own words; leaving flips it back. Use it to answer the question a button raises before it's pressed: Buy now shows the price, Join shows that it's free. The button is as wide as the longer of its two labels, so it doesn't jump. It's all CSS transitions on a Button. Touch screens have no hover, so the back face is a bonus there, never the only place something is said. With reduced motion the faces cross-fade.",
    file: "src/ui/flip_button.rs",
    source: include_str!("../ui/flip_button.rs"),
    depends: &["button"],
    extra_files: &[],
    crates: &["cargo add leptos --features csr"],
    usage: r#"use crate::ui::flip_button::FlipButton;

view! { <FlipButton back="$12 a month">"Upgrade"</FlipButton> }"#,
    a11y: "The button's name is its front label; the back face is hidden from assistive tech, since it can't be reached without hover or focus. Keyboard focus flips it as hover does. Don't put anything on the back that people must know before they press.",
    keys: &[("Tab", "Focuses the button and flips it."), ("Enter", "Activates the button."), ("Space", "Activates the button.")],
    demos: &[
        ("sideways", "Sideways", "`sideways` turns the flip around the vertical axis, like a door, instead of the horizontal one. It suits wide buttons, where a top-to-bottom flip has little height to show itself."),
        ("back", "Back Face Colors", "`back_class` sets the back face's colors with classes. By default it contrasts with the variant: a light face behind the default button, the primary color behind the others."),
    ],
    demo_source: include_str!("flip_button.rs"),
    render,
    api: &[(
        "FlipButton",
        &[
            ("back", "String", "required", "The back face's label."),
            ("sideways", "bool", "false", "Flips around the vertical axis."),
            ("back_class", "Option<String>", "by variant", "The back face's color classes."),
            ("variant", "Variant", "Default", "The Button's variant."),
            ("size", "Size", "Md", "The Button's size."),
            ("disabled", "MaybeProp<bool>", "false", "Blocks presses."),
            ("children", "Children", "required", "The front label."),
        ],
    )],
};

demos!(hero, sideways, back);

// <hero>
fn hero() -> impl IntoView {
    view! { <FlipButton back="$12 a month" size=Size::Lg>"Upgrade to Pro"</FlipButton> }
}
// </hero>

// <sideways>
fn sideways() -> impl IntoView {
    view! {
        <div class="flex flex-wrap items-center justify-center gap-4">
            <FlipButton back="It's free" sideways=true variant=Variant::Outline>"Join the beta"</FlipButton>
            <FlipButton back="2 min read" sideways=true variant=Variant::Secondary>"Read the story"</FlipButton>
        </div>
    }
}
// </sideways>

// <back>
fn back() -> impl IntoView {
    view! {
        <div class="flex flex-wrap items-center justify-center gap-4">
            <FlipButton back="No card needed" back_class="bg-emerald-600 text-white">"Start free trial"</FlipButton>
            <FlipButton back="Can't be undone" back_class="bg-destructive text-white" variant=Variant::Outline>"Delete project"</FlipButton>
        </div>
    }
}
// </back>
