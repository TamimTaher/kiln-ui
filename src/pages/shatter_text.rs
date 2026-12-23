use crate::site::Doc;
use crate::ui::button::{Button, Variant};
use crate::ui::shatter_text::ShatterText;
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "shatter-text",
    group: "Interactive",
    title: "Shatter Text",
    icon: crate::icons::NAV_PROSE,
    summary: "A word that breaks apart when pressed, its letters flung outward and spinning, then gathers itself back together.",
    intro: "Shatter Text holds together until someone presses it. Then every letter flies off its own way, tumbling and fading, as if the word had been dropped; a moment later the pieces sail back and it is whole again. Each letter's flight is picked at random when the word is made, so no two words break the same. Use it for a 404, a delete confirmation with a sense of humor, or a headline that should be poked. The flight is a CSS transition to each letter's own offset and spin. With reduced motion the word stays whole.",
    file: "src/ui/shatter_text.rs",
    source: include_str!("../ui/shatter_text.rs"),
    depends: &[],
    extra_files: &[("src/ui/text_fx.rs", include_str!("../ui/text_fx.rs"))],
    crates: &["cargo add leptos --features csr", crate::site::TEXT_WEB],
    usage: "use crate::ui::shatter_text::ShatterText;

view! { <h2><ShatterText text=\"Fragile\" /></h2> }",
    a11y: "Screen readers read the text once as plain text from a visually hidden copy, whole, whatever the letters are doing; the pieces are hidden from them. Breaking it is play and does nothing, so there is no keyboard equivalent to miss.",
    keys: &[],
    demos: &[
        ("controlled", "Controlled", "Pass a `shattered` signal to break and mend it from elsewhere. `restore` is how long it stays broken, 1400 ms by default; at 0 it stays in pieces until the signal says otherwise. `spread` is how far the pieces fly, in ems."),
    ],
    demo_source: include_str!("shatter_text.rs"),
    render,
    api: &[
        (
            "ShatterText",
            &[
                ("text", "String", "required", "The text."),
                ("shattered", "Option<RwSignal<bool>>", "None", "Holds whether it is in pieces. Without it the component keeps its own state."),
                ("restore", "u32", "1400", "How long it stays broken before mending, in milliseconds; 0 leaves it broken."),
                ("spread", "f64", "2.5", "How far the pieces fly, in ems."),
                ("class", "String", "\"\"", "Extra classes for the root element."),
            ],
        ),
    ],
};

demos!(hero, controlled);

// <hero>
fn hero() -> impl IntoView {
    view! {
        <p class="text-7xl font-black tracking-tight">
            <ShatterText text="FRAGILE" />
        </p>
    }
}
// </hero>

// <controlled>
fn controlled() -> impl IntoView {
    let shattered = RwSignal::new(false);
    view! {
        <div class="flex flex-col items-center gap-4">
            <p class="text-4xl font-extrabold">
                <ShatterText restore=0 shattered=shattered spread=5.0 text="Handle with care" />
            </p>
            <Button variant=Variant::Outline on:click=move |_| shattered.update(|shattered| *shattered = !*shattered)>
                {move || if shattered.get() { "Put it back" } else { "Drop it" }}
            </Button>
        </div>
    }
}
// </controlled>
