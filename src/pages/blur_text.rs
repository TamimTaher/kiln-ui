use crate::site::Doc;
use crate::ui::blur_text::{BlurBy, BlurFrom, BlurText};
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "blur-text",
    group: "Entrance",
    title: "Blur Text",
    icon: crate::icons::NAV_PROSE,
    summary: "Words come into focus one at a time, each fading in from a soft blur, when a headline should arrive as the page scrolls to it.",
    intro: "Blur Text brings a line in word by word: each word fades in from a soft blur and a small drop, one after the other, so the sentence reads itself onto the page. It plays once, when the text scrolls into view. Use it for a hero headline or a section title that should land with a little ceremony. For words that appear without the blur, as if spoken, use Splitting Text; to type a line out, Typing Text. The motion is a CSS keyframe animation the component carries with it, delayed for each word by its place in the line, with no animation library. With reduced motion the text is simply there.",
    file: "src/ui/blur_text.rs",
    source: include_str!("../ui/blur_text.rs"),
    depends: &[],
    extra_files: &[("src/ui/text_fx.rs", include_str!("../ui/text_fx.rs"))],
    crates: &["cargo add leptos --features csr", crate::site::TEXT_WEB],
    usage: r#"use crate::ui::blur_text::BlurText;

view! {
    <h1>
        <BlurText text="Components that make every launch feel effortless." />
    </h1>
}"#,
    a11y: "Screen readers read the whole line once, as plain text: the animated words are hidden from them, and a visually hidden copy carries the sentence. Words wrap whole, and the line keeps its direction on a right-to-left page. With reduced motion every word is in place from the start.",
    keys: &[],
    demos: &[
        ("characters", "Characters", "`by` set to Characters animates each character instead of each word, with a shorter stagger by default (40 ms rather than 150 ms), for a short word or a title that should shimmer into place. Words still wrap whole: a line never breaks in the middle of one."),
        ("direction", "Direction", "`direction` is where each word comes in from: Top, the default, drops it in from just above; Bottom raises it from just below."),
        ("timing", "Timing", "`duration` is how long one word takes to come into focus, 700 ms by default, and `stagger` the time between one word and the next. A short duration and stagger suit a small label; a long one, a hero line read slowly."),
    ],
    demo_source: include_str!("blur_text.rs"),
    render,
    api: &[
        (
            "BlurText",
            &[
                ("text", "String", "required", "The text."),
                ("by", "BlurBy", "Words", "What animates in: whole words, or each character."),
                ("direction", "BlurFrom", "Top", "Where each word or character comes in from."),
                ("duration", "Option<u32>", "700", "How long one word or character takes to come into focus, in milliseconds."),
                ("stagger", "Option<u32>", "150 / 40", "The time between one and the next, in milliseconds: 150 for words, 40 for characters."),
                ("trigger", "Trigger", "View", "When it plays: on Mount, or once it scrolls into View."),
                ("on_complete", "Option<Callback<()>>", "None", "Called once the last word or character is in focus."),
                ("class", "String", "\"\"", "Extra classes for the root span."),
            ],
        ),
        (
            "CSS variables",
            &[
                ("--blur-text-duration", "time", "700ms", "One word's fade into focus."),
                ("--blur-text-y", "length", "-0.5em", "How far each word drops in from."),
            ],
        ),
    ],
};

demos!(hero, characters, direction, timing);

// <hero>
fn hero() -> impl IntoView {
    view! {
        <p class="max-w-xl text-balance text-center text-3xl font-semibold tracking-tight">
            <BlurText text="Components that make every launch feel effortless." />
        </p>
    }
}
// </hero>

// <characters>
fn characters() -> impl IntoView {
    view! {
        <p class="text-4xl font-semibold tracking-tight">
            <BlurText by=BlurBy::Characters text="Hello, world" />
        </p>
    }
}
// </characters>

// <direction>
fn direction() -> impl IntoView {
    view! {
        <div class="flex flex-col items-center gap-4 text-center">
            <p class="text-2xl font-semibold tracking-tight">
                <BlurText direction=BlurFrom::Top text="Dropping in from above" />
            </p>
            <p class="text-2xl font-semibold tracking-tight">
                <BlurText direction=BlurFrom::Bottom text="Rising from below" />
            </p>
        </div>
    }
}
// </direction>

// <timing>
fn timing() -> impl IntoView {
    view! {
        <div class="flex flex-col items-center gap-4 text-center">
            <p class="text-sm text-muted-foreground">
                <BlurText duration=400u32 stagger=60u32 text="Quick, for a short label" />
            </p>
            <p class="text-2xl font-semibold tracking-tight">
                <BlurText duration=1200u32 stagger=300u32 text="Slow and deliberate, for a hero" />
            </p>
        </div>
    }
}
// </timing>
