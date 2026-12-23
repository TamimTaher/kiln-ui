use crate::site::Doc;
use crate::ui::paper_cut_text::PaperCutText;
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "paper-cut-text",
    group: "Decorative",
    title: "Paper Cut Text",
    icon: crate::icons::NAV_PROSE,
    summary: "Letters cut from a stack of colored paper: each sheet shows a sliver below the one above, and the stack fans out on hover.",
    intro: "Paper Cut Text builds a word from layers, the way cut-paper art does. The top sheet is the letter; under it lie more sheets, each a different color and each slipped a little further down and across, so every letter has a stepped edge of colored slivers. Hover the word and the sheets slide further apart, as if you'd lifted the top one. Use it for a poster headline, a craft brand, a chapter title. The sheets are hard-edged text shadows, one per color, all scaled by a single registered CSS length that a transition moves. With reduced motion the stack doesn't fan.",
    file: "src/ui/paper_cut_text.rs",
    source: include_str!("../ui/paper_cut_text.rs"),
    depends: &[],
    extra_files: &[],
    crates: &["cargo add leptos --features csr"],
    usage: "use crate::ui::paper_cut_text::PaperCutText;

view! { <h1><PaperCutText text=\"Layers\" /></h1> }",
    a11y: "The text is real text and reads as usual; the layers are shadows and say nothing to screen readers. The top sheet is the page's background color by default, so the letters read by their colored edges: use it large, and give `front` a contrasting color where the word must be read at a glance.",
    keys: &[],
    demos: &[
        ("palette", "Your Own Paper", "`colors` are the sheets under the top one, nearest first, as many as you like. `front` is the top sheet and `depth` how far each sheet slips from the one above, in ems."),
    ],
    demo_source: include_str!("paper_cut_text.rs"),
    render,
    api: &[
        (
            "PaperCutText",
            &[
                ("text", "String", "required", "The text."),
                ("colors", "Vec<&'static str>", "four warm tones", "The sheets under the top one, nearest first; any CSS colors."),
                ("front", "Option<String>", "var(--background)", "The top sheet's color."),
                ("depth", "f64", "0.03", "How far each sheet slips from the one above, in ems."),
                ("class", "String", "\"\"", "Extra classes for the root element."),
            ],
        ),
        (
            "sheets",
            &[
                ("colors", "&[&str]", "required", "Returns the text-shadow that draws the stack."),
            ],
        ),
    ],
};

demos!(hero, palette);

// <hero>
fn hero() -> impl IntoView {
    view! {
        <p class="text-8xl font-black tracking-tight">
            <PaperCutText text="LAYERS" />
        </p>
    }
}
// </hero>

// <palette>
fn palette() -> impl IntoView {
    view! {
        <p class="text-6xl font-black">
            <PaperCutText colors=vec!["oklch(0.85 0.1 200)", "oklch(0.7 0.13 220)", "oklch(0.55 0.14 245)", "oklch(0.4 0.12 265)", "oklch(0.28 0.08 275)"] depth=0.045 front="oklch(0.97 0.02 200)" text="Deep sea" />
        </p>
    }
}
// </palette>
