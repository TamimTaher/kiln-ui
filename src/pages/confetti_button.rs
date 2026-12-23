use crate::site::{Doc, BUTTONS_SECTION};
use crate::ui::button::{Size, Variant};
use crate::ui::confetti_button::ConfettiButton;
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "confetti-button",
    group: BUTTONS_SECTION,
    title: "Confetti Button",
    icon: crate::icons::MOUSE_POINTER_CLICK,
    summary: "Throws a handful of confetti from the button when it's pressed, for the moment something is worth celebrating.",
    intro: "A press sends strips and dots of color up and out from the middle of the button; they turn, fall and fade in under a second. Use it where a press ends something good: an order placed, a streak kept, a form finally sent. It's a Button with pieces of confetti laid over it, each one a small element with its own landing point, all run by one CSS keyframe animation that a press restarts. Press again before it ends and it starts over. There's no confetti with reduced motion.",
    file: "src/ui/confetti_button.rs",
    source: include_str!("../ui/confetti_button.rs"),
    depends: &["button"],
    extra_files: &[],
    crates: &["cargo add leptos --features csr"],
    usage: r#"use crate::ui::confetti_button::ConfettiButton;

view! { <ConfettiButton on:click=move |_| place_order()>"Place order"</ConfettiButton> }"#,
    a11y: "The confetti is decoration and hidden from assistive tech, and it never blocks a click: the pieces let presses through. It says nothing a screen reader user needs, so confirm the result in text as well. Reduced motion removes it.",
    keys: &[("Enter", "Activates the button and throws confetti."), ("Space", "Activates the button and throws confetti.")],
    demos: &[
        ("colors", "Colors", "`colors` is the list the pieces take their colors from, in turn. Match a brand, or keep to one hue for something quieter. Here one button throws the theme's chart colors and the other only gold."),
        ("count", "Count", "`count` is how many pieces one press throws; the default is 14. A few suit a small button in a list, and more suit the big moment at the end of a flow."),
    ],
    demo_source: include_str!("confetti_button.rs"),
    render,
    api: &[(
        "ConfettiButton",
        &[
            ("count", "usize", "14", "Pieces per press."),
            ("colors", "Vec<&'static str>", "five bright colors", "The pieces' colors, used in turn."),
            ("variant", "Variant", "Default", "The Button's variant."),
            ("size", "Size", "Md", "The Button's size."),
            ("disabled", "MaybeProp<bool>", "false", "Blocks presses."),
        ],
    )],
};

demos!(hero, colors, count);

// <hero>
fn hero() -> impl IntoView {
    view! { <ConfettiButton size=Size::Lg>"Place order"</ConfettiButton> }
}
// </hero>

// <colors>
fn colors() -> impl IntoView {
    view! {
        <div class="flex flex-wrap items-center justify-center gap-4">
            <ConfettiButton colors=vec!["var(--chart-1)", "var(--chart-2)", "var(--chart-3)", "var(--chart-4)"] variant=Variant::Outline>
                "Mark as done"
            </ConfettiButton>
            <ConfettiButton colors=vec!["#f59e0b", "#fbbf24", "#fde68a"] variant=Variant::Secondary>"Claim reward"</ConfettiButton>
        </div>
    }
}
// </colors>

// <count>
fn count() -> impl IntoView {
    view! {
        <div class="flex flex-wrap items-center justify-center gap-4">
            <ConfettiButton count=6 size=Size::Sm variant=Variant::Outline>"Nice"</ConfettiButton>
            <ConfettiButton count=28 size=Size::Lg>"Finish setup"</ConfettiButton>
        </div>
    }
}
// </count>
