use crate::site::Doc;
use crate::ui::button::{Button, Variant};
use crate::ui::redact_text::RedactText;
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "redact-text",
    group: "Decode",
    title: "Redact Text",
    icon: crate::icons::NAV_PROSE,
    summary: "Text blacked out word by word, like a censored document, until a press pulls the bars away.",
    intro: "Redact Text hides a phrase under black bars, one per word, the way a released document hides a name. Press it and the bars slide off one after another and the words show; press again and they come back. Use it for a spoiler, an answer in a quiz, or a figure people should choose to see. It is a real button, so it works from the keyboard, and you can hold its state yourself to reveal it from elsewhere. The bars are CSS on each word. With reduced motion they appear and vanish at once.",
    file: "src/ui/redact_text.rs",
    source: include_str!("../ui/redact_text.rs"),
    depends: &[],
    extra_files: &[("src/ui/text_fx.rs", include_str!("../ui/text_fx.rs"))],
    crates: &["cargo add leptos --features csr", crate::site::TEXT_WEB],
    usage: "use crate::ui::redact_text::RedactText;

view! { <p>\"The winner is \" <RedactText text=\"the one you least expect\" /> \".\"</p> }",
    a11y: "It is a button with a pressed state. While redacted its words are hidden from screen readers and it announces itself as redacted text that can be revealed; once revealed it reads the words. Redaction here is visual only: the text is still in the page, so never use it for anything that is truly secret.",
    keys: &[("Enter", "Reveals the text, or redacts it again."), ("Space", "Reveals the text, or redacts it again.")],
    demos: &[
        ("controlled", "Controlled", "Pass a `revealed` signal to open and close it from outside: here one button declassifies two phrases at once. `color` sets the bars' color."),
    ],
    demo_source: include_str!("redact_text.rs"),
    render,
    api: &[
        (
            "RedactText",
            &[
                ("text", "String", "required", "The text."),
                ("revealed", "Option<RwSignal<bool>>", "None", "Holds whether the text shows. Without it the component keeps its own state."),
                ("color", "Option<String>", "var(--foreground)", "The bars' color, any CSS color."),
                ("class", "String", "\"\"", "Extra classes for the root element."),
            ],
        ),
    ],
};

demos!(hero, controlled);

// <hero>
fn hero() -> impl IntoView {
    view! {
        <p class="max-w-md text-center text-xl leading-relaxed">
            "The meeting took place in "
            <RedactText text="a parking garage in Arlington" />
            " and lasted under an hour."
        </p>
    }
}
// </hero>

// <controlled>
fn controlled() -> impl IntoView {
    let revealed = RwSignal::new(false);
    view! {
        <div class="flex flex-col items-center gap-4">
            <p class="text-lg">
                "Agent " <RedactText color="var(--destructive)" revealed=revealed text="Nightjar" />
                " reports to " <RedactText color="var(--destructive)" revealed=revealed text="the deputy director" /> "."
            </p>
            <Button variant=Variant::Outline on:click=move |_| revealed.update(|revealed| *revealed = !*revealed)>
                {move || if revealed.get() { "Classify" } else { "Declassify" }}
            </Button>
        </div>
    }
}
// </controlled>
