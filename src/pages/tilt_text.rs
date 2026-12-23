use crate::site::Doc;
use crate::ui::tilt_text::TiltText;
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "tilt-text",
    group: "Interactive",
    title: "Tilt Text",
    icon: crate::icons::NAV_PROSE,
    summary: "A word that turns in three dimensions to face the pointer, its edges thickening into a block as it leans.",
    intro: "Tilt Text treats a word as a solid thing on a pivot. Move the pointer over it and it leans that way, toward a corner, toward an edge, and a stack of shadows slides out behind the letters on the far side so they read as thick, like a sign seen from an angle. Leave and it eases flat again. Use it for a logo, a big number, a call to action that should feel physical. The pointer's place over the word is written to it as two CSS variables; the turn and the shadows are worked out from them. With reduced motion it follows the pointer without easing.",
    file: "src/ui/tilt_text.rs",
    source: include_str!("../ui/tilt_text.rs"),
    depends: &[],
    extra_files: &[("src/ui/text_fx.rs", include_str!("../ui/text_fx.rs"))],
    crates: &["cargo add leptos --features csr", crate::site::TEXT_WEB],
    usage: "use crate::ui::tilt_text::TiltText;

view! { <h1><TiltText text=\"Tilt\" /></h1> }",
    a11y: "The text is real text and reads as usual at any angle. The effect needs a pointer and carries no information.",
    keys: &[],
    demos: &[
        ("tune", "Angle and Depth", "`max` is the furthest it turns, in degrees, 28 by default, and `depth` how thick the letters look, in ems. With `depth` at 0 it turns as a flat sheet."),
    ],
    demo_source: include_str!("tilt_text.rs"),
    render,
    api: &[
        (
            "TiltText",
            &[
                ("text", "String", "required", "The text."),
                ("max", "f64", "28.0", "The furthest it turns toward the pointer, in degrees."),
                ("depth", "f64", "0.08", "How thick the letters look as it leans, in ems; 0 draws no edge."),
                ("class", "String", "\"\"", "Extra classes for the root element."),
            ],
        ),
    ],
};

demos!(hero, tune);

// <hero>
fn hero() -> impl IntoView {
    view! {
        <p class="text-8xl font-black tracking-tight">
            <TiltText text="TILT" />
        </p>
    }
}
// </hero>

// <tune>
fn tune() -> impl IntoView {
    view! {
        <div class="flex flex-col items-center gap-8 text-5xl font-extrabold">
            <TiltText depth=0.2 max=45.0 text="Thick and loose" />
            <TiltText depth=0.0 max=12.0 text="A flat card, barely" />
        </div>
    }
}
// </tune>
