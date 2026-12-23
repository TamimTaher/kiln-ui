use crate::site::Doc;
use crate::ui::drop_cap_text::DropCapText;
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "drop-cap-text",
    group: "Entrance",
    title: "Drop Cap Text",
    icon: crate::icons::NAV_PROSE,
    summary: "A paragraph that opens with a large first letter dropping into place, the words after it following in.",
    intro: "Drop Cap Text sets a paragraph the way a book opens a chapter: the first letter is several lines tall and the text wraps around it. The letter drops in from just above, then the words fade in after it in reading order. Use it for the first paragraph of an article, a story or an about page. The cap is a floated span sized in line heights, and the motion is CSS keyframes delayed word by word. With reduced motion the paragraph is simply there.",
    file: "src/ui/drop_cap_text.rs",
    source: include_str!("../ui/drop_cap_text.rs"),
    depends: &[],
    extra_files: &[("src/ui/text_fx.rs", include_str!("../ui/text_fx.rs"))],
    crates: &["cargo add leptos --features csr", crate::site::TEXT_WEB],
    usage: "use crate::ui::drop_cap_text::DropCapText;

view! { <p><DropCapText text=\"Once upon a time, in a codebase far away…\" /></p> }",
    a11y: "Screen readers read the paragraph once as plain text, from a visually hidden copy, so the first letter is never read apart from its word. The visible copy is hidden from them.",
    keys: &[],
    demos: &[
        ("lines", "Lines", "`lines` is how many lines tall the letter stands, 3 by default. Two suits a short paragraph or a narrow column."),
    ],
    demo_source: include_str!("drop_cap_text.rs"),
    render,
    api: &[
        (
            "DropCapText",
            &[
                ("text", "String", "required", "The text."),
                ("lines", "u32", "3", "How many lines tall the first letter stands."),
                ("stagger", "Option<u32>", "25", "The time between one word fading in and the next, in milliseconds."),
                ("trigger", "Trigger", "View", "When it plays: on Mount, or once it scrolls into View."),
                ("class", "String", "\"\"", "Extra classes for the root element."),
            ],
        ),
    ],
};

demos!(hero, lines);

// <hero>
fn hero() -> impl IntoView {
    view! {
        <p class="max-w-md text-start leading-relaxed">
            <DropCapText text="Every good interface begins the same way: someone decides that a detail nobody asked about is worth getting right, and then gets it right." />
        </p>
    }
}
// </hero>

// <lines>
fn lines() -> impl IntoView {
    view! {
        <p class="max-w-xs text-start text-sm leading-relaxed text-muted-foreground">
            <DropCapText lines=2 text="Small columns want a smaller cap. Two lines keep the opening letter from crowding the words beside it." />
        </p>
    }
}
// </lines>
