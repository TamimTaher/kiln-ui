use crate::site::{Doc, BUTTONS_SECTION};
use crate::ui::arrow_button::*;
use crate::ui::button::{Size, Variant};
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "arrow-button",
    group: BUTTONS_SECTION,
    title: "Arrow Button",
    icon: crate::icons::MOUSE_POINTER_CLICK,
    summary: "A button whose arrow slides in on hover or focus, for Get started, Next and Continue, when an action should point forward.",
    intro: "An arrow slides in beside the label when the pointer arrives or the button takes keyboard focus, and slides back out when it leaves. Use it for actions that move someone forward: Get started, Learn more, Next, Continue to checkout. It wraps the Button, so every variant and size works. The arrow is drawn on the button itself, not added to its content, and the motion is CSS transitions with no script: the arrow's space opens from nothing, so the button grows smoothly. Under reduced motion the arrow fades in instead of sliding.",
    file: "src/ui/arrow_button.rs",
    source: include_str!("../ui/arrow_button.rs"),
    depends: &["button"],
    extra_files: &[],
    crates: &["cargo add leptos --features csr"],
    usage: r#"use crate::ui::arrow_button::ArrowButton;

view! { <ArrowButton>"Get started"</ArrowButton> }"#,
    a11y: "The arrow is decoration drawn by CSS, so assistive tech never reads it, and the label has to say where the button goes. It appears on keyboard focus as well as on hover, so people who tab through the page get the same cue. With `href` it's a real link, and Enter follows it.",
    keys: &[("Enter", "Activates the button."), ("Space", "Activates the button.")],
    demos: &[
        ("direction", "Direction", "`direction` Left points the arrow back and slides it in before the label, for Previous, Back to results or the first half of a pager. The forward button keeps the default. In a right-to-left layout both arrows mirror on their own."),
        ("show_arrow", "Always Visible", "`show_arrow` keeps the arrow out at rest, and hover still nudges it a step further. Use it where hover doesn't happen, on touch screens, or when the arrow is part of what the button says. It works at every size."),
        ("link", "As a Link", "With `href`, Get started is a real link with the arrow, for calls to action that go to another page. A link shows where it goes, and people can open it in a new tab. The arrow is drawn on the link itself, so it slides in on hover and focus the same way."),
    ],
    demo_source: include_str!("arrow_button.rs"),
    render,
    api: &[(
        "ArrowButton",
        &[
            ("direction", "ArrowDirection", "Right", "Left points back and puts the arrow before the label."),
            ("show_arrow", "bool", "false", "Shows the arrow at rest; hover nudges it on."),
            ("variant", "Variant", "Default", "The Button's variant."),
            ("size", "Size", "Md", "The Button's size."),
            ("disabled", "MaybeProp<bool>", "false", "Blocks presses and dims the button."),
            ("href", "Option<String>", "None", "Makes it a link."),
            ("class", "String", "\"\"", "Extra classes."),
        ],
    )],
};

demos!(hero, direction, show_arrow, link);

// <hero>
fn hero() -> impl IntoView {
    view! { <ArrowButton>"Get started"</ArrowButton> }
}
// </hero>

// <direction>
fn direction() -> impl IntoView {
    view! {
        <div class="flex w-full max-w-sm items-center justify-between gap-3">
            <ArrowButton direction=ArrowDirection::Left variant=Variant::Ghost>"Previous"</ArrowButton>
            <ArrowButton variant=Variant::Ghost>"Next"</ArrowButton>
        </div>
    }
}
// </direction>

// <show_arrow>
fn show_arrow() -> impl IntoView {
    view! {
        <div class="flex flex-wrap items-center justify-center gap-3">
            <ArrowButton show_arrow=true size=Size::Sm variant=Variant::Secondary>"Read the guide"</ArrowButton>
            <ArrowButton show_arrow=true>"Continue to checkout"</ArrowButton>
            <ArrowButton show_arrow=true size=Size::Lg variant=Variant::Outline>"See pricing"</ArrowButton>
        </div>
    }
}
// </show_arrow>

// <link>
fn link() -> impl IntoView {
    view! { <ArrowButton href="#">"Get started"</ArrowButton> }
}
// </link>
