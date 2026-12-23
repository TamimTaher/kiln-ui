use crate::site::Doc;
use crate::ui::text_generate_effect::TextGenerateEffect;
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "text-generate-effect",
    group: "Entrance",
    title: "Text Generate Effect",
    icon: crate::icons::NAV_PROSE,
    summary: "Words appear one by one and sharpen into focus, as if being generated, when an AI reply should feel written as people watch.",
    intro: "Text Generate Effect shows a text word after word in quick succession, like a reply coming from a model: each word appears at once where it stands, still soft, then slowly sharpens into focus. Nothing moves, so the paragraph keeps its shape from the first word to the last. Use it for an assistant's reply, a generated summary or a paragraph under a hero. For a headline whose words drop in through a heavier blur, use Blur Text; for a sentence that arrives at the pace of speech, Writing Text; to type a line out a character at a time, Typing Text. The motion is a CSS keyframe animation the component carries, each word's opacity running ahead of its blur, delayed by its place in the text, with no animation library. With reduced motion the text is simply there.",
    file: "src/ui/text_generate_effect.rs",
    source: include_str!("../ui/text_generate_effect.rs"),
    depends: &[],
    extra_files: &[("src/ui/text_fx.rs", include_str!("../ui/text_fx.rs"))],
    crates: &["cargo add leptos --features csr", crate::site::TEXT_WEB],
    usage: r#"use crate::ui::text_generate_effect::TextGenerateEffect;

view! {
    <p><TextGenerateEffect text="Each word appears in turn, then comes into focus." /></p>
}"#,
    a11y: "Screen readers read the whole text once, as plain text: the appearing words are hidden from them, and a visually hidden copy carries it. Words wrap as usual, line breaks are kept, and the text keeps its direction on a right-to-left page. With reduced motion every word is there and sharp from the start.",
    keys: &[],
    demos: &[
        ("chat", "Chat", "In a reply bubble, a shorter `duration` (600 ms) and `stagger` (40 ms) keep pace with a quick read. The bubble has its final size from the start: every word is already in place, just not yet shown."),
        ("fade", "Fade", "`blur` false leaves out the blur, so each word only fades in."),
    ],
    demo_source: include_str!("text_generate_effect.rs"),
    render,
    api: &[
        (
            "TextGenerateEffect",
            &[
                ("text", "String", "required", "The text. Its line breaks are kept."),
                ("blur", "bool", "true", "Whether each word comes into focus from a blur; false only fades it in."),
                ("duration", "Option<u32>", "1000", "How long one word takes to come into focus, in milliseconds; it's there in the first half, sharp by the end."),
                ("stagger", "Option<u32>", "80", "The time between one word appearing and the next, in milliseconds."),
                ("trigger", "Trigger", "Mount", "When it plays: on Mount, or once it scrolls into View."),
                ("on_complete", "Option<Callback<()>>", "None", "Called once the last word is in focus."),
                ("class", "String", "\"\"", "Extra classes for the root span."),
            ],
        ),
        (
            "CSS variables",
            &[
                ("--text-generate-effect-blur", "length", "8px", "The blur each word starts from."),
                ("--text-generate-effect-duration", "time", "1000ms", "One word's focus."),
                ("--text-generate-effect-stagger", "time", "80ms", "The time between one word and the next."),
            ],
        ),
    ],
};

demos!(hero, chat, fade);

// <hero>
fn hero() -> impl IntoView {
    view! {
        <p class="max-w-xl text-balance text-center text-2xl font-medium tracking-tight">
            <TextGenerateEffect text="Building interfaces has never felt this smooth. Each word appears in turn, then comes into focus, as if it were being written for you." />
        </p>
    }
}
// </hero>

// <chat>
fn chat() -> impl IntoView {
    view! {
        <div class="flex w-full max-w-sm flex-col gap-3 text-sm">
            <p class="self-end rounded-2xl rounded-ee-sm bg-primary px-4 py-2.5 text-primary-foreground" dir="auto">
                "How do I keep a page fast?"
            </p>
            <p class="self-start rounded-2xl rounded-es-sm bg-muted px-4 py-2.5">
                <TextGenerateEffect
                    duration=600u32
                    stagger=40u32
                    text="Send less JavaScript, load images at the size they're shown, and measure on a slow phone before you ship."
                />
            </p>
        </div>
    }
}
// </chat>

// <fade>
fn fade() -> impl IntoView {
    view! {
        <p class="max-w-md text-balance text-center text-lg text-muted-foreground">
            <TextGenerateEffect blur=false text="Without the blur, each word simply fades in where it stands." />
        </p>
    }
}
// </fade>
