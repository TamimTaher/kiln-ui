use crate::site::Doc;
use crate::ui::anagram_text::AnagramText;
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "anagram-text",
    group: "Cycling",
    title: "Anagram Text",
    icon: crate::icons::NAV_PROSE,
    summary: "One set of letters that keeps rearranging itself into the next anagram, each letter sliding to its new place.",
    intro: "Anagram Text spells one word, then moves the same letters around to spell another, and another: listen, silent, enlist. No letter is swapped out; each slides along the line to where the next word needs it. Give it words that are anagrams of one another. Use it for wordplay in a headline, a logo that hides a second reading, or a puzzle's reveal. It needs a monospace face, which it sets itself, since every letter moves by whole character widths. The moves are CSS transitions. With reduced motion the letters change places at once.",
    file: "src/ui/anagram_text.rs",
    source: include_str!("../ui/anagram_text.rs"),
    depends: &[],
    extra_files: &[("src/ui/text_fx.rs", include_str!("../ui/text_fx.rs"))],
    crates: &["cargo add leptos --features csr", crate::site::TEXT_WEB],
    usage: "use crate::ui::anagram_text::AnagramText;

view! { <AnagramText words=vec![\"listen\", \"silent\", \"enlist\"] /> }",
    a11y: "Screen readers read every word once, as a list, from a visually hidden copy; the moving letters are hidden from them.",
    keys: &[],
    demos: &[
        ("pace", "Pace", "`duration` is how long each word stays before the letters move again, 2600 ms by default. A phrase works too, as long as every entry uses the same letters."),
    ],
    demo_source: include_str!("anagram_text.rs"),
    render,
    api: &[
        (
            "AnagramText",
            &[
                ("words", "Vec<&'static str>", "required", "Anagrams of one another, shown in turn from the first."),
                ("duration", "u32", "2600", "How long each word stays, in milliseconds."),
                ("class", "String", "\"\"", "Extra classes for the root element."),
            ],
        ),
        (
            "arrange",
            &[
                ("letters, word", "&[char], &str", "required", "Returns the slot each letter moves to, to spell the word."),
            ],
        ),
    ],
};

demos!(hero, pace);

// <hero>
fn hero() -> impl IntoView {
    view! {
        <p class="text-4xl font-semibold">
            <AnagramText words=vec!["listen", "silent", "enlist", "tinsel"] />
        </p>
    }
}
// </hero>

// <pace>
fn pace() -> impl IntoView {
    view! {
        <p class="text-2xl">
            <AnagramText duration=4000 words=vec!["dormitory", "dirtyroom"] />
        </p>
    }
}
// </pace>
