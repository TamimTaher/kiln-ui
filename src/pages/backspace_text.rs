use crate::site::Doc;
use crate::ui::backspace_text::BackspaceText;
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "backspace-text",
    group: "Cycling",
    title: "Backspace Text",
    icon: crate::icons::NAV_PROSE,
    summary: "Types a phrase, holds it, deletes it a character at a time and types the next, again and again.",
    intro: "Backspace Text is a typewriter that changes its mind: it types a phrase, lets it stand, backspaces it away and types the next one. It keeps room for its longest phrase, so the words before it never move. Use it at the end of a headline that has several endings, or in a search field's placeholder. For a single line typed once, use Typing Text; for words that swap whole, Flip Words. A timer does the typing. With reduced motion each phrase appears and leaves whole.",
    file: "src/ui/backspace_text.rs",
    source: include_str!("../ui/backspace_text.rs"),
    depends: &[],
    extra_files: &[("src/ui/text_fx.rs", include_str!("../ui/text_fx.rs"))],
    crates: &["cargo add leptos --features csr", crate::site::TEXT_WEB],
    usage: "use crate::ui::backspace_text::BackspaceText;

view! { <p>\"Search for \" <BackspaceText texts=vec![\"invoices\", \"customers\", \"refunds\"] /></p> }",
    a11y: "Screen readers read every phrase once, as a list, from a visually hidden copy; the typing and the caret are hidden from them, so they never hear half a word.",
    keys: &[],
    demos: &[
        ("timing", "Timing", "`speed` is the time per character, typed or deleted, 70 ms by default; `hold` is how long a finished phrase stands, 1600 ms. `cursor` false leaves the caret out."),
    ],
    demo_source: include_str!("backspace_text.rs"),
    render,
    api: &[
        (
            "BackspaceText",
            &[
                ("texts", "Vec<&'static str>", "required", "The phrases, typed in turn from the first."),
                ("speed", "u32", "70", "The time per character, typed or deleted, in milliseconds."),
                ("hold", "u32", "1600", "How long a finished phrase stands, in milliseconds."),
                ("cursor", "bool", "true", "Whether the caret shows."),
                ("class", "String", "\"\"", "Extra classes for the root element."),
            ],
        ),
    ],
};

demos!(hero, timing);

// <hero>
fn hero() -> impl IntoView {
    view! {
        <p class="text-3xl font-semibold tracking-tight">
            "We build "
            <BackspaceText class="text-muted-foreground" texts=vec!["websites.", "design systems.", "dashboards."] />
        </p>
    }
}
// </hero>

// <timing>
fn timing() -> impl IntoView {
    view! {
        <p class="font-mono text-lg">
            "$ "
            <BackspaceText hold=900 speed=40 texts=vec!["cargo build", "cargo test", "cargo run"] />
        </p>
    }
}
// </timing>
