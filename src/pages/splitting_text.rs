use crate::site::Doc;
use crate::ui::splitting_text::{SplitBy, SplitFrom, SplittingText};
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "splitting-text",
    group: "Entrance",
    title: "Splitting Text",
    icon: crate::icons::NAV_PROSE,
    summary: "Characters, words or lines slide into place one after another, when a headline should assemble itself as the page loads.",
    intro: "Splitting Text breaks a line into characters, words or lines and slides each one into place after the last: from the end of the line by default, or from its start, above or below. It plays once, as soon as the page shows it or when it scrolls into view, and a delay lets a second line wait for the first. Use it for a hero headline, a section title or a few short lines that should assemble themselves. For words that come into focus from a blur, use Blur Text; for words that arrive at the pace of speech, Writing Text; for letters that unfold, Paper Fold Text. The motion is one CSS keyframe animation the component carries, delayed for each piece by its place in the text, with no animation library. With reduced motion the text is simply there.",
    file: "src/ui/splitting_text.rs",
    source: include_str!("../ui/splitting_text.rs"),
    depends: &[],
    extra_files: &[("src/ui/text_fx.rs", include_str!("../ui/text_fx.rs"))],
    crates: &["cargo add leptos --features csr", crate::site::TEXT_WEB],
    usage: r#"use crate::ui::splitting_text::SplittingText;

view! {
    <h1><SplittingText text="Every letter finds its place" /></h1>
}"#,
    a11y: "Screen readers read the whole text once, as plain text: the moving pieces are hidden from them, and a visually hidden copy carries it. Words wrap whole, never between two of their characters, and the line keeps its direction on a right-to-left page. With reduced motion everything is in place from the start.",
    keys: &[],
    demos: &[
        ("sequence", "Sequence", "A headline by characters, then its subtitle by words: `by` set to Words slides in each word whole, and `delay` (900 ms here) holds the subtitle back until the headline has landed. `direction` set to Bottom raises the words from below."),
        ("lines", "Lines", "`by` set to Lines slides in each line of the text, split at its line breaks (`\\n`), 300 ms apart by default. Here `direction` set to Start brings them in from the start of the line."),
        ("direction", "Direction", "`direction` is where each piece comes from: End, the default, is the end of the line; then Start, Top and Bottom. Start and End follow the text's own direction, so in Arabic or Hebrew End is the left."),
    ],
    demo_source: include_str!("splitting_text.rs"),
    render,
    api: &[
        (
            "SplittingText",
            &[
                ("text", "String", "required", "The text. Its line breaks are kept."),
                ("by", "SplitBy", "Characters", "What slides in on its own: Characters, Words or Lines."),
                ("direction", "SplitFrom", "End", "Where each one slides in from: End, Start, Top or Bottom."),
                ("duration", "Option<u32>", "700", "How long one character, word or line takes to slide in, in milliseconds."),
                ("stagger", "Option<u32>", "50 / 200 / 300", "The time between one and the next, in milliseconds: 50 for characters, 200 for words, 300 for lines."),
                ("delay", "Option<u32>", "0", "The wait before the first one slides in, in milliseconds."),
                ("trigger", "Trigger", "Mount", "When it plays: on Mount, or once it scrolls into View."),
                ("on_complete", "Option<Callback<()>>", "None", "Called once the last character, word or line is in place."),
                ("class", "String", "\"\"", "Extra classes for the root span."),
            ],
        ),
        (
            "CSS variables",
            &[
                ("--splitting-text-distance", "length", "1.5em", "How far each unit slides in from."),
                ("--splitting-text-duration", "time", "700ms", "One unit's slide."),
                ("--splitting-text-filter", "filter", "none", "A filter each unit starts from, cleared as it lands; `blur(8px)` for a soft start."),
            ],
        ),
    ],
};

demos!(hero, sequence, lines, direction);

// <hero>
fn hero() -> impl IntoView {
    view! {
        <p class="text-4xl font-semibold tracking-tight">
            <SplittingText text="Every letter finds its place" />
        </p>
    }
}
// </hero>

// <sequence>
fn sequence() -> impl IntoView {
    view! {
        <div class="flex max-w-md flex-col items-center gap-2 text-center">
            <h3 class="text-3xl font-semibold tracking-tight">
                <SplittingText text="Introducing Splitting Text" />
            </h3>
            <p class="text-balance text-muted-foreground">
                <SplittingText by=SplitBy::Words delay=900u32 direction=SplitFrom::Bottom text="Characters, words or lines, each sliding in after the last." />
            </p>
        </div>
    }
}
// </sequence>

// <lines>
fn lines() -> impl IntoView {
    view! {
        <p class="text-center text-3xl font-semibold tracking-tight">
            <SplittingText by=SplitBy::Lines direction=SplitFrom::Start text="Plan it.\nBuild it.\nShip it." />
        </p>
    }
}
// </lines>

// <direction>
fn direction() -> impl IntoView {
    view! {
        <div class="flex flex-col items-center gap-3 text-2xl font-semibold tracking-tight">
            <SplittingText direction=SplitFrom::Start text="From the start" />
            <SplittingText direction=SplitFrom::Top text="From above" />
            <SplittingText direction=SplitFrom::Bottom text="From below" />
        </div>
    }
}
// </direction>
