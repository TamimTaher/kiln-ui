use crate::site::Doc;
use crate::ui::chromatic_text::ChromaticText;
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "chromatic-text",
    group: "Decorative",
    title: "Chromatic Text",
    icon: crate::icons::NAV_PROSE,
    summary: "Text with its colors pulled apart at the edges, a red ghost one way and a cyan one the other, like a lens that can't quite focus.",
    intro: "Chromatic Text gives a line the fringe a cheap lens gives a bright edge: one colored copy of the text slips out to the left, another to the right, and the two drift a little further apart and back. It reads as a display effect, glitchy and electric, so keep it for a big title on a dark hero. The fringes are two text shadows moved by a CSS keyframe animation; the text itself is untouched. With reduced motion the fringes hold still.",
    file: "src/ui/chromatic_text.rs",
    source: include_str!("../ui/chromatic_text.rs"),
    depends: &[],
    extra_files: &[],
    crates: &["cargo add leptos --features csr"],
    usage: "use crate::ui::chromatic_text::ChromaticText;

view! { <h1><ChromaticText text=\"Aberration\" /></h1> }",
    a11y: "The text is real text and reads as usual. Colored fringes lower the edge contrast of thin or small type: use it large and bold.",
    keys: &[],
    demos: &[
        ("tune", "Offset and Colors", "`offset` is how far the fringes sit from the text at rest, in ems, 0.03 by default; they swing to a little over twice that. `colors` are the two fringes. `animate` false holds them where they are."),
    ],
    demo_source: include_str!("chromatic_text.rs"),
    render,
    api: &[
        (
            "ChromaticText",
            &[
                ("text", "String", "required", "The text."),
                ("offset", "f64", "0.03", "How far the fringes sit from the text at rest, in ems."),
                ("colors", "(&'static str, &'static str)", "red, cyan", "The two fringes, any CSS colors."),
                ("duration", "Option<u32>", "2600", "One drift out and back, in milliseconds."),
                ("animate", "bool", "true", "Whether the fringes drift; false holds them still."),
                ("class", "String", "\"\"", "Extra classes for the root element."),
            ],
        ),
    ],
};

demos!(hero, tune);

// <hero>
fn hero() -> impl IntoView {
    view! {
        <p class="text-6xl font-black tracking-tight">
            <ChromaticText text="OVERDRIVE" />
        </p>
    }
}
// </hero>

// <tune>
fn tune() -> impl IntoView {
    view! {
        <div class="flex flex-col items-center gap-3 text-3xl font-bold">
            <ChromaticText colors=("oklch(0.8 0.2 140 / 0.8)", "oklch(0.65 0.28 320 / 0.8)") offset=0.05 text="Green and magenta" />
            <ChromaticText animate=false offset=0.02 text="Held still, barely there" />
        </div>
    }
}
// </tune>
