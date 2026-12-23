use crate::site::Doc;
use crate::ui::writing_text::WritingText;
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "writing-text",
    group: "Entrance",
    title: "Writing Text",
    icon: crate::icons::NAV_PROSE,
    summary: "Words arrive at the pace of speech: each one eases in, and a long word holds the line a little longer than a short one.",
    intro: "Writing Text brings a sentence in the way it would be said aloud. Each word fades up into place, and the wait before the next one depends on how long the word was, so the line has the rhythm of someone talking, not a metronome. Use it for a quote, a welcome line or anything that should feel spoken. Each word's delay is worked out from the letters before it and the motion is one CSS keyframe animation. With reduced motion the text is simply there.",
    file: "src/ui/writing_text.rs",
    source: include_str!("../ui/writing_text.rs"),
    depends: &[],
    extra_files: &[("src/ui/text_fx.rs", include_str!("../ui/text_fx.rs"))],
    crates: &["cargo add leptos --features csr", crate::site::TEXT_WEB],
    usage: "use crate::ui::writing_text::WritingText;

view! { <p><WritingText text=\"Take a breath. This will only take a moment.\" /></p> }",
    a11y: "Screen readers read the sentence once as plain text from a visually hidden copy; the arriving words are hidden from them. Words wrap as usual.",
    keys: &[],
    demos: &[
        ("pace", "Pace", "`pace` is the time each letter of a word adds before the next word, 45 ms by default. A higher pace is a slower speaker."),
    ],
    demo_source: include_str!("writing_text.rs"),
    render,
    api: &[
        (
            "WritingText",
            &[
                ("text", "String", "required", "The text."),
                ("pace", "u32", "45", "The time each letter of a word adds before the next word, in milliseconds."),
                ("trigger", "Trigger", "View", "When it plays: on Mount, or once it scrolls into View."),
                ("on_complete", "Option<Callback<()>>", "None", "Called once the last word is in place."),
                ("class", "String", "\"\"", "Extra classes for the root element."),
            ],
        ),
        (
            "delays",
            &[
                ("text, pace", "&str, u32", "required", "Returns each word's wait, in milliseconds."),
            ],
        ),
    ],
};

demos!(hero, pace);

// <hero>
fn hero() -> impl IntoView {
    view! {
        <p class="max-w-lg text-balance text-center text-2xl font-medium tracking-tight">
            <WritingText text="Good software is mostly a long conversation with the people who use it." />
        </p>
    }
}
// </hero>

// <pace>
fn pace() -> impl IntoView {
    view! {
        <div class="flex flex-col items-center gap-3 text-center">
            <p class="text-sm text-muted-foreground"><WritingText pace=20 text="Quickly now, there's no time to lose." /></p>
            <p class="text-xl font-medium"><WritingText pace=90 text="Slowly. Deliberately. Unmistakably." /></p>
        </div>
    }
}
// </pace>
