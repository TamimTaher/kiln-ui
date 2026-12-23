use crate::site::Doc;
use crate::ui::inertia_text::InertiaText;
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "inertia-text",
    group: "Interactive",
    title: "Inertia Text",
    icon: crate::icons::NAV_PROSE,
    summary: "A word you can drag about: the letters follow one after another like a tail, and spring home when you let go.",
    intro: "Inertia Text gives a word weight. Press on it and drag: the first letter comes with you at once and the rest follow in turn, each a beat behind the one before, so the word trails after the pointer like a kite's tail. Let go and they fly back to the line, the same way, overshooting a little before they settle. Use it for a toy on a landing page or a logo with a secret. The drag writes one offset to the word; every letter moves to it on a springy CSS transition with its own small delay. With reduced motion the letters move together, without the spring.",
    file: "src/ui/inertia_text.rs",
    source: include_str!("../ui/inertia_text.rs"),
    depends: &[],
    extra_files: &[("src/ui/text_fx.rs", include_str!("../ui/text_fx.rs"))],
    crates: &["cargo add leptos --features csr", crate::site::TEXT_WEB],
    usage: "use crate::ui::inertia_text::InertiaText;

view! { <h2><InertiaText text=\"Drag me\" /></h2> }",
    a11y: "Screen readers read the text once as plain text from a visually hidden copy; the draggable letters are hidden from them. Dragging is play, not a control: nothing depends on it and there is no keyboard equivalent.",
    keys: &[],
    demos: &[
        ("lag", "Lag", "`lag` is how far behind its neighbor each letter follows, 22 ms by default. A long lag strings the word out; at 0 it moves as one piece."),
    ],
    demo_source: include_str!("inertia_text.rs"),
    render,
    api: &[
        (
            "InertiaText",
            &[
                ("text", "String", "required", "The text."),
                ("lag", "u32", "22", "How far behind its neighbor each letter follows, in milliseconds."),
                ("class", "String", "\"\"", "Extra classes for the root element."),
            ],
        ),
    ],
};

demos!(hero, lag);

// <hero>
fn hero() -> impl IntoView {
    view! {
        <p class="text-6xl font-black tracking-tight">
            <InertiaText text="Drag me around" />
        </p>
    }
}
// </hero>

// <lag>
fn lag() -> impl IntoView {
    view! {
        <div class="flex flex-col items-center gap-6 text-3xl font-bold">
            <InertiaText lag=70 text="A long, loose tail" />
            <InertiaText lag=0 text="All in one piece" />
        </div>
    }
}
// </lag>
