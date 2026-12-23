use crate::site::Doc;
use crate::ui::stretch_text::StretchText;
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "stretch-text",
    group: "Motion",
    title: "Stretch Text",
    icon: crate::icons::NAV_PROSE,
    summary: "Letters that pull up tall and sink back, one after another, so a slow swell passes along the word.",
    intro: "Stretch Text makes a word breathe upward. Each letter stretches from its baseline to well above its height and settles back, and each follows the one before, so a tall wave rolls from the start of the word to the end and begins again. Use it for a display title on a quiet page, an equalizer of a word, a name that should feel elastic. For letters that stretch only under the pointer, use Elastic Text. One CSS keyframe animation runs on every letter, scaled from its baseline and started early by its place.",
    file: "src/ui/stretch_text.rs",
    source: include_str!("../ui/stretch_text.rs"),
    depends: &[],
    extra_files: &[("src/ui/text_fx.rs", include_str!("../ui/text_fx.rs"))],
    crates: &["cargo add leptos --features csr", crate::site::TEXT_WEB],
    usage: "use crate::ui::stretch_text::StretchText;

view! { <h2><StretchText text=\"Keep moving\" /></h2> }",
    a11y: "Screen readers read the text once as plain text from a visually hidden copy; the moving letters are hidden from them. The motion never stops by itself, so use it for a few words, not for anything people must read at length; with reduced motion the letters are still.",
    keys: &[],
    demos: &[
        ("tune", "How Far", "`tall` is how many times its height each letter reaches, 1.8 by default; `wide` does the same for its width, and below 1 it narrows as it rises."),
    ],
    demo_source: include_str!("stretch_text.rs"),
    render,
    api: &[
        (
            "StretchText",
            &[
                ("text", "String", "required", "The text."),
                ("tall", "f64", "1.8", "How many times its height each letter reaches."),
                ("wide", "f64", "1.0", "How many times its width; below 1 it narrows as it rises."),
                ("duration", "Option<u32>", "1600", "One cycle of a letter's motion, in milliseconds."),
                ("class", "String", "\"\"", "Extra classes for the root element."),
            ],
        ),
    ],
};

demos!(hero, tune);

// <hero>
fn hero() -> impl IntoView {
    view! {
        <p class="pt-10 text-6xl font-black uppercase tracking-tight">
            <StretchText text="Stretch" />
        </p>
    }
}
// </hero>

// <tune>
fn tune() -> impl IntoView {
    view! {
        <div class="flex flex-col items-center gap-8 pt-8 text-4xl font-extrabold">
            <StretchText tall=2.6 text="Sky high" wide=0.8 />
            <StretchText duration=2600u32 tall=1.0 text="Side to side" wide=1.5 />
        </div>
    }
}
// </tune>
