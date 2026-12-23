use crate::site::Doc;
use crate::ui::echo_text::EchoText;
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "echo-text",
    group: "Decorative",
    title: "Echo Text",
    icon: crate::icons::NAV_PROSE,
    summary: "A word with fading copies of itself trailing behind, spreading out and drawing back like an echo.",
    intro: "Echo Text repeats a word behind itself. A few copies, each fainter than the last, slide out from under the text in one direction, hang there, and draw back in, over and over. It gives a title depth and a slow pulse without moving the title itself. Use it large, for a single word or a short name. The copies are stacked behind the text and moved by one CSS keyframe animation, each going a step further than the one above it. With reduced motion the copies rest spread out.",
    file: "src/ui/echo_text.rs",
    source: include_str!("../ui/echo_text.rs"),
    depends: &[],
    extra_files: &[],
    crates: &["cargo add leptos --features csr"],
    usage: "use crate::ui::echo_text::EchoText;

view! { <h1><EchoText text=\"Hello\" /></h1> }",
    a11y: "The word is read once: the copies behind it are decoration, hidden from screen readers. Keep the echoes faint enough that the word in front stays the clear one.",
    keys: &[],
    demos: &[
        ("direction", "Direction and Count", "`x` and `y` are how far each copy steps from the one above it, in ems; negative `y` is up. `copies` is how many there are, 4 by default."),
    ],
    demo_source: include_str!("echo_text.rs"),
    render,
    api: &[
        (
            "EchoText",
            &[
                ("text", "String", "required", "The text."),
                ("copies", "u32", "4", "How many echoes trail behind."),
                ("x", "f64", "0.07", "How far each copy steps sideways from the one above it, in ems."),
                ("y", "f64", "-0.07", "How far each steps down, in ems; negative is up."),
                ("duration", "Option<u32>", "3200", "One spread out and back, in milliseconds."),
                ("class", "String", "\"\"", "Extra classes for the root element."),
            ],
        ),
    ],
};

demos!(hero, direction);

// <hero>
fn hero() -> impl IntoView {
    view! {
        <p class="text-7xl font-black tracking-tight">
            <EchoText text="ECHO" />
        </p>
    }
}
// </hero>

// <direction>
fn direction() -> impl IntoView {
    view! {
        <div class="flex flex-wrap items-center justify-center gap-12 text-4xl font-extrabold">
            <EchoText copies=6 text="Down" x=0.0 y=0.09 />
            <EchoText copies=3 duration=1800u32 text="Sideways" x=0.16 y=0.0 />
        </div>
    }
}
// </direction>
