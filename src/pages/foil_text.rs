use crate::site::Doc;
use crate::ui::foil_text::FoilText;
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "foil-text",
    group: "Decorative",
    title: "Foil Text",
    icon: crate::icons::NAV_PROSE,
    summary: "Holographic foil lettering: bands of color that slide across the letters as the pointer moves, like a sticker tilted in the light.",
    intro: "Foil Text prints a word in holographic foil. Left alone, its bands of pink, gold, green and blue drift slowly through the letters; put the pointer on it and they follow the pointer instead, with a streak of white light under it, the way a foil sticker changes as you tilt it. Use it for a badge, a limited edition, a trading-card title. The foil is two gradients clipped to the text, positioned from the pointer's place across the word. With reduced motion the foil doesn't drift, though it still answers the pointer.",
    file: "src/ui/foil_text.rs",
    source: include_str!("../ui/foil_text.rs"),
    depends: &[],
    extra_files: &[("src/ui/text_fx.rs", include_str!("../ui/text_fx.rs"))],
    crates: &["cargo add leptos --features csr", crate::site::TEXT_WEB],
    usage: "use crate::ui::foil_text::FoilText;

view! { <h2><FoilText text=\"Limited edition\" /></h2> }",
    a11y: "The text is real text and reads as usual. Foil colors are light: set it large and on a dark or neutral surface. In forced-colors mode the foil is dropped and the text takes the system color.",
    keys: &[],
    demos: &[
        ("still", "Still Foil", "`drift` false stops the slow drift, so the foil moves only under the pointer. `duration` is one drift across and back, 7000 ms by default."),
    ],
    demo_source: include_str!("foil_text.rs"),
    render,
    api: &[
        (
            "FoilText",
            &[
                ("text", "String", "required", "The text."),
                ("drift", "bool", "true", "Whether the foil drifts while the pointer is away."),
                ("duration", "Option<u32>", "7000", "One drift across and back, in milliseconds."),
                ("class", "String", "\"\"", "Extra classes for the root element."),
            ],
        ),
    ],
};

demos!(hero, still);

// <hero>
fn hero() -> impl IntoView {
    view! {
        <p class="text-6xl font-black tracking-tight">
            <FoilText text="HOLOGRAPHIC" />
        </p>
    }
}
// </hero>

// <still>
fn still() -> impl IntoView {
    view! {
        <div class="flex flex-col items-center gap-3 text-3xl font-extrabold">
            <FoilText drift=false text="Only moves when you do" />
            <FoilText duration=2500u32 text="Restless" />
        </div>
    }
}
// </still>
