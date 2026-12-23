use crate::site::Doc;
use crate::ui::kerning_text::KerningText;
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "kerning-text",
    group: "Interactive",
    title: "Kerning Text",
    icon: crate::icons::NAV_PROSE,
    summary: "A line whose letter spacing follows the pointer: tight at one side of it, flung wide at the other.",
    intro: "Kerning Text ties a line's tracking to where the pointer is across it. At the start edge the letters crowd together; slide toward the end and they spread, until the word is airy and wide; leave and they return to their usual spacing. It's a type specimen you can play like a slider. Use it for a headline about space, focus or breathing room, or to show off a typeface. The pointer's place across the line is written to it as a CSS variable and the letter spacing is worked out from that. The line takes the full width of its container so the letters have room to spread. With reduced motion the spacing changes without easing.",
    file: "src/ui/kerning_text.rs",
    source: include_str!("../ui/kerning_text.rs"),
    depends: &[],
    extra_files: &[("src/ui/text_fx.rs", include_str!("../ui/text_fx.rs"))],
    crates: &["cargo add leptos --features csr", crate::site::TEXT_WEB],
    usage: "use crate::ui::kerning_text::KerningText;

view! { <h1><KerningText text=\"Room to breathe\" /></h1> }",
    a11y: "The text is real text and reads as usual, at any spacing. The effect needs a pointer and carries no information. Very tight or very wide tracking is hard to read: the resting spacing is the text's own.",
    keys: &[],
    demos: &[
        ("range", "Range", "`min` is the spacing at the start edge and `max` at the end, in ems: -0.06 and 0.6 by default. Swap them and the line tightens as the pointer travels."),
    ],
    demo_source: include_str!("kerning_text.rs"),
    render,
    api: &[
        (
            "KerningText",
            &[
                ("text", "String", "required", "The text."),
                ("min", "f64", "-0.06", "The letter spacing with the pointer at the start edge, in ems."),
                ("max", "f64", "0.6", "The letter spacing with the pointer at the end edge, in ems."),
                ("class", "String", "\"\"", "Extra classes for the root element."),
            ],
        ),
    ],
};

demos!(hero, range);

// <hero>
fn hero() -> impl IntoView {
    view! {
        <p class="w-full text-5xl font-bold uppercase">
            <KerningText text="Breathe" />
        </p>
    }
}
// </hero>

// <range>
fn range() -> impl IntoView {
    view! {
        <p class="w-full text-2xl font-medium">
            <KerningText max={-0.08} min=0.35 text="Closing in as you go" />
        </p>
    }
}
// </range>
