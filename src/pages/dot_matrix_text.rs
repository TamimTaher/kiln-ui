use crate::site::Doc;
use crate::ui::dot_matrix_text::DotMatrixText;
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "dot-matrix-text",
    group: "Decorative",
    title: "Dot Matrix Text",
    icon: crate::icons::NAV_PROSE,
    summary: "Text shown as a grid of lit dots, like a station's departure sign, with a brighter column sweeping across it.",
    intro: "Dot Matrix Text turns ordinary type into a sign made of lights. The letters are cut into a fine grid of round dots, the way an LED board or an old printer forms them, and a band of brighter dots sweeps across as if the display were refreshing. Use it for a ticker, a scoreboard, a status wall or a retro heading. It needs heavy, large type for the dots to read. The dots are a CSS mask over the text and the sweep is its background moving; no font is loaded. With reduced motion the sign is evenly lit.",
    file: "src/ui/dot_matrix_text.rs",
    source: include_str!("../ui/dot_matrix_text.rs"),
    depends: &[],
    extra_files: &[],
    crates: &["cargo add leptos --features csr"],
    usage: "use crate::ui::dot_matrix_text::DotMatrixText;

view! { <DotMatrixText text=\"PLATFORM 9\" /> }",
    a11y: "The text is real text and reads as usual. A third of every letter is cut away between the dots, so keep it large and heavy and check the lit color's contrast. In forced-colors mode the dots are dropped and the text is plain.",
    keys: &[],
    demos: &[
        ("dots", "Dot Size", "`dot` is the grid's pitch in ems, 0.12 by default: larger dots are coarser and want larger type. `sweep` false lights the sign evenly."),
    ],
    demo_source: include_str!("dot_matrix_text.rs"),
    render,
    api: &[
        (
            "DotMatrixText",
            &[
                ("text", "String", "required", "The text."),
                ("color", "Option<String>", "var(--foreground)", "The lit dots' color, any CSS color."),
                ("dot", "f64", "0.12", "The grid's pitch, in ems."),
                ("sweep", "bool", "true", "Whether a brighter band sweeps across."),
                ("duration", "Option<u32>", "3200", "One sweep, in milliseconds."),
                ("class", "String", "\"\"", "Extra classes for the root element."),
            ],
        ),
    ],
};

demos!(hero, dots);

// <hero>
fn hero() -> impl IntoView {
    view! { <DotMatrixText class="text-6xl" color="oklch(0.82 0.17 80)" text="DEPARTED" /> }
}
// </hero>

// <dots>
fn dots() -> impl IntoView {
    view! {
        <div class="flex flex-col items-center gap-4">
            <DotMatrixText class="text-5xl" dot=0.17 text="COARSE" />
            <DotMatrixText class="text-4xl" color="var(--success)" dot=0.09 sweep=false text="FINE AND STEADY" />
        </div>
    }
}
// </dots>
