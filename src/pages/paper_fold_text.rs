use crate::site::Doc;
use crate::ui::paper_fold_text::PaperFoldText;
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "paper-fold-text",
    group: "Entrance",
    title: "Paper Fold Text",
    icon: crate::icons::NAV_PROSE,
    summary: "Letters unfold one after another, each swinging down from its top edge like a flap of paper.",
    intro: "Paper Fold Text opens a word letter by letter: each one starts folded flat against its top edge, in shadow, and swings down into the light. The fold runs along the word, so it reads like a row of flaps opening. Use it for a short title or a single word; a long sentence would take a while to unfold. Each letter turns in 3D on a CSS keyframe animation, delayed by its place. With reduced motion the text is simply there.",
    file: "src/ui/paper_fold_text.rs",
    source: include_str!("../ui/paper_fold_text.rs"),
    depends: &[],
    extra_files: &[("src/ui/text_fx.rs", include_str!("../ui/text_fx.rs"))],
    crates: &["cargo add leptos --features csr", crate::site::TEXT_WEB],
    usage: "use crate::ui::paper_fold_text::PaperFoldText;

view! { <h2><PaperFoldText text=\"Unfolded\" /></h2> }",
    a11y: "Screen readers read the text once as plain text from a visually hidden copy; the unfolding letters are hidden from them. Words wrap whole.",
    keys: &[],
    demos: &[
        ("stagger", "Stagger", "`stagger` is the time between one letter and the next, 55 ms by default; `duration` is one letter's swing. A long stagger opens the word like a slow fan."),
    ],
    demo_source: include_str!("paper_fold_text.rs"),
    render,
    api: &[
        (
            "PaperFoldText",
            &[
                ("text", "String", "required", "The text."),
                ("duration", "Option<u32>", "600", "How long one letter takes to unfold, in milliseconds."),
                ("stagger", "Option<u32>", "55", "The time between one letter and the next, in milliseconds."),
                ("trigger", "Trigger", "View", "When it plays: on Mount, or once it scrolls into View."),
                ("class", "String", "\"\"", "Extra classes for the root element."),
            ],
        ),
    ],
};

demos!(hero, stagger);

// <hero>
fn hero() -> impl IntoView {
    view! {
        <p class="text-5xl font-semibold tracking-tight">
            <PaperFoldText text="Unfold it" />
        </p>
    }
}
// </hero>

// <stagger>
fn stagger() -> impl IntoView {
    view! {
        <p class="text-3xl font-semibold tracking-tight">
            <PaperFoldText duration=900u32 stagger=120u32 text="One flap at a time" />
        </p>
    }
}
// </stagger>
