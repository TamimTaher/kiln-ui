use crate::site::Doc;
use crate::ui::pop_text::PopText;
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "pop-text",
    group: "Entrance",
    title: "Pop Text",
    icon: crate::icons::NAV_PROSE,
    summary: "Letters pop into place one after another, each swelling past its size before it settles.",
    intro: "Pop Text brings a word in with a bounce: each letter grows from nothing, overshoots a little and settles, one after the other. It is the loudest of the entrances, so keep it for something short and happy: a success message, a sale, a name. One CSS keyframe animation with a springy curve runs on each letter, delayed by its place. With reduced motion the text is simply there.",
    file: "src/ui/pop_text.rs",
    source: include_str!("../ui/pop_text.rs"),
    depends: &[],
    extra_files: &[("src/ui/text_fx.rs", include_str!("../ui/text_fx.rs"))],
    crates: &["cargo add leptos --features csr", crate::site::TEXT_WEB],
    usage: "use crate::ui::pop_text::PopText;

view! { <h2><PopText text=\"You did it!\" /></h2> }",
    a11y: "Screen readers read the text once as plain text from a visually hidden copy; the popping letters are hidden from them. Words wrap whole.",
    keys: &[],
    demos: &[
        ("timing", "Timing", "`stagger` is the time between one letter and the next, 45 ms by default, and `duration` one letter's pop. With a stagger of 0 the whole word pops at once."),
    ],
    demo_source: include_str!("pop_text.rs"),
    render,
    api: &[
        (
            "PopText",
            &[
                ("text", "String", "required", "The text."),
                ("duration", "Option<u32>", "450", "How long one letter takes to pop in, in milliseconds."),
                ("stagger", "Option<u32>", "45", "The time between one letter and the next, in milliseconds."),
                ("trigger", "Trigger", "View", "When it plays: on Mount, or once it scrolls into View."),
                ("class", "String", "\"\"", "Extra classes for the root element."),
            ],
        ),
    ],
};

demos!(hero, timing);

// <hero>
fn hero() -> impl IntoView {
    view! {
        <p class="text-5xl font-bold tracking-tight">
            <PopText text="Hooray!" />
        </p>
    }
}
// </hero>

// <timing>
fn timing() -> impl IntoView {
    view! {
        <div class="flex flex-col items-center gap-3 text-2xl font-semibold tracking-tight">
            <PopText stagger=0u32 text="All at once" />
            <PopText duration=700u32 stagger=110u32 text="One by one" />
        </div>
    }
}
// </timing>
