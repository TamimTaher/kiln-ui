use crate::site::Doc;
use crate::ui::spotlight_text::SpotlightText;
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "spotlight-text",
    group: "Interactive",
    title: "Spotlight Text",
    icon: crate::icons::NAV_PROSE,
    summary: "Dim text with a pool of light that follows the pointer: the letters are bright only where you're looking.",
    intro: "Spotlight Text keeps a line in the dark and gives the reader a torch. The text is drawn faintly; around the pointer a soft circle of it is lit to full strength, and the circle travels with the pointer, fading at its edge. Away from the pointer the light rests in the middle of the line. Use it for a moody hero, a line that should be discovered more than read, or a reveal on a dark page. The light is a radial gradient, placed at the pointer and clipped to the letters, over a dim layer of the same color. It answers the pointer directly, so reduced motion changes nothing.",
    file: "src/ui/spotlight_text.rs",
    source: include_str!("../ui/spotlight_text.rs"),
    depends: &[],
    extra_files: &[("src/ui/text_fx.rs", include_str!("../ui/text_fx.rs"))],
    crates: &["cargo add leptos --features csr", crate::site::TEXT_WEB],
    usage: "use crate::ui::spotlight_text::SpotlightText;

view! { <h1><SpotlightText text=\"Look around\" /></h1> }",
    a11y: "The text is real text and reads as usual. Most of it is dim on purpose, so keep it decorative or large, and never the only place something is said. In forced-colors mode it is plain text.",
    keys: &[],
    demos: &[
        ("tune", "Light and Dark", "`radius` is the pool's size in ems, 4 by default; `dim` is how visible the unlit text is, from 0 to 1; `color` is the light."),
    ],
    demo_source: include_str!("spotlight_text.rs"),
    render,
    api: &[
        (
            "SpotlightText",
            &[
                ("text", "String", "required", "The text."),
                ("radius", "f64", "4.0", "The pool of light's radius, in ems."),
                ("dim", "f64", "0.2", "How visible the unlit text is, from 0 to 1."),
                ("color", "Option<String>", "var(--foreground)", "The light's color, any CSS color."),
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
            <SpotlightText text="FIND THE LIGHT" />
        </p>
    }
}
// </hero>

// <tune>
fn tune() -> impl IntoView {
    view! {
        <p class="max-w-md text-center text-xl font-medium leading-relaxed">
            <SpotlightText color="oklch(0.85 0.15 90)" dim=0.08 radius=2.5 text="A small warm torch over nearly black words." />
        </p>
    }
}
// </tune>
