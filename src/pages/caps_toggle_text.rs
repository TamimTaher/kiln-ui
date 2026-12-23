use crate::site::Doc;
use crate::ui::caps_toggle_text::CapsToggleText;
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "caps-toggle-text",
    group: "Cycling",
    title: "Caps Toggle Text",
    icon: crate::icons::NAV_PROSE,
    summary: "A line that keeps changing its capitals: lowercase, UPPERCASE, Title Case, the change sweeping through it letter by letter.",
    intro: "Caps Toggle Text cycles one line through three ways of writing it. A change starts at the first letter and runs to the last, so for a moment the line is half shouting; then it rests and the next change begins. Use it for a playful headline, a type specimen, or a label that should look alive without moving anywhere. A timer walks the line and swaps each letter for its other case. With reduced motion the whole line changes at once.",
    file: "src/ui/caps_toggle_text.rs",
    source: include_str!("../ui/caps_toggle_text.rs"),
    depends: &[],
    extra_files: &[("src/ui/text_fx.rs", include_str!("../ui/text_fx.rs"))],
    crates: &["cargo add leptos --features csr", crate::site::TEXT_WEB],
    usage: "use crate::ui::caps_toggle_text::CapsToggleText;

view! { <CapsToggleText text=\"make some noise\" /> }",
    a11y: "Screen readers read the text once, as you wrote it, from a visually hidden copy; the changing letters are hidden from them.",
    keys: &[],
    demos: &[
        ("timing", "Timing", "`speed` is the time per letter, 55 ms by default, and `hold` how long each form rests before the next change, 1400 ms."),
    ],
    demo_source: include_str!("caps_toggle_text.rs"),
    render,
    api: &[
        (
            "CapsToggleText",
            &[
                ("text", "String", "required", "The text."),
                ("speed", "u32", "55", "The time per letter, in milliseconds."),
                ("hold", "u32", "1400", "How long each form rests, in milliseconds."),
                ("class", "String", "\"\"", "Extra classes for the root element."),
            ],
        ),
        (
            "Caps",
            &[
                ("Lower", "variant", "", "all lowercase"),
                ("Upper", "variant", "", "ALL CAPITALS"),
                ("Title", "variant", "", "Each Word Capitalized"),
            ],
        ),
    ],
};

demos!(hero, timing);

// <hero>
fn hero() -> impl IntoView {
    view! {
        <p class="text-4xl font-semibold tracking-tight">
            <CapsToggleText text="make some noise" />
        </p>
    }
}
// </hero>

// <timing>
fn timing() -> impl IntoView {
    view! {
        <p class="text-xl text-muted-foreground">
            <CapsToggleText hold=600 speed=25 text="read the fine print" />
        </p>
    }
}
// </timing>
