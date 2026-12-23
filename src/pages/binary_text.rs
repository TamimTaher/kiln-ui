use crate::site::Doc;
use crate::ui::binary_text::BinaryText;
use crate::ui::text_fx::Trigger;
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "binary-text",
    group: "Decode",
    title: "Binary Text",
    icon: crate::icons::NAV_PROSE,
    summary: "A run of flickering ones and zeros that resolves into your text, one character at a time.",
    intro: "Binary Text starts as noise: a line of ones and zeros, as long as your text, flickering. Then the characters lock in from the start of the line, each bit giving way to the letter it was hiding, until the whole text has been read out of the stream. Use it for a technical product's headline, a loading line that ends in a result, or a reveal that should feel computed. A timer redraws the bits and resolves the letters once the text is in view. With reduced motion the text is simply there.",
    file: "src/ui/binary_text.rs",
    source: include_str!("../ui/binary_text.rs"),
    depends: &[],
    extra_files: &[("src/ui/text_fx.rs", include_str!("../ui/text_fx.rs"))],
    crates: &["cargo add leptos --features csr", crate::site::TEXT_WEB],
    usage: "use crate::ui::binary_text::BinaryText;

view! { <BinaryText text=\"Hello, operator.\" /> }",
    a11y: "Screen readers read the text once, from a visually hidden copy; the flickering bits are hidden from them.",
    keys: &[],
    demos: &[
        ("timing", "Timing", "`speed` is the time between redraws, 45 ms by default; `hold` is how many redraws each character takes to lock in, and `lead` how many pass before the first one does. A long lead lets the noise run a while."),
    ],
    demo_source: include_str!("binary_text.rs"),
    render,
    api: &[
        (
            "BinaryText",
            &[
                ("text", "String", "required", "The text."),
                ("speed", "u32", "45", "The time between redraws, in milliseconds."),
                ("hold", "usize", "2", "How many redraws each character takes to lock in."),
                ("lead", "usize", "12", "How many redraws pass before the first character locks in."),
                ("trigger", "Trigger", "View", "When it plays: on Mount, or once it scrolls into View."),
                ("class", "String", "\"\"", "Extra classes for the root element."),
            ],
        ),
    ],
};

demos!(hero, timing);

// <hero>
fn hero() -> impl IntoView {
    view! {
        <p class="font-mono text-3xl font-semibold">
            <BinaryText text="SIGNAL ACQUIRED" />
        </p>
    }
}
// </hero>

// <timing>
fn timing() -> impl IntoView {
    view! {
        <p class="font-mono text-lg text-muted-foreground">
            <BinaryText hold=4 lead=30 text="decoded slowly, after a long wait" trigger=Trigger::Mount />
        </p>
    }
}
// </timing>
