use crate::site::Doc;
use crate::ui::erase_text::EraseText;
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "erase-text",
    group: "Interactive",
    title: "Erase Text",
    icon: crate::icons::NAV_PROSE,
    summary: "Text you can rub out with the pointer: letters fade where it passes, and write themselves back a moment later.",
    intro: "Erase Text hands the reader an eraser. Drag the pointer through the line and the letters under it smudge and disappear; leave them alone and they come back, in the order they went. Use it for a line about forgetting, a playful empty state, or anywhere the text should feel like chalk on a board. Moving over the text marks the letters within the eraser's reach, and each is unmarked again after a wait; the fading is a CSS transition. With reduced motion nothing is erased.",
    file: "src/ui/erase_text.rs",
    source: include_str!("../ui/erase_text.rs"),
    depends: &[],
    extra_files: &[("src/ui/text_fx.rs", include_str!("../ui/text_fx.rs"))],
    crates: &["cargo add leptos --features csr", crate::site::TEXT_WEB],
    usage: "use crate::ui::erase_text::EraseText;

view! { <p><EraseText text=\"Rub this out with your pointer.\" /></p> }",
    a11y: "Screen readers read the text once as plain text from a visually hidden copy, whatever has been rubbed out; the erasable letters are hidden from them. The effect needs a pointer and carries no information.",
    keys: &[],
    demos: &[
        ("tune", "Eraser and Return", "`radius` is the eraser's size in pixels, 28 by default, and `restore` how long a letter stays gone, 1800 ms. With `restore` at 0 what's erased stays erased."),
    ],
    demo_source: include_str!("erase_text.rs"),
    render,
    api: &[
        (
            "EraseText",
            &[
                ("text", "String", "required", "The text."),
                ("radius", "f64", "28.0", "The eraser's reach around the pointer, in pixels."),
                ("restore", "u32", "1800", "How long a letter stays erased, in milliseconds; 0 keeps it erased."),
                ("class", "String", "\"\"", "Extra classes for the root element."),
            ],
        ),
    ],
};

demos!(hero, tune);

// <hero>
fn hero() -> impl IntoView {
    view! {
        <p class="text-5xl font-bold tracking-tight">
            <EraseText text="Wipe the slate clean" />
        </p>
    }
}
// </hero>

// <tune>
fn tune() -> impl IntoView {
    view! {
        <div class="flex flex-col items-center gap-4 text-2xl font-medium">
            <EraseText radius=70.0 restore=600 text="A big eraser, quick to forgive" />
            <EraseText restore=0 text="Gone for good once rubbed out" />
        </div>
    }
}
// </tune>
