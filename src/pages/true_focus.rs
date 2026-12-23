use crate::site::Doc;
use crate::ui::true_focus::TrueFocus;
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "true-focus",
    group: "Interactive",
    title: "True Focus",
    icon: crate::icons::NAV_PROSE,
    summary: "A sentence out of focus except for one word, held in a viewfinder's corner marks that glide from word to word.",
    intro: "True Focus looks at a sentence through a camera. Every word is soft except one, which is sharp and framed by four corner marks, like the focus box in a viewfinder; then the box slides to the next word and the focus goes with it. It can walk the sentence by itself or follow the pointer, the word under it snapping sharp. Use it for a short claim where each word deserves a beat: Design. Build. Ship. The blur is a CSS filter on the other words, and the frame is one element moved and resized to fit whichever word is current. With reduced motion the frame jumps and nothing blurs in or out.",
    file: "src/ui/true_focus.rs",
    source: include_str!("../ui/true_focus.rs"),
    depends: &[],
    extra_files: &[("src/ui/text_fx.rs", include_str!("../ui/text_fx.rs"))],
    crates: &["cargo add leptos --features csr", crate::site::TEXT_WEB],
    usage: "use crate::ui::true_focus::TrueFocus;

view! { <h2><TrueFocus text=\"Design Build Ship\" /></h2> }",
    a11y: "The text is real text, read as one sentence however it is focused: blur doesn't hide words from screen readers. The frame is decoration. With `manual`, focus follows the pointer only; it is not a control.",
    keys: &[],
    demos: &[
        ("manual", "Following the Pointer", "`manual` stops the walk: the word under the pointer takes the focus. `blur` is how soft the other words are, in ems, and `color` the frame's color."),
    ],
    demo_source: include_str!("true_focus.rs"),
    render,
    api: &[
        (
            "TrueFocus",
            &[
                ("text", "String", "required", "The sentence; each word takes the focus in turn."),
                ("manual", "bool", "false", "Focus follows the pointer instead of walking by itself."),
                ("duration", "u32", "1600", "How long each word holds the focus, in milliseconds."),
                ("blur", "f64", "0.1", "How soft the other words are, in ems."),
                ("color", "Option<String>", "currentColor", "The frame's color, any CSS color."),
                ("class", "String", "\"\"", "Extra classes for the root element."),
            ],
        ),
    ],
};

demos!(hero, manual);

// <hero>
fn hero() -> impl IntoView {
    view! {
        <p class="text-5xl font-bold tracking-tight">
            <TrueFocus text="Measure twice, cut once" />
        </p>
    }
}
// </hero>

// <manual>
fn manual() -> impl IntoView {
    view! {
        <p class="text-3xl font-semibold">
            <TrueFocus blur=0.2 color="var(--destructive)" manual=true text="Point at any word here" />
        </p>
    }
}
// </manual>
