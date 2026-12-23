use crate::site::Doc;
use crate::ui::rainbow_text::RainbowText;
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "rainbow-text",
    group: "Decorative",
    title: "Rainbow Text",
    icon: crate::icons::NAV_PROSE,
    summary: "The whole spectrum laid along a line, one hue per letter, turning steadily so the colors run through the word.",
    intro: "Rainbow Text colors each letter a step further round the color wheel than the one before, then turns the wheel: red runs into orange into yellow, down the word and round again. The hues are spaced evenly to the eye, so no band looks brighter or muddier than its neighbors. Use it for pride, for play, for a kids' menu, for the word rainbow. For a gradient that flows through the letters as one sheet, use Gradient Text; this one colors letter by letter, so each stays a single solid color. One angle, a registered CSS property, turns on a keyframe animation and every letter works out its hue from it. With reduced motion the rainbow holds still.",
    file: "src/ui/rainbow_text.rs",
    source: include_str!("../ui/rainbow_text.rs"),
    depends: &[],
    extra_files: &[("src/ui/text_fx.rs", include_str!("../ui/text_fx.rs"))],
    crates: &["cargo add leptos --features csr", crate::site::TEXT_WEB],
    usage: "use crate::ui::rainbow_text::RainbowText;

view! { <h2><RainbowText text=\"Over the rainbow\" /></h2> }",
    a11y: "Screen readers read the text once as plain text from a visually hidden copy; the colored letters are hidden from them. Every letter passes through every hue: `lightness` and `chroma` set them all, so check the lightest hue, yellow, against your page.",
    keys: &[],
    demos: &[
        ("spread", "Spread and Speed", "`spread` is how many degrees of hue separate one letter from the next, 16 by default: a small spread shows a slice of the spectrum, a large one several whole rainbows. `duration` is one full turn."),
    ],
    demo_source: include_str!("rainbow_text.rs"),
    render,
    api: &[
        (
            "RainbowText",
            &[
                ("text", "String", "required", "The text."),
                ("spread", "f64", "16.0", "Degrees of hue between one letter and the next."),
                ("duration", "Option<u32>", "6000", "One full turn of the wheel, in milliseconds."),
                ("lightness", "f64", "0.72", "Every hue's lightness, from 0 to 1, in OKLCH."),
                ("chroma", "f64", "0.19", "Every hue's chroma, in OKLCH."),
                ("class", "String", "\"\"", "Extra classes for the root element."),
            ],
        ),
    ],
};

demos!(hero, spread);

// <hero>
fn hero() -> impl IntoView {
    view! {
        <p class="text-6xl font-extrabold tracking-tight">
            <RainbowText text="Full spectrum" />
        </p>
    }
}
// </hero>

// <spread>
fn spread() -> impl IntoView {
    view! {
        <div class="flex flex-col items-center gap-3 text-3xl font-bold">
            <RainbowText duration=12000u32 spread=4.0 text="A slow, narrow band" />
            <RainbowText duration=2500u32 spread=40.0 text="Fast and tightly wound" />
        </div>
    }
}
// </spread>
