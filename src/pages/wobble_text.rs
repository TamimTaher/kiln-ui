use crate::site::Doc;
use crate::ui::wobble_text::WobbleText;
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "wobble-text",
    group: "Motion",
    title: "Wobble Text",
    icon: crate::icons::NAV_PROSE,
    summary: "Letters that wobble on their feet like jelly, leaning one way and then the other, never quite in step.",
    intro: "Wobble Text gives a word the shakes, the friendly kind. Each letter rocks from side to side about its base, skewing as it goes, like something set in jelly and nudged; each is a little out of step with the next, so the word shivers along its length. Use it for a kids' brand, a silly error, a button label that giggles. One CSS keyframe animation runs on every letter, turning and skewing it about its baseline, started early by its place.",
    file: "src/ui/wobble_text.rs",
    source: include_str!("../ui/wobble_text.rs"),
    depends: &[],
    extra_files: &[("src/ui/text_fx.rs", include_str!("../ui/text_fx.rs"))],
    crates: &["cargo add leptos --features csr", crate::site::TEXT_WEB],
    usage: "use crate::ui::wobble_text::WobbleText;

view! { <h2><WobbleText text=\"Keep moving\" /></h2> }",
    a11y: "Screen readers read the text once as plain text from a visually hidden copy; the moving letters are hidden from them. The motion never stops by itself, so use it for a few words, not for anything people must read at length; with reduced motion the letters are still.",
    keys: &[],
    demos: &[
        ("tune", "Angle", "`angle` is how far each letter leans, in degrees, 7 by default. A small angle and a long `duration` is a slow sway; a large angle and a short one is panic."),
    ],
    demo_source: include_str!("wobble_text.rs"),
    render,
    api: &[
        (
            "WobbleText",
            &[
                ("text", "String", "required", "The text."),
                ("angle", "f64", "7.0", "How far each letter leans, in degrees."),
                ("duration", "Option<u32>", "1100", "One cycle of a letter's motion, in milliseconds."),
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
            <WobbleText text="Wibbly wobbly" />
        </p>
    }
}
// </hero>

// <tune>
fn tune() -> impl IntoView {
    view! {
        <div class="flex flex-col items-center gap-5 text-3xl font-bold">
            <WobbleText angle=3.0 duration=2400u32 text="A gentle sway" />
            <WobbleText angle=16.0 duration=500u32 text="Full panic" />
        </div>
    }
}
// </tune>
