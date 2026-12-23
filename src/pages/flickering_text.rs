use crate::site::Doc;
use crate::ui::flickering_text::FlickeringText;
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "flickering-text",
    group: "Decorative",
    title: "Flickering Text",
    icon: crate::icons::NAV_PROSE,
    summary: "A sign with a bad connection: each letter glows, and each stutters dark for an instant on a rhythm of its own.",
    intro: "Flickering Text lights a word like a tired shop sign. Every letter glows in the color you choose, and every so often one blinks out and catches again, never two on quite the same beat, so the word seems wired by someone in a hurry. Use it for a bar, a horror night, a 404, a late-night sale. For a steady tube glow, use Neon Text. Each letter runs the same CSS keyframe animation at a length and offset worked out from its place, which is what keeps them out of step. With reduced motion every letter stays lit.",
    file: "src/ui/flickering_text.rs",
    source: include_str!("../ui/flickering_text.rs"),
    depends: &[],
    extra_files: &[("src/ui/text_fx.rs", include_str!("../ui/text_fx.rs"))],
    crates: &["cargo add leptos --features csr", crate::site::TEXT_WEB],
    usage: "use crate::ui::flickering_text::FlickeringText;

view! { <h2><FlickeringText text=\"Open late\" /></h2> }",
    a11y: "Screen readers read the text once as plain text from a visually hidden copy; the flickering letters are hidden from them. No letter is dark for longer than a fraction of a second, and the flashes are small and local, well under three a second across the word.",
    keys: &[],
    demos: &[
        ("color", "Color and Pace", "`color` is the light, any CSS color; the letters take it and glow in it. `speed` scales every letter's rhythm: 2 flickers twice as often, 0.5 half as often."),
    ],
    demo_source: include_str!("flickering_text.rs"),
    render,
    api: &[
        (
            "FlickeringText",
            &[
                ("text", "String", "required", "The text."),
                ("color", "Option<String>", "currentColor", "The light, any CSS color."),
                ("speed", "f64", "1.0", "Scales every letter's rhythm; higher flickers more often."),
                ("class", "String", "\"\"", "Extra classes for the root element."),
            ],
        ),
    ],
};

demos!(hero, color);

// <hero>
fn hero() -> impl IntoView {
    view! {
        <p class="text-6xl font-bold tracking-wide">
            <FlickeringText color="oklch(0.75 0.2 350)" text="OPEN LATE" />
        </p>
    }
}
// </hero>

// <color>
fn color() -> impl IntoView {
    view! {
        <div class="flex flex-col items-center gap-4 text-3xl font-semibold">
            <FlickeringText color="oklch(0.85 0.16 90)" speed=2.0 text="Nervous wiring" />
            <FlickeringText color="oklch(0.8 0.14 200)" speed=0.5 text="Almost steady" />
        </div>
    }
}
// </color>
