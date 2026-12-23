use crate::site::Doc;
use crate::ui::magnet_text::MagnetText;
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "magnet-text",
    group: "Interactive",
    title: "Magnet Text",
    icon: crate::icons::NAV_PROSE,
    summary: "Letters drawn toward the pointer as it comes near, as if it were a magnet passing over filings.",
    intro: "Magnet Text lets the pointer pull the line out of shape. Each letter within reach slides toward the pointer, the nearest ones furthest, so the text bunches up around wherever you are and relaxes behind you. Turn the pull negative and the letters shy away instead. Use it for a headline with some mischief in it. Each letter's shift comes from how near the pointer is and in which direction, written to the letter as CSS variables. With reduced motion the letters move without easing.",
    file: "src/ui/magnet_text.rs",
    source: include_str!("../ui/magnet_text.rs"),
    depends: &[],
    extra_files: &[("src/ui/text_fx.rs", include_str!("../ui/text_fx.rs"))],
    crates: &["cargo add leptos --features csr", crate::site::TEXT_WEB],
    usage: "use crate::ui::magnet_text::MagnetText;

view! { <h2><MagnetText text=\"Come closer\" /></h2> }",
    a11y: "Screen readers read the text once as plain text from a visually hidden copy; the moving letters are hidden from them. The effect needs a pointer and carries no information, so nothing is lost on a touch screen or a keyboard.",
    keys: &[],
    demos: &[
        ("repel", "Repel", "`pull` is how far a letter moves toward the pointer, in ems, 0.4 by default. A negative pull pushes the letters away, so the line parts around the pointer."),
    ],
    demo_source: include_str!("magnet_text.rs"),
    render,
    api: &[
        (
            "MagnetText",
            &[
                ("text", "String", "required", "The text."),
                ("radius", "f64", "90.0", "How far from the pointer letters respond, in pixels."),
                ("pull", "f64", "0.4", "How far a letter moves toward the pointer, in ems; negative pushes it away."),
                ("class", "String", "\"\"", "Extra classes for the root element."),
            ],
        ),
    ],
};

demos!(hero, repel);

// <hero>
fn hero() -> impl IntoView {
    view! {
        <p class="text-6xl font-extrabold tracking-wide">
            <MagnetText text="ATTRACTION" />
        </p>
    }
}
// </hero>

// <repel>
fn repel() -> impl IntoView {
    view! {
        <p class="text-4xl font-bold tracking-wide">
            <MagnetText pull={-0.5} radius=120.0 text="Keep your distance" />
        </p>
    }
}
// </repel>
