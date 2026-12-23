use crate::site::Doc;
use crate::ui::emboss_text::EmbossText;
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "emboss-text",
    group: "Decorative",
    title: "Emboss Text",
    icon: crate::icons::NAV_PROSE,
    summary: "Text pressed out of the page, or into it: no ink, just a lit edge and a shadowed one, with a light you can set moving.",
    intro: "Emboss Text draws letters with light alone. The text is the same color as the surface it sits on; what you see is a highlight along the edges facing the light and a shadow along the edges facing away, which reads as letters raised from the page, or, with the two swapped, stamped into it. Set the light moving and the relief turns slowly, as if someone were tilting the sheet under a lamp. Use it for a quiet wordmark, a watermark or a header on a textured card. The edges are two text shadows placed by CSS trigonometry from one angle. With reduced motion the light stays put.",
    file: "src/ui/emboss_text.rs",
    source: include_str!("../ui/emboss_text.rs"),
    depends: &[],
    extra_files: &[],
    crates: &["cargo add leptos --features csr"],
    usage: "use crate::ui::emboss_text::EmbossText;

view! { <EmbossText text=\"Letterpress\" /> }",
    a11y: "The text is real text and reads as usual, but it has almost no contrast by design: treat it as decoration, never as the only place something is said. In forced-colors mode it becomes plain text in the system color.",
    keys: &[],
    demos: &[
        ("sunken", "Pressed In", "`sunken` swaps the lit and shadowed edges, so the letters read as pressed into the surface. `angle` is where the light comes from, in degrees counterclockwise from the right, 135 (the top left) by default; `depth` is the relief's height in ems."),
    ],
    demo_source: include_str!("emboss_text.rs"),
    render,
    api: &[
        (
            "EmbossText",
            &[
                ("text", "String", "required", "The text."),
                ("sunken", "bool", "false", "Presses the letters into the surface instead of raising them."),
                ("angle", "f64", "135.0", "Where the light comes from, in degrees counterclockwise from the right."),
                ("depth", "f64", "0.04", "The relief's height, in ems."),
                ("animate", "bool", "false", "Sends the light slowly round the text."),
                ("color", "Option<String>", "var(--background)", "The surface color the letters are made of."),
                ("class", "String", "\"\"", "Extra classes for the root element."),
            ],
        ),
    ],
};

demos!(hero, sunken);

// <hero>
fn hero() -> impl IntoView {
    view! { <EmbossText animate=true class="text-7xl font-black tracking-tight" text="RELIEF" /> }
}
// </hero>

// <sunken>
fn sunken() -> impl IntoView {
    view! {
        <div class="flex flex-col items-center gap-4 text-4xl font-extrabold">
            <EmbossText sunken=true text="Pressed in" />
            <EmbossText angle=45.0 depth=0.07 text="Lit from the right" />
        </div>
    }
}
// </sunken>
