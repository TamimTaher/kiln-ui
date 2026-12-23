use crate::site::Doc;
use crate::ui::typing_indicator_text::TypingIndicatorText;
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "typing-indicator-text",
    group: "Decorative",
    title: "Typing Indicator Text",
    icon: crate::icons::NAV_PROSE,
    summary: "Someone is typing: a name and three dots that bounce in turn, for the moment before a message arrives.",
    intro: "Typing Indicator Text is the line a chat shows while the other side writes: a few words, Mira is typing, and three dots that hop one after another. Without words it is just the dots, for inside a message bubble. Use it in a conversation, under an assistant's avatar while it thinks, or wherever a reply is on its way. Show it while something is being composed and remove it when the message lands. The dots are CSS; with reduced motion they fade in turn instead of hopping.",
    file: "src/ui/typing_indicator_text.rs",
    source: include_str!("../ui/typing_indicator_text.rs"),
    depends: &[],
    extra_files: &[],
    crates: &["cargo add leptos --features csr"],
    usage: "use crate::ui::typing_indicator_text::TypingIndicatorText;

view! { <TypingIndicatorText text=\"Mira is typing\" /> }",
    a11y: "It is a polite status: screen readers announce the words when it appears, or Typing when there are none, and never the dots. Because it announces itself, show it once per reply, not on every keystroke.",
    keys: &[],
    demos: &[
        ("bubble", "In a Bubble", "With no `text` it is three dots alone, sized by the font size around it, and announced as Typing. Here it stands in for the reply that is being written."),
    ],
    demo_source: include_str!("typing_indicator_text.rs"),
    render,
    api: &[
        (
            "TypingIndicatorText",
            &[
                ("text", "String", "\"\"", "Who is typing, in words. Without it only the dots show."),
                ("label", "String", "\"Typing\"", "What screen readers hear when there are no words."),
                ("class", "String", "\"\"", "Extra classes for the root element."),
            ],
        ),
    ],
};

demos!(hero, bubble);

// <hero>
fn hero() -> impl IntoView {
    view! { <TypingIndicatorText class="text-lg text-muted-foreground" text="Mira is typing" /> }
}
// </hero>

// <bubble>
fn bubble() -> impl IntoView {
    view! {
        <div class="flex w-full max-w-xs flex-col gap-3 text-sm">
            <p class="self-end rounded-2xl rounded-ee-sm bg-primary px-4 py-2.5 text-primary-foreground">"Are we still on for Friday?"</p>
            <p class="self-start rounded-2xl rounded-es-sm bg-muted px-4 py-3"><TypingIndicatorText class="text-base" /></p>
        </div>
    }
}
// </bubble>
