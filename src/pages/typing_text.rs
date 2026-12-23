use crate::site::Doc;
use crate::ui::typing_text::TypingText;
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "typing-text",
    group: "Entrance",
    title: "Typing Text",
    icon: crate::icons::NAV_PROSE,
    summary: "A line typed out one character at a time behind a blinking caret, without moving the text around it.",
    intro: "Typing Text types a line out the way a person would, a character at a time, with a caret that leads the way and blinks when it rests. The untyped part of the line keeps its place, invisible, so a paragraph doesn't re-wrap as the words arrive. Use it for a hero line, a prompt in a demo, or a quote that should be read at typing speed. To type and delete several phrases in turn, use Backspace Text; for a whole terminal, Terminal Text. A timer adds the characters once the line is in view. With reduced motion the line is simply there.",
    file: "src/ui/typing_text.rs",
    source: include_str!("../ui/typing_text.rs"),
    depends: &[],
    extra_files: &[("src/ui/text_fx.rs", include_str!("../ui/text_fx.rs"))],
    crates: &["cargo add leptos --features csr", crate::site::TEXT_WEB],
    usage: "use crate::ui::typing_text::TypingText;

view! { <p><TypingText text=\"Hello there. Let me type that out for you.\" /></p> }",
    a11y: "Screen readers read the whole line once from a visually hidden copy, never a character at a time; the typed copy and the caret are hidden from them.",
    keys: &[],
    demos: &[
        ("speed", "Speed and Caret", "`speed` is the time per character, 55 ms by default, and `delay` the wait before the first one. `cursor` false leaves the caret out."),
    ],
    demo_source: include_str!("typing_text.rs"),
    render,
    api: &[
        (
            "TypingText",
            &[
                ("text", "String", "required", "The text."),
                ("speed", "u32", "55", "The time per character, in milliseconds."),
                ("delay", "u32", "0", "The wait before the first character, in milliseconds."),
                ("cursor", "bool", "true", "Whether the caret shows."),
                ("trigger", "Trigger", "View", "When it plays: on Mount, or once it scrolls into View."),
                ("on_complete", "Option<Callback<()>>", "None", "Called once the last character is typed."),
                ("class", "String", "\"\"", "Extra classes for the root element."),
            ],
        ),
    ],
};

demos!(hero, speed);

// <hero>
fn hero() -> impl IntoView {
    view! {
        <p class="max-w-md text-center text-2xl font-medium tracking-tight">
            <TypingText text="Type once, land everywhere your users are." />
        </p>
    }
}
// </hero>

// <speed>
fn speed() -> impl IntoView {
    view! {
        <div class="flex flex-col items-center gap-3 text-lg">
            <p class="font-mono"><TypingText speed=110 text="slow and deliberate" /></p>
            <p class="text-muted-foreground"><TypingText cursor=false delay=600 speed=25 text="quick, and without a caret" /></p>
        </div>
    }
}
// </speed>
