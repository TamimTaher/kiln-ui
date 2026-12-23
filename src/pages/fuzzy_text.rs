use crate::site::Doc;
use crate::ui::fuzzy_text::FuzzyText;
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "fuzzy-text",
    group: "Decode",
    title: "Fuzzy Text",
    icon: crate::icons::NAV_PROSE,
    summary: "Text that won't hold still: its edges shiver like a bad signal, and harder when the pointer is on it.",
    intro: "Fuzzy Text gives a line the look of a picture that isn't quite tuned in. Its rows of pixels slide a little left and right, differently every few frames, so the edges shiver; hover it and the interference gets worse. Use it for an error page's big number, a glitchy product name or a spooky heading. The text stays real text: the shiver is an SVG filter that pushes its pixels sideways along a noise pattern a timer keeps reseeding. With reduced motion the filter holds one frame still.",
    file: "src/ui/fuzzy_text.rs",
    source: include_str!("../ui/fuzzy_text.rs"),
    depends: &[],
    extra_files: &[("src/ui/text_fx.rs", include_str!("../ui/text_fx.rs"))],
    crates: &["cargo add leptos --features csr", crate::site::TEXT_WEB],
    usage: "use crate::ui::fuzzy_text::FuzzyText;

view! { <h1><FuzzyText text=\"404\" /></h1> }",
    a11y: "The text is real and is read as usual; the filter only changes how it is painted. Keep it to short, large text: fuzzed small text is hard to read, and that is a contrast problem no color can fix.",
    keys: &[],
    demos: &[
        ("intensity", "Intensity", "`intensity` is how far the pixels are pushed at rest, 5 by default, and `hover_intensity` how far under the pointer, 14. Set them equal for a shiver that doesn't react."),
    ],
    demo_source: include_str!("fuzzy_text.rs"),
    render,
    api: &[
        (
            "FuzzyText",
            &[
                ("text", "String", "required", "The text."),
                ("intensity", "f64", "5.0", "How far the pixels are pushed at rest."),
                ("hover_intensity", "f64", "14.0", "How far while the pointer is on the text."),
                ("class", "String", "\"\"", "Extra classes for the root element."),
            ],
        ),
    ],
};

demos!(hero, intensity);

// <hero>
fn hero() -> impl IntoView {
    view! {
        <p class="text-8xl font-black tracking-tight">
            <FuzzyText text="404" />
        </p>
    }
}
// </hero>

// <intensity>
fn intensity() -> impl IntoView {
    view! {
        <div class="flex flex-col items-center gap-2 text-3xl font-bold">
            <FuzzyText hover_intensity=3.0 intensity=3.0 text="A faint tremor" />
            <FuzzyText hover_intensity=30.0 intensity=10.0 text="Barely holding on" />
        </div>
    }
}
// </intensity>
