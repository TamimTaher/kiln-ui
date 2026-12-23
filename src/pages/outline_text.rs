use crate::site::Doc;
use crate::ui::outline_text::OutlineText;
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "outline-text",
    group: "Decorative",
    title: "Outline Text",
    icon: crate::icons::NAV_PROSE,
    summary: "Hollow lettering, drawn as an outline alone, that fills with color from the baseline up when hovered.",
    intro: "Outline Text draws a word as its outline: a thin stroke around each letter and nothing inside. Hover it, or focus the link it sits in, and color rises through the letters from the bottom until they're solid; leave, and it drains away. Use it for a huge headline that shouldn't weigh much, a list of links where the hovered one fills in, or the quiet half of a two-part title. The outline is a text stroke and the fill is a background clipped to the letters, grown by a CSS transition. With reduced motion the fill appears at once.",
    file: "src/ui/outline_text.rs",
    source: include_str!("../ui/outline_text.rs"),
    depends: &[],
    extra_files: &[],
    crates: &["cargo add leptos --features csr"],
    usage: "use crate::ui::outline_text::OutlineText;

view! { <h1><OutlineText text=\"Hollow\" /></h1> }",
    a11y: "The text is real text and reads as usual. A thin outline is low on contrast by nature: keep it large and heavy, and don't put anything essential only in the unfilled state. It fills when a link or button around it takes keyboard focus as well as on hover. In forced-colors mode it is plain text.",
    keys: &[],
    demos: &[
        ("links", "In a List", "Each word fills as you reach it, by pointer or by Tab. `fill_color` is what rises through the letters and `stroke` the outline's width in ems; `filled` starts a word solid."),
    ],
    demo_source: include_str!("outline_text.rs"),
    render,
    api: &[
        (
            "OutlineText",
            &[
                ("text", "String", "required", "The text."),
                ("stroke", "f64", "0.03", "The outline's width, in ems."),
                ("color", "Option<String>", "currentColor", "The outline's color, any CSS color."),
                ("fill_color", "Option<String>", "the outline's color", "The color that rises through the letters."),
                ("filled", "bool", "false", "Starts the text filled."),
                ("duration", "Option<u32>", "450", "How long the fill takes, in milliseconds."),
                ("class", "String", "\"\"", "Extra classes for the root element."),
            ],
        ),
    ],
};

demos!(hero, links);

// <hero>
fn hero() -> impl IntoView {
    view! {
        <p class="text-8xl font-black tracking-tight">
            <OutlineText text="HOLLOW" />
        </p>
    }
}
// </hero>

// <links>
fn links() -> impl IntoView {
    view! {
        <nav aria-label="Example" class="flex flex-col items-center gap-1 text-5xl font-extrabold">
            <a class="outline-none" href="#work"><OutlineText fill_color="var(--foreground)" text="Work" /></a>
            <a class="outline-none" href="#about"><OutlineText fill_color="var(--foreground)" text="About" /></a>
            <a class="outline-none" href="#contact"><OutlineText fill_color="var(--destructive)" filled=true stroke=0.02 text="Contact" /></a>
        </nav>
    }
}
// </links>
