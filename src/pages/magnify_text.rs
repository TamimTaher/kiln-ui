use crate::site::Doc;
use crate::ui::magnify_text::MagnifyText;
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "magnify-text",
    group: "Interactive",
    title: "Magnify Text",
    icon: crate::icons::NAV_PROSE,
    summary: "Letters that grow as the pointer passes, the nearest most, like icons in a dock or print under a reading glass.",
    intro: "Magnify Text enlarges whatever the pointer is over. The letter under it swells, its neighbors a little less, theirs less again, and the line makes room, so a bump of big type travels along with the pointer. Use it for a row of links, a long word people might want to inspect, or a headline that plays. Each letter's size comes from how near the pointer is, written to it as a CSS variable, with a little space added either side so the grown letters don't collide. With reduced motion the letters resize without easing.",
    file: "src/ui/magnify_text.rs",
    source: include_str!("../ui/magnify_text.rs"),
    depends: &[],
    extra_files: &[("src/ui/text_fx.rs", include_str!("../ui/text_fx.rs"))],
    crates: &["cargo add leptos --features csr", crate::site::TEXT_WEB],
    usage: "use crate::ui::magnify_text::MagnifyText;

view! { <h2><MagnifyText text=\"Come closer\" /></h2> }",
    a11y: "Screen readers read the text once as plain text from a visually hidden copy; the moving letters are hidden from them. The effect needs a pointer and carries no information, so nothing is lost on a touch screen or a keyboard.",
    keys: &[],
    demos: &[
        ("tune", "Scale", "`scale` is how large the letter right under the pointer gets, 1.8 times by default. A narrow `radius` magnifies one letter; a wide one, a whole word."),
    ],
    demo_source: include_str!("magnify_text.rs"),
    render,
    api: &[
        (
            "MagnifyText",
            &[
                ("text", "String", "required", "The text."),
                ("radius", "f64", "90.0", "How far from the pointer letters respond, in pixels."),
                ("scale", "f64", "1.8", "How large the letter right under the pointer gets."),
                ("class", "String", "\"\"", "Extra classes for the root element."),
            ],
        ),
    ],
};

demos!(hero, tune);

// <hero>
fn hero() -> impl IntoView {
    view! {
        <p class="text-4xl font-semibold">
            <MagnifyText text="Look a little closer" />
        </p>
    }
}
// </hero>

// <tune>
fn tune() -> impl IntoView {
    view! {
        <div class="flex flex-col items-center gap-8 text-2xl font-medium">
            <MagnifyText radius=40.0 scale=2.6 text="One letter under the glass" />
            <MagnifyText radius=200.0 scale=1.3 text="A whole phrase, barely lifted" />
        </div>
    }
}
// </tune>
