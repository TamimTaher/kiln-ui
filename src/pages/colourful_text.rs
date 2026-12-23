use crate::site::Doc;
use crate::ui::colourful_text::ColourfulText;
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "colourful-text",
    group: "Decorative",
    title: "Colourful Text",
    icon: crate::icons::NAV_PROSE,
    summary: "Every letter in a color of its own, each moving through the palette a step behind its neighbor.",
    intro: "Colourful Text gives each letter its own color and keeps them changing: the palette travels along the word, every letter a beat behind the one before, so the colors ripple through like bunting in wind. Use it for a celebration, a kids' product, a sale banner; it is not shy. Pass your own palette of up to five colors. Each letter runs one CSS color animation, offset by its place. With reduced motion the letters keep their colors and stop changing.",
    file: "src/ui/colourful_text.rs",
    source: include_str!("../ui/colourful_text.rs"),
    depends: &[],
    extra_files: &[("src/ui/text_fx.rs", include_str!("../ui/text_fx.rs"))],
    crates: &["cargo add leptos --features csr", crate::site::TEXT_WEB],
    usage: "use crate::ui::colourful_text::ColourfulText;

view! { <h2><ColourfulText text=\"Surprise!\" /></h2> }",
    a11y: "Screen readers read the text once as plain text from a visually hidden copy; the colored letters are hidden from them. Every color in the palette is used on every letter in turn, so check each one's contrast against the page.",
    keys: &[],
    demos: &[
        ("palette", "Palette and Pace", "`colors` is the palette, up to five CSS colors; fewer are repeated. `duration` is one trip through it, 4000 ms by default, and `step` how far behind each letter runs, 180 ms."),
    ],
    demo_source: include_str!("colourful_text.rs"),
    render,
    api: &[
        (
            "ColourfulText",
            &[
                ("text", "String", "required", "The text."),
                ("colors", "Vec<&'static str>", "five brights", "The palette, up to five CSS colors; fewer are repeated."),
                ("duration", "Option<u32>", "4000", "One trip through the palette, in milliseconds."),
                ("step", "Option<u32>", "180", "How far behind its neighbor each letter runs, in milliseconds."),
                ("class", "String", "\"\"", "Extra classes for the root element."),
            ],
        ),
    ],
};

demos!(hero, palette);

// <hero>
fn hero() -> impl IntoView {
    view! {
        <p class="text-6xl font-extrabold tracking-tight">
            <ColourfulText text="Party time" />
        </p>
    }
}
// </hero>

// <palette>
fn palette() -> impl IntoView {
    view! {
        <p class="text-3xl font-bold">
            <ColourfulText colors=vec!["var(--primary)", "var(--muted-foreground)"] duration=2400u32 step=90u32 text="Two tones, quicker" />
        </p>
    }
}
// </palette>
