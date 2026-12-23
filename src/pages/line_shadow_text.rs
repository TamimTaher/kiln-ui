use crate::site::Doc;
use crate::ui::line_shadow_text::LineShadowText;
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "line-shadow-text",
    group: "Decorative",
    title: "Line Shadow Text",
    icon: crate::icons::NAV_PROSE,
    summary: "Text with a shadow made of fine diagonal lines instead of a solid shade, the lines slowly running through it.",
    intro: "Line Shadow Text casts a hatched shadow. Behind each letter, a little down and to the side, sits a copy of it drawn entirely in thin diagonal lines, like the shading in an engraving or a comic's title, and the lines creep along so the shadow shimmers. Use it for a bold headline that wants a print feel. The shadow is a copy of the text in a pseudo-element, filled with a striped background clipped to its letters, and moved by one CSS keyframe animation. With reduced motion the lines stand still.",
    file: "src/ui/line_shadow_text.rs",
    source: include_str!("../ui/line_shadow_text.rs"),
    depends: &[],
    extra_files: &[],
    crates: &["cargo add leptos --features csr"],
    usage: "use crate::ui::line_shadow_text::LineShadowText;

view! { <h1><LineShadowText text=\"Hatched\" /></h1> }",
    a11y: "The text is real text, read once: the shadow is generated content with empty alternative text. It sits behind the letters and doesn't change their contrast.",
    keys: &[],
    demos: &[
        ("offset", "Offset and Color", "`x` and `y` place the shadow, in ems from the text. `shadow_color` is the lines' color; by default they are the text's own color."),
    ],
    demo_source: include_str!("line_shadow_text.rs"),
    render,
    api: &[
        (
            "LineShadowText",
            &[
                ("text", "String", "required", "The text."),
                ("shadow_color", "Option<String>", "currentColor", "The lines' color, any CSS color."),
                ("x", "f64", "0.07", "How far the shadow sits to the side, in ems."),
                ("y", "f64", "0.07", "How far it sits below, in ems; negative is above."),
                ("duration", "Option<u32>", "14000", "How long the lines take to run through once, in milliseconds."),
                ("class", "String", "\"\"", "Extra classes for the root element."),
            ],
        ),
    ],
};

demos!(hero, offset);

// <hero>
fn hero() -> impl IntoView {
    view! {
        <p class="text-7xl font-black italic tracking-tight">
            <LineShadowText text="SHADOW" />
        </p>
    }
}
// </hero>

// <offset>
fn offset() -> impl IntoView {
    view! {
        <div class="flex flex-col items-center gap-5 text-4xl font-extrabold">
            <LineShadowText shadow_color="var(--destructive)" text="In red ink" />
            <LineShadowText text="Thrown up and left" x={-0.1} y={-0.08} />
        </div>
    }
}
// </offset>
