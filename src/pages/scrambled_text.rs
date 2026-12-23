use crate::site::Doc;
use crate::ui::scrambled_text::ScrambledText;
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "scrambled-text",
    group: "Decode",
    title: "Scrambled Text",
    icon: crate::icons::NAV_PROSE,
    summary: "Text that scrambles under the pointer: the letters you pass over turn to symbols, then find themselves again.",
    intro: "Scrambled Text is calm until you touch it. Move the pointer across the line and the letters near it break into changing symbols, as if the pointer were interference; move on and they settle back, a moment later, into what they were. Use it for a paragraph in a hero, a tagline or a credit that rewards curiosity. The scramble is a timer redrawing the letters you marked on the way past. Nothing happens on touch screens or with reduced motion: the text is simply text.",
    file: "src/ui/scrambled_text.rs",
    source: include_str!("../ui/scrambled_text.rs"),
    depends: &[],
    extra_files: &[("src/ui/text_fx.rs", include_str!("../ui/text_fx.rs"))],
    crates: &["cargo add leptos --features csr", crate::site::TEXT_WEB],
    usage: "use crate::ui::scrambled_text::ScrambledText;

view! { <p><ScrambledText text=\"Run your pointer across this line.\" /></p> }",
    a11y: "Screen readers read the text once, from a visually hidden copy; the letters that scramble are hidden from them. The effect needs a pointer and carries no information.",
    keys: &[],
    demos: &[
        ("reach", "Reach", "`radius` is how far from the pointer letters scramble, 70 pixels by default, and `duration` how long each stays scrambled after the pointer has passed. `pool` is what they scramble into."),
    ],
    demo_source: include_str!("scrambled_text.rs"),
    render,
    api: &[
        (
            "ScrambledText",
            &[
                ("text", "String", "required", "The text."),
                ("radius", "f64", "70.0", "How far from the pointer letters scramble, in pixels."),
                ("duration", "u32", "450", "How long a letter stays scrambled once the pointer has passed, in milliseconds."),
                ("pool", "String", "symbols", "The characters letters scramble into."),
                ("class", "String", "\"\"", "Extra classes for the root element."),
            ],
        ),
    ],
};

demos!(hero, reach);

// <hero>
fn hero() -> impl IntoView {
    view! {
        <p class="max-w-md text-center font-mono text-lg leading-relaxed">
            <ScrambledText text="Nothing here is quite as fixed as it looks. Run your pointer over these words and see." />
        </p>
    }
}
// </hero>

// <reach>
fn reach() -> impl IntoView {
    view! {
        <p class="font-mono text-2xl font-semibold">
            <ScrambledText duration=1200 pool="01" radius=140.0 text="A WIDE, SLOW DISTURBANCE" />
        </p>
    }
}
// </reach>
