use crate::site::Doc;
use crate::ui::flip_words::FlipWords;
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "flip-words",
    group: "Cycling",
    title: "Flip Words",
    icon: crate::icons::NAV_PROSE,
    summary: "Words flip in place one after another, the next rising in letter by letter, when a headline's key word should keep changing.",
    intro: "Flip Words swaps one word of a sentence for the next, again and again: the outgoing word lifts away, grows and blurs while the next one rises in letter by letter. It holds the width of its widest word, so the sentence around it never moves, and it pauses while the pointer is over it. Use it for the one word of a headline that changes: what a product is for, who it's for, how it feels. To roll words up and down like a slot machine, use Rotating Text; to type them out, Typing Text; to animate the box around the word as well, Container Text Flip. A small timer counts the turns and CSS keyframe animations the component carries move the letters, with no animation library; with reduced motion the words swap in place.",
    file: "src/ui/flip_words.rs",
    source: include_str!("../ui/flip_words.rs"),
    depends: &[],
    extra_files: &[("src/ui/text_fx.rs", include_str!("../ui/text_fx.rs"))],
    crates: &["cargo add leptos --features csr", crate::site::TEXT_WEB],
    usage: r#"use crate::ui::flip_words::FlipWords;

view! {
    <p>"Build " <FlipWords words=vec!["better", "faster", "beautiful"] /> " websites"</p>
}"#,
    a11y: "Screen readers read every word once, as a list (better, faster, beautiful), from a visually hidden copy; the flipping letters are hidden from them, so they never hear a word change mid-sentence. The words stop while the pointer is over them, for anyone reading slowly, and with reduced motion they swap without moving.",
    keys: &[],
    demos: &[
        ("phrases", "Phrases", "A word can be a few words. Every one is laid out in the same place, unseen, so the widest holds the space: in a centered heading the shorter ones sit in its middle."),
        ("timing", "Timing", "`duration` is how long each word stays, 3000 ms by default, and `stagger` the time between one letter coming in and the next, 40 ms."),
    ],
    demo_source: include_str!("flip_words.rs"),
    render,
    api: &[
        (
            "FlipWords",
            &[
                ("words", "Vec<&'static str>", "required", "The words, shown in turn from the first; a word may be a few words."),
                ("duration", "u32", "3000", "How long each word stays, in milliseconds."),
                ("stagger", "Option<u32>", "40", "The time between one letter coming in and the next, in milliseconds."),
                ("class", "String", "\"\"", "Extra classes for the root span."),
            ],
        ),
        (
            "CSS variables",
            &[
                ("--flip-words-stagger", "time", "40ms", "The time between one letter coming in and the next."),
                ("--flip-words-x", "length", "0.4em", "How far the outgoing word drifts sideways, mirrored for right-to-left text."),
            ],
        ),
    ],
};

demos!(hero, phrases, timing);

// <hero>
fn hero() -> impl IntoView {
    view! {
        <p class="text-center text-3xl tracking-tight">
            "Build "
            <FlipWords class="font-semibold text-primary" words=vec!["better", "faster", "calmer", "beautiful"] />
            " websites"
        </p>
    }
}
// </hero>

// <phrases>
fn phrases() -> impl IntoView {
    view! {
        <h2 class="max-w-md text-balance text-center text-3xl font-semibold tracking-tight">
            "Your next "
            <FlipWords class="text-muted-foreground" words=vec!["design system", "landing page", "dashboard"] />
            " starts here."
        </h2>
    }
}
// </phrases>

// <timing>
fn timing() -> impl IntoView {
    view! {
        <dl class="grid grid-cols-[auto_auto] items-baseline gap-x-6 gap-y-3 text-2xl">
            <dt class="text-sm text-muted-foreground">"Quick"</dt>
            <dd><FlipWords duration=1500 stagger=20u32 words=vec!["one", "two", "three"] /></dd>
            <dt class="text-sm text-muted-foreground">"Slow"</dt>
            <dd><FlipWords duration=4000 stagger=90u32 words=vec!["patience", "deliberate", "unhurried"] /></dd>
        </dl>
    }
}
// </timing>
