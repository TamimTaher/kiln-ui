use crate::site::Doc;
use crate::ui::text_hover_effect::TextHoverEffect;
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "text-hover-effect",
    group: "Interactive",
    title: "Text Hover Effect",
    icon: crate::icons::NAV_PROSE,
    summary: "Giant outlined lettering that draws itself, then lights up in color wherever the pointer passes over its strokes.",
    intro: "Text Hover Effect sets a word very large and hollow: a faint outline, which draws itself stroke by stroke when the word appears. Bring the pointer over it and the outline under the pointer glows in a gradient of color, a soft circle of it that follows the pointer around the letters. Use it as the big quiet word behind a footer or a hero, the kind that fills the width of the page. The word is SVG text sized to its box; the glow is a second copy stroked with a gradient and shown through a round mask centered on the pointer. With reduced motion the outline is there from the start.",
    file: "src/ui/text_hover_effect.rs",
    source: include_str!("../ui/text_hover_effect.rs"),
    depends: &[],
    extra_files: &[],
    crates: &["cargo add leptos --features csr", crate::site::UI_WEB],
    usage: "use crate::ui::text_hover_effect::TextHoverEffect;

view! { <TextHoverEffect text=\"KILN\" /> }",
    a11y: "Screen readers read the word once, from a visually hidden copy; the drawing is hidden from them. A hollow outline has little contrast: it is decoration, so don't make it the only place the word appears if the word matters.",
    keys: &[],
    demos: &[
        ("colors", "Colors and Reach", "`colors` is the gradient the glow is stroked with, any CSS colors. `radius` is how much of the word the pointer lights, as a percentage of its width, 22 by default."),
    ],
    demo_source: include_str!("text_hover_effect.rs"),
    render,
    api: &[
        (
            "TextHoverEffect",
            &[
                ("text", "String", "required", "The text."),
                ("colors", "Vec<&'static str>", "amber to violet", "The gradient the glow is stroked with, any CSS colors."),
                ("radius", "f64", "22.0", "How much of the word the pointer lights, as a percentage of its width."),
                ("class", "String", "\"\"", "Extra classes for the root element."),
            ],
        ),
    ],
};

demos!(hero, colors);

// <hero>
fn hero() -> impl IntoView {
    view! { <TextHoverEffect class="w-full max-w-xl" text="KILN" /> }
}
// </hero>

// <colors>
fn colors() -> impl IntoView {
    view! {
        <TextHoverEffect class="w-full max-w-lg" colors=vec!["oklch(0.8 0.17 150)", "oklch(0.75 0.15 220)"] radius=45.0 text="HOVER" />
    }
}
// </colors>
