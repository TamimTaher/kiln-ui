use crate::site::Doc;
use crate::ui::spiral_text::SpiralText;
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "spiral-text",
    group: "Motion",
    title: "Spiral Text",
    icon: crate::icons::NAV_PROSE,
    summary: "A sentence wound into a spiral, starting at the rim and coiling in toward the middle, turning slowly.",
    intro: "Spiral Text winds a sentence inward. It starts at the outer edge and follows a spiral toward the center, each letter standing on the curve, evenly spaced however tight the coil gets; the whole thing turns slowly, so the words seem to drain toward the middle or unwind from it. Use it for a poem, a hypnotic poster, the label on a record. Give it enough text to make a few turns; what doesn't fit before the coil closes is left off. Each letter's angle and distance from the center are worked out when the text is set, and the turning is one CSS keyframe animation. With reduced motion the spiral doesn't turn.",
    file: "src/ui/spiral_text.rs",
    source: include_str!("../ui/spiral_text.rs"),
    depends: &[],
    extra_files: &[],
    crates: &["cargo add leptos --features csr"],
    usage: "use crate::ui::spiral_text::SpiralText;

view! { <SpiralText text=\"Round and round and round it goes, and where it stops nobody knows.\" /> }",
    a11y: "Screen readers read the whole text once as plain text from a visually hidden copy, including any part the spiral had no room for; the coiled letters are hidden from them. Text in a spiral is hard to read, and harder turning: it is a picture of words, so keep the words elsewhere too if they matter.",
    keys: &[],
    demos: &[
        ("tune", "Coil", "`radius` is the spiral's outer radius and `gap` the distance from one turn to the next, both in ems of the text's size. `reverse` turns it the other way; `duration` is one full turn."),
    ],
    demo_source: include_str!("spiral_text.rs"),
    render,
    api: &[
        (
            "SpiralText",
            &[
                ("text", "String", "required", "The text, wound from the rim inward."),
                ("radius", "f64", "6.0", "The spiral's outer radius, in ems of the text's size."),
                ("gap", "f64", "1.25", "The distance from one turn to the next, in ems."),
                ("duration", "Option<u32>", "40000", "One full turn, in milliseconds."),
                ("reverse", "bool", "false", "Turns counterclockwise."),
                ("class", "String", "\"\"", "Extra classes for the root element."),
            ],
        ),
        (
            "spiral",
            &[
                ("count, radius, gap", "usize, f64, f64", "required", "Returns each letter's angle in degrees and its distance from the center."),
            ],
        ),
    ],
};

demos!(hero, tune);

// <hero>
fn hero() -> impl IntoView {
    view! {
        <SpiralText class="text-sm font-medium" text="Round and round and round it goes, and where it stops nobody knows, though if you follow it far enough you will find the middle of things." />
    }
}
// </hero>

// <tune>
fn tune() -> impl IntoView {
    view! {
        <SpiralText class="text-xs uppercase tracking-wide text-muted-foreground" duration=20000u32 gap=1.6 radius=5.5 reverse=true text="a looser coil with more air between its turns, unwinding slowly the other way • " />
    }
}
// </tune>
