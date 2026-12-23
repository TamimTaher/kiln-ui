use crate::site::Doc;
use crate::ui::ripple_text::RippleText;
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "ripple-text",
    group: "Interactive",
    title: "Ripple Text",
    icon: crate::icons::NAV_PROSE,
    summary: "Press a letter and a ripple runs out from it both ways: each letter hops in turn, the further the later.",
    intro: "Ripple Text answers a press like a pond answers a stone. The letter you press jumps first, then its neighbors, then theirs, the hop travelling out to both ends of the line and fading as it goes. Press somewhere else and a new ripple starts from there. Use it for a headline that rewards a click, a logo, a celebratory word. The press works out which letter is nearest and writes its place to the line; every letter runs the same CSS keyframe animation, delayed by how far it is from that place. With reduced motion nothing moves.",
    file: "src/ui/ripple_text.rs",
    source: include_str!("../ui/ripple_text.rs"),
    depends: &[],
    extra_files: &[("src/ui/text_fx.rs", include_str!("../ui/text_fx.rs"))],
    crates: &["cargo add leptos --features csr", crate::site::TEXT_WEB],
    usage: "use crate::ui::ripple_text::RippleText;

view! { <h2><RippleText text=\"Press any letter\" /></h2> }",
    a11y: "Screen readers read the text once as plain text from a visually hidden copy; the hopping letters are hidden from them. The ripple is play: it does nothing, so there is nothing for the keyboard to miss.",
    keys: &[],
    demos: &[
        ("tune", "Speed and Height", "`stagger` is how long the ripple takes to pass from one letter to the next, 35 ms by default, and `height` how high each letter hops, in ems."),
    ],
    demo_source: include_str!("ripple_text.rs"),
    render,
    api: &[
        (
            "RippleText",
            &[
                ("text", "String", "required", "The text."),
                ("stagger", "u32", "35", "How long the ripple takes to pass from one letter to the next, in milliseconds."),
                ("height", "f64", "0.35", "How high each letter hops, in ems."),
                ("class", "String", "\"\"", "Extra classes for the root element."),
            ],
        ),
    ],
};

demos!(hero, tune);

// <hero>
fn hero() -> impl IntoView {
    view! {
        <p class="text-6xl font-extrabold tracking-tight">
            <RippleText text="Make a splash" />
        </p>
    }
}
// </hero>

// <tune>
fn tune() -> impl IntoView {
    view! {
        <div class="flex flex-col items-center gap-4 text-3xl font-bold">
            <RippleText height=0.7 stagger=90 text="A slow, tall swell" />
            <RippleText height=0.15 stagger=12 text="A quick shiver down the line" />
        </div>
    }
}
// </tune>
