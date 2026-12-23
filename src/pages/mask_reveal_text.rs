use crate::site::Doc;
use crate::ui::mask_reveal_text::{MaskRevealText, RevealFrom};
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "mask-reveal-text",
    group: "Entrance",
    title: "Mask Reveal Text",
    icon: crate::icons::NAV_PROSE,
    summary: "Each word rises into view from behind an invisible edge, as if lifted out of the line below it.",
    intro: "Mask Reveal Text brings a line in word by word, each one sliding up from behind a mask: the word has its place from the start, and only its ink arrives. Nothing fades, so the entrance is crisp. Use it for a hero headline or a large quote. Each word sits in a clipped box and a CSS keyframe animation slides it into the box, delayed by its place in the line. With reduced motion the text is simply there.",
    file: "src/ui/mask_reveal_text.rs",
    source: include_str!("../ui/mask_reveal_text.rs"),
    depends: &[],
    extra_files: &[("src/ui/text_fx.rs", include_str!("../ui/text_fx.rs"))],
    crates: &["cargo add leptos --features csr", crate::site::TEXT_WEB],
    usage: "use crate::ui::mask_reveal_text::{MaskRevealText, RevealFrom};

view! { <h1><MaskRevealText text=\"Nothing to see, then everything.\" /></h1> }",
    a11y: "Screen readers read the line once as plain text from a visually hidden copy; the sliding words are hidden from them. Words wrap whole.",
    keys: &[],
    demos: &[
        ("from", "From Above", "`from` set to Top lowers each word into the line instead of raising it. `stagger` is the time between one word and the next, 70 ms by default."),
    ],
    demo_source: include_str!("mask_reveal_text.rs"),
    render,
    api: &[
        (
            "MaskRevealText",
            &[
                ("text", "String", "required", "The text."),
                ("from", "RevealFrom", "Bottom", "Which edge each word comes from behind: Bottom or Top."),
                ("duration", "Option<u32>", "700", "How long one word takes to arrive, in milliseconds."),
                ("stagger", "Option<u32>", "70", "The time between one word and the next, in milliseconds."),
                ("trigger", "Trigger", "View", "When it plays: on Mount, or once it scrolls into View."),
                ("class", "String", "\"\"", "Extra classes for the root element."),
            ],
        ),
    ],
};

demos!(hero, from);

// <hero>
fn hero() -> impl IntoView {
    view! {
        <p class="max-w-lg text-balance text-center text-4xl font-semibold tracking-tight">
            <MaskRevealText text="Lifted into place, one word at a time." />
        </p>
    }
}
// </hero>

// <from>
fn from() -> impl IntoView {
    view! {
        <p class="text-2xl font-semibold tracking-tight">
            <MaskRevealText from=RevealFrom::Top stagger=140u32 text="Lowered in, slowly" />
        </p>
    }
}
// </from>
