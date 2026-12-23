use crate::site::Doc;
use crate::ui::drift_text::DriftText;
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "drift-text",
    group: "Motion",
    title: "Drift Text",
    icon: crate::icons::NAV_PROSE,
    summary: "Letters adrift: each wanders a little from its place and turns slowly, on a path and a pace of its own.",
    intro: "Drift Text loosens a word from the line. Every letter floats a short way off, turns a few degrees, and floats back, slowly, and no two do it in time: each has its own direction, its own speed and its own head start, so the word seems to hang in still water or zero gravity. Use it for a dreamy title, a space theme, a calm waiting state. Two CSS keyframe animations run on every letter, one for its wander and one for its turn; their lengths and offsets are worked out from the letter's place so the letters never fall into step.",
    file: "src/ui/drift_text.rs",
    source: include_str!("../ui/drift_text.rs"),
    depends: &[],
    extra_files: &[("src/ui/text_fx.rs", include_str!("../ui/text_fx.rs"))],
    crates: &["cargo add leptos --features csr", crate::site::TEXT_WEB],
    usage: "use crate::ui::drift_text::DriftText;

view! { <h2><DriftText text=\"Keep moving\" /></h2> }",
    a11y: "Screen readers read the text once as plain text from a visually hidden copy; the moving letters are hidden from them. The motion never stops by itself, so use it for a few words, not for anything people must read at length; with reduced motion the letters are still.",
    keys: &[],
    demos: &[
        ("tune", "Distance and Turn", "`distance` is how far a letter wanders from its place, in ems, 0.12 by default, and `turn` how far it rotates, in degrees. `duration` is the slowest letter's wander; the others are a little quicker."),
    ],
    demo_source: include_str!("drift_text.rs"),
    render,
    api: &[
        (
            "DriftText",
            &[
                ("text", "String", "required", "The text."),
                ("distance", "f64", "0.12", "How far a letter wanders from its place, in ems."),
                ("turn", "f64", "5.0", "How far a letter rotates each way, in degrees."),
                ("duration", "Option<u32>", "6000", "One cycle of a letter's motion, in milliseconds."),
                ("class", "String", "\"\"", "Extra classes for the root element."),
            ],
        ),
    ],
};

demos!(hero, tune);

// <hero>
fn hero() -> impl IntoView {
    view! {
        <p class="text-6xl font-bold tracking-wide">
            <DriftText text="Weightless" />
        </p>
    }
}
// </hero>

// <tune>
fn tune() -> impl IntoView {
    view! {
        <div class="flex flex-col items-center gap-6 text-3xl font-semibold tracking-wide">
            <DriftText distance=0.3 text="Coming apart" turn=14.0 />
            <DriftText distance=0.04 duration=3000u32 text="Barely breathing" turn=1.0 />
        </div>
    }
}
// </tune>
