use crate::site::Doc;
use crate::ui::curved_loop::CurvedLoop;
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "curved-loop",
    group: "Motion",
    title: "Curved Loop",
    icon: crate::icons::NAV_PROSE,
    summary: "A phrase running endlessly along a curve, like a ticker printed on a ribbon that sags or arches across the page.",
    intro: "Curved Loop is a marquee that doesn't run straight. Your phrase repeats along a curve that dips in the middle like a slack ribbon, or arches like a rainbow, and slides along it without end, entering at one side and leaving at the other. Use it as a divider between sections, a band across a hero, a playful way to say the same three words many times. The curve is an SVG path and the phrase is laid on it; a timer slides it along by a little each tick and starts over after exactly one repeat, so the loop has no seam. With reduced motion the ribbon holds still.",
    file: "src/ui/curved_loop.rs",
    source: include_str!("../ui/curved_loop.rs"),
    depends: &[],
    extra_files: &[("src/ui/text_fx.rs", include_str!("../ui/text_fx.rs"))],
    crates: &["cargo add leptos --features csr", crate::site::TEXT_WEB],
    usage: "use crate::ui::curved_loop::CurvedLoop;

view! { <CurvedLoop text=\"Now open ✦ \" /> }",
    a11y: "Screen readers read the phrase once as plain text from a visually hidden copy; the repeating ribbon is hidden from them. It never stops by itself, so keep it decorative.",
    keys: &[],
    demos: &[
        ("arch", "Arch and Speed", "`curve` is how far the middle of the path sits below its ends, on a grid 1000 wide: positive sags, negative arches, 0 is flat. `speed` is how fast the phrase travels along it, and negative runs it backward."),
    ],
    demo_source: include_str!("curved_loop.rs"),
    render,
    api: &[
        (
            "CurvedLoop",
            &[
                ("text", "String", "required", "The phrase, repeated along the curve. End it with a separator."),
                ("curve", "f64", "70.0", "How far the middle of the path sits below its ends, on a grid 1000 wide; negative arches."),
                ("speed", "f64", "70.0", "How fast the phrase travels, in grid units a second; negative runs backward."),
                ("class", "String", "\"\"", "Extra classes for the root element."),
            ],
        ),
    ],
};

demos!(hero, arch);

// <hero>
fn hero() -> impl IntoView {
    view! { <CurvedLoop class="w-full max-w-2xl font-bold uppercase" text="Fired in a kiln ✦ Built with Leptos ✦ " /> }
}
// </hero>

// <arch>
fn arch() -> impl IntoView {
    view! {
        <CurvedLoop class="w-full max-w-xl font-semibold text-muted-foreground" curve={-90.0} speed={-140.0} text="over the top • " />
    }
}
// </arch>
