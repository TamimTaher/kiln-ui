use crate::site::{Doc, BUTTONS_SECTION};
use crate::ui::button::{Size, Variant};
use crate::ui::underline_button::{UnderlineButton, UnderlineFrom};
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "underline-button",
    group: BUTTONS_SECTION,
    title: "Underline Button",
    icon: crate::icons::MOUSE_POINTER_CLICK,
    summary: "A text button whose underline draws itself under the label on hover and slips out the far end on leave.",
    intro: "At rest it's plain text. On hover a thin line draws itself under the label from one end to the other, and when the pointer leaves it carries on out the far side instead of going back the way it came. It's the quietest button there is, for places where a filled one would shout: navigation, footers, a Read more after a paragraph, the lesser of two actions. Pass `href` and it's a real link. The line is a 1px strip scaled by one CSS transition; which end it's anchored to changes between the two states, and that's the whole trick. With reduced motion the line just appears.",
    file: "src/ui/underline_button.rs",
    source: include_str!("../ui/underline_button.rs"),
    depends: &["button"],
    extra_files: &[],
    crates: &["cargo add leptos --features csr"],
    usage: r#"use crate::ui::underline_button::UnderlineButton;

view! { <UnderlineButton href="/pricing">"See pricing"</UnderlineButton> }"#,
    a11y: "With `href` it's a link and announced as one; without, it's a button. The underline is decoration and hidden from assistive tech. At rest nothing but its color marks it as something to press, so don't use it in running text where it could pass for plain words, and keep its color distinct from the text around it. Keyboard focus draws the line and shows the focus ring.",
    keys: &[("Enter", "Activates the button, or follows the link."), ("Space", "Activates the button.")],
    demos: &[
        ("from", "Where It Starts", "`from` picks the end the line grows from: Start, the default, comes in at the start of the label and leaves by the end; Center grows from the middle both ways; End mirrors Start. Start and End follow the reading direction."),
        ("nav", "As Navigation", "A row of links, each with `href`. The Ghost variant takes the primary color off the label, which suits a header."),
    ],
    demo_source: include_str!("underline_button.rs"),
    render,
    api: &[
        (
            "UnderlineButton",
            &[
                ("from", "UnderlineFrom", "Start", "The end the line grows from."),
                ("href", "Option<String>", "None", "Renders a link."),
                ("variant", "Variant", "Link", "The Button's variant."),
                ("size", "Size", "Md", "The Button's size."),
                ("disabled", "MaybeProp<bool>", "false", "Blocks presses. Ignored on a link."),
            ],
        ),
        (
            "UnderlineFrom",
            &[
                ("Start", "variant", "default", "In at the start, out by the end."),
                ("Center", "variant", "", "From the middle to both ends."),
                ("End", "variant", "", "In at the end, out by the start."),
            ],
        ),
    ],
};

demos!(hero, from, nav);

// <hero>
fn hero() -> impl IntoView {
    view! { <UnderlineButton size=Size::Lg>"Read the story"</UnderlineButton> }
}
// </hero>

// <from>
fn from() -> impl IntoView {
    view! {
        <div class="flex flex-wrap items-center justify-center gap-4">
            <UnderlineButton>"From the start"</UnderlineButton>
            <UnderlineButton from=UnderlineFrom::Center>"From the center"</UnderlineButton>
            <UnderlineButton from=UnderlineFrom::End>"From the end"</UnderlineButton>
        </div>
    }
}
// </from>

// <nav>
fn nav() -> impl IntoView {
    view! {
        <nav aria-label="Example" class="flex flex-wrap items-center justify-center gap-2">
            <UnderlineButton class="hover:bg-transparent!" href="#products" variant=Variant::Ghost>"Products"</UnderlineButton>
            <UnderlineButton class="hover:bg-transparent!" href="#pricing" variant=Variant::Ghost>"Pricing"</UnderlineButton>
            <UnderlineButton class="hover:bg-transparent!" href="#about" variant=Variant::Ghost>"About"</UnderlineButton>
        </nav>
    }
}
// </nav>
