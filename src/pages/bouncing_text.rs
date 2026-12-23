use crate::site::Doc;
use crate::ui::bouncing_text::BouncingText;
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "bouncing-text",
    group: "Motion",
    title: "Bouncing Text",
    icon: crate::icons::NAV_PROSE,
    summary: "Letters that bounce like dropped balls, one after another, squashing a little each time they land.",
    intro: "Bouncing Text keeps a word on the hop. Each letter jumps, hangs, falls and flattens slightly as it lands, then goes again, and each starts a beat after the one before, so a bounce travels down the line. Use it for a loading word, a toy shop's sign, a notice that something fun is about to happen. One CSS keyframe animation runs on every letter, started early by its place, with a fast-out, fast-in curve so the hop has weight.",
    file: "src/ui/bouncing_text.rs",
    source: include_str!("../ui/bouncing_text.rs"),
    depends: &[],
    extra_files: &[("src/ui/text_fx.rs", include_str!("../ui/text_fx.rs"))],
    crates: &["cargo add leptos --features csr", crate::site::TEXT_WEB],
    usage: "use crate::ui::bouncing_text::BouncingText;

view! { <h2><BouncingText text=\"Keep moving\" /></h2> }",
    a11y: "Screen readers read the text once as plain text from a visually hidden copy; the moving letters are hidden from them. The motion never stops by itself, so use it for a few words, not for anything people must read at length; with reduced motion the letters are still.",
    keys: &[],
    demos: &[
        ("tune", "Height and Pace", "`height` is how high each letter jumps, in ems, 0.45 by default. `duration` is one bounce and `stagger` how far behind its neighbor each letter runs."),
    ],
    demo_source: include_str!("bouncing_text.rs"),
    render,
    api: &[
        (
            "BouncingText",
            &[
                ("text", "String", "required", "The text."),
                ("height", "f64", "0.45", "How high each letter jumps, in ems."),
                ("stagger", "u32", "90", "How far behind its neighbor each letter runs, in milliseconds."),
                ("duration", "Option<u32>", "900", "One cycle of a letter's motion, in milliseconds."),
                ("class", "String", "\"\"", "Extra classes for the root element."),
            ],
        ),
    ],
};

demos!(hero, tune);

// <hero>
fn hero() -> impl IntoView {
    view! {
        <p class="text-6xl font-extrabold tracking-tight">
            <BouncingText text="Boing!" />
        </p>
    }
}
// </hero>

// <tune>
fn tune() -> impl IntoView {
    view! {
        <div class="flex flex-col items-center gap-6 text-3xl font-bold">
            <BouncingText duration=1600u32 height=0.9 text="High and slow" />
            <BouncingText duration=450u32 height=0.15 stagger=40 text="A nervous little jitter" />
        </div>
    }
}
// </tune>
