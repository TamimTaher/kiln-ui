use crate::site::Doc;
use crate::ui::container_text_flip::ContainerTextFlip;
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "container-text-flip",
    group: "Cycling",
    title: "Container Text Flip",
    icon: crate::icons::NAV_PROSE,
    summary: "A word in a soft box that changes to the next, the box stretching or shrinking to fit each one.",
    intro: "Container Text Flip puts the changing word of a sentence in a small rounded box and makes the box part of the motion: when the word changes, the box eases to the new word's width while the word itself fades up into it. The sentence after it moves along, which is the point. Use it where the changing word is the subject of the line. For a word that swaps without a box and without moving its neighbors, use Flip Words. The widths are measured from hidden copies of the words and the box moves on a CSS transition. With reduced motion the word and the box change at once.",
    file: "src/ui/container_text_flip.rs",
    source: include_str!("../ui/container_text_flip.rs"),
    depends: &[],
    extra_files: &[("src/ui/text_fx.rs", include_str!("../ui/text_fx.rs"))],
    crates: &["cargo add leptos --features csr", crate::site::TEXT_WEB],
    usage: "use crate::ui::container_text_flip::ContainerTextFlip;

view! { <p>\"Make it \" <ContainerTextFlip words=vec![\"faster\", \"simpler\", \"yours\"] /></p> }",
    a11y: "Screen readers read every word once, as a list, from a visually hidden copy; the box and its changing word are hidden from them.",
    keys: &[],
    demos: &[
        ("pace", "Pace and Color", "`duration` is how long each word stays, 2600 ms by default. The box is the theme's muted color; pass classes to restyle it."),
    ],
    demo_source: include_str!("container_text_flip.rs"),
    render,
    api: &[
        (
            "ContainerTextFlip",
            &[
                ("words", "Vec<&'static str>", "required", "The words, shown in turn from the first."),
                ("duration", "u32", "2600", "How long each word stays, in milliseconds."),
                ("class", "String", "\"\"", "Extra classes for the root element."),
            ],
        ),
    ],
};

demos!(hero, pace);

// <hero>
fn hero() -> impl IntoView {
    view! {
        <p class="text-3xl font-semibold tracking-tight">
            "Design for "
            <ContainerTextFlip words=vec!["phones", "big screens", "everyone"] />
        </p>
    }
}
// </hero>

// <pace>
fn pace() -> impl IntoView {
    view! {
        <p class="text-xl">
            "Status: "
            <ContainerTextFlip class="bg-primary! text-primary-foreground" duration=1600 words=vec!["building", "testing", "shipped"] />
        </p>
    }
}
// </pace>
