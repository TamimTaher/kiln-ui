use crate::site::Doc;
use crate::ui::gloss_text::GlossText;
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "gloss-text",
    group: "Decorative",
    title: "Gloss Text",
    icon: crate::icons::NAV_PROSE,
    summary: "Lettering like molded plastic: a lighter upper half, a crisp line where the light ends, and a shine that wipes across on hover.",
    intro: "Gloss Text gives letters the wet-plastic look of an early web badge or a candy wrapper: the top half of each is a paler tint, there's a hard line where the reflection stops, and the bottom is the full color. Hover it and a band of shine runs across once. Pick the plastic's color. Use it for a call-out, a logo or a playful button label. The body is a gradient built from your color and the shine is a second layer moved by a CSS transition; with `shine_loop` it passes on a timer instead. With reduced motion the shine doesn't move.",
    file: "src/ui/gloss_text.rs",
    source: include_str!("../ui/gloss_text.rs"),
    depends: &[],
    extra_files: &[],
    crates: &["cargo add leptos --features csr"],
    usage: "use crate::ui::gloss_text::GlossText;

view! { <h2><GlossText text=\"Brand new\" /></h2> }",
    a11y: "The text is real text and reads as usual. The upper half is lighter than the color you give it: check that tint's contrast too. In forced-colors mode the gloss is dropped and the text takes the system color.",
    keys: &[],
    demos: &[
        ("color", "Color and Loop", "`color` is the plastic, any CSS color. `shine_loop` sends the shine across on a timer, with no need to hover."),
    ],
    demo_source: include_str!("gloss_text.rs"),
    render,
    api: &[
        (
            "GlossText",
            &[
                ("text", "String", "required", "The text."),
                ("color", "Option<String>", "a blue", "The plastic's color, any CSS color."),
                ("shine_loop", "bool", "false", "Sends the shine across on a timer instead of on hover."),
                ("duration", "Option<u32>", "800", "One pass of the shine, in milliseconds."),
                ("class", "String", "\"\"", "Extra classes for the root element."),
            ],
        ),
    ],
};

demos!(hero, color);

// <hero>
fn hero() -> impl IntoView {
    view! {
        <p class="text-7xl font-black tracking-tight">
            <GlossText text="Glossy" />
        </p>
    }
}
// </hero>

// <color>
fn color() -> impl IntoView {
    view! {
        <div class="flex flex-wrap items-center justify-center gap-8 text-4xl font-extrabold">
            <GlossText color="oklch(0.62 0.22 20)" text="Cherry" />
            <GlossText color="oklch(0.7 0.18 150)" shine_loop=true text="Lime" />
        </div>
    }
}
// </color>
