use crate::site::Doc;
use crate::ui::button::{Button, Variant};
use crate::ui::paint_text::PaintText;
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "paint-text",
    group: "Interactive",
    title: "Paint Text",
    icon: crate::icons::NAV_PROSE,
    summary: "Outlined letters you color in with the pointer: each fills as the brush passes over it, and stays filled.",
    intro: "Paint Text starts as an outline and waits for a brush. Move the pointer over the letters and each one fills with paint as you reach it, and keeps it; work your way along and the whole word is colored in, which it can tell you about. Use it for an interactive headline, a child's name on a party page, or a small game: color the word to continue. Moving over the text marks the letters within the brush's reach as painted, and a CSS transition fills them. With reduced motion the letters fill at once.",
    file: "src/ui/paint_text.rs",
    source: include_str!("../ui/paint_text.rs"),
    depends: &[],
    extra_files: &[("src/ui/text_fx.rs", include_str!("../ui/text_fx.rs"))],
    crates: &["cargo add leptos --features csr", crate::site::TEXT_WEB],
    usage: "use crate::ui::paint_text::PaintText;

view! { <h2><PaintText text=\"Color me in\" /></h2> }",
    a11y: "Screen readers read the text once as plain text from a visually hidden copy; the paintable letters are hidden from them. Painting needs a pointer, so never put a required step behind it without another way through.",
    keys: &[],
    demos: &[
        ("done", "When It's Done", "`on_complete` is called once every letter is painted. `color` is the paint and `radius` the brush's reach; `reset_after` clears the paint that many milliseconds after the pointer leaves."),
    ],
    demo_source: include_str!("paint_text.rs"),
    render,
    api: &[
        (
            "PaintText",
            &[
                ("text", "String", "required", "The text."),
                ("color", "Option<String>", "currentColor", "The paint, any CSS color."),
                ("radius", "f64", "24.0", "The brush's reach around the pointer, in pixels."),
                ("reset_after", "u32", "0", "Clears the paint this many milliseconds after the pointer leaves; 0 keeps it."),
                ("on_complete", "Option<Callback<()>>", "None", "Called once every letter is painted."),
                ("class", "String", "\"\"", "Extra classes for the root element."),
            ],
        ),
    ],
};

demos!(hero, done);

// <hero>
fn hero() -> impl IntoView {
    view! {
        <p class="text-7xl font-black tracking-tight">
            <PaintText text="COLOR ME" />
        </p>
    }
}
// </hero>

// <done>
fn done() -> impl IntoView {
    let done = RwSignal::new(false);
    view! {
        <div class="flex flex-col items-center gap-3">
            <p class="text-4xl font-extrabold">
                <PaintText color="oklch(0.7 0.2 150)" radius=40.0 reset_after=2500 text="Paint to unlock" on_complete=move |_| done.set(true) />
            </p>
            <Button disabled=Signal::derive(move || !done.get()) variant=Variant::Outline on:click=move |_| done.set(false)>
                {move || if done.get() { "Unlocked: lock again" } else { "Locked" }}
            </Button>
        </div>
    }
}
// </done>
