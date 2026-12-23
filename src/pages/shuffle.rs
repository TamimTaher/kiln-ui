use crate::site::Doc;
use crate::ui::shuffle::Shuffle;
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "shuffle",
    group: "Decode",
    title: "Shuffle",
    icon: crate::icons::NAV_PROSE,
    summary: "Each letter spins through a strip of random ones and lands on its own, the line settling from start to end.",
    intro: "Shuffle lands a line the way a row of slot reels lands: behind every character runs a short strip of random letters, and the strip rolls past until the real one clicks into place, each reel stopping a moment after the one before. Capitals shuffle through capitals and digits through digits, so the line keeps its shape while it spins. Use it for a title, a code, a score or a name being announced. The strips are drawn once and rolled by one CSS keyframe animation; with `hover` they roll again whenever the pointer comes back. With reduced motion the text is simply there.",
    file: "src/ui/shuffle.rs",
    source: include_str!("../ui/shuffle.rs"),
    depends: &[],
    extra_files: &[("src/ui/text_fx.rs", include_str!("../ui/text_fx.rs"))],
    crates: &["cargo add leptos --features csr", crate::site::TEXT_WEB],
    usage: "use crate::ui::shuffle::Shuffle;

view! { <h2><Shuffle text=\"Jackpot\" /></h2> }",
    a11y: "Screen readers read the text once, from a visually hidden copy; the spinning strips are hidden from them.",
    keys: &[],
    demos: &[
        ("rows", "Rows and Timing", "`rows` is how many random letters pass before the real one, 6 by default; `duration` is one reel's roll and `stagger` the time between one reel stopping and the next."),
    ],
    demo_source: include_str!("shuffle.rs"),
    render,
    api: &[
        (
            "Shuffle",
            &[
                ("text", "String", "required", "The text."),
                ("rows", "usize", "6", "How many random letters pass before the real one."),
                ("duration", "Option<u32>", "900", "How long one reel rolls, in milliseconds."),
                ("stagger", "Option<u32>", "45", "The time between one reel and the next, in milliseconds."),
                ("hover", "bool", "false", "Rolls again each time the pointer enters."),
                ("trigger", "Trigger", "View", "When it plays: on Mount, or once it scrolls into View."),
                ("class", "String", "\"\"", "Extra classes for the root element."),
            ],
        ),
    ],
};

demos!(hero, rows);

// <hero>
fn hero() -> impl IntoView {
    view! {
        <p class="text-5xl font-bold uppercase tracking-tight">
            <Shuffle hover=true text="Shuffle" />
        </p>
    }
}
// </hero>

// <rows>
fn rows() -> impl IntoView {
    view! {
        <p class="font-mono text-2xl font-semibold">
            <Shuffle duration=1600u32 rows=14 stagger=90u32 text="ORDER 48-2206" />
        </p>
    }
}
// </rows>
