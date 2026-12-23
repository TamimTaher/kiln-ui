use crate::site::Doc;
use crate::ui::iris_text::IrisText;
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "iris-text",
    group: "Entrance",
    title: "Iris Text",
    icon: crate::icons::NAV_PROSE,
    summary: "Text revealed through a circle that opens from a point, like a camera's iris.",
    intro: "Iris Text opens on a line the way an old film opens on a scene: a circle grows from one point until the whole text shows. The point is the middle by default; move it to open from a corner or from the first letter. Use it for a title card, a reveal after a click, or the last line of a hero. It is one CSS clip-path animation on the text itself, which stays real, selectable text. With reduced motion the text is simply there.",
    file: "src/ui/iris_text.rs",
    source: include_str!("../ui/iris_text.rs"),
    depends: &[],
    extra_files: &[("src/ui/text_fx.rs", include_str!("../ui/text_fx.rs"))],
    crates: &["cargo add leptos --features csr", crate::site::TEXT_WEB],
    usage: "use crate::ui::iris_text::IrisText;

view! { <h2><IrisText text=\"Fade in. Scene one.\" /></h2> }",
    a11y: "The text is real text and is never hidden from screen readers: only what is painted is clipped while the circle opens.",
    keys: &[],
    demos: &[
        ("origin", "Origin", "`origin_x` and `origin_y` place the point the circle opens from, as percentages of the text's box: 0 and 50 open it from the start of the line, 100 and 0 from the top corner at its end."),
    ],
    demo_source: include_str!("iris_text.rs"),
    render,
    api: &[
        (
            "IrisText",
            &[
                ("text", "String", "required", "The text."),
                ("origin_x", "f64", "50.0", "Where the circle opens from across the text, as a percentage."),
                ("origin_y", "f64", "50.0", "Where it opens from down the text, as a percentage."),
                ("duration", "Option<u32>", "900", "How long the circle takes to open, in milliseconds."),
                ("delay", "Option<u32>", "0", "The wait before it opens, in milliseconds."),
                ("trigger", "Trigger", "View", "When it plays: on Mount, or once it scrolls into View."),
                ("class", "String", "\"\"", "Extra classes for the root element."),
            ],
        ),
    ],
};

demos!(hero, origin);

// <hero>
fn hero() -> impl IntoView {
    view! {
        <p class="text-4xl font-semibold tracking-tight">
            <IrisText text="And… action." />
        </p>
    }
}
// </hero>

// <origin>
fn origin() -> impl IntoView {
    view! {
        <div class="flex flex-col items-center gap-3 text-2xl font-semibold tracking-tight">
            <IrisText origin_x=0.0 text="From the first letter" />
            <IrisText duration=1400u32 origin_x=100.0 origin_y=0.0 text="From the far corner, slowly" />
        </div>
    }
}
// </origin>
