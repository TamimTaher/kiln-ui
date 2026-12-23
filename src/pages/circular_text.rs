use crate::site::Doc;
use crate::ui::circular_text::CircularText;
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "circular-text",
    group: "Motion",
    title: "Circular Text",
    icon: crate::icons::NAV_PROSE,
    summary: "Text set around a circle, like the lettering on a seal or a coin, turning slowly.",
    intro: "Circular Text bends a phrase into a ring. The characters are spaced evenly around a circle, each standing on it with its feet toward the center, and the whole ring turns at a steady crawl; hover it and it stops so the words can be read. Use it for a badge around a logo, a scroll-down cue around an arrow, a stamp of approval. Put a separator at the end of the phrase, a dot or a star, so its two ends don't run together. Each character is placed with a rotation worked out from its place in the phrase, and the turn is one CSS keyframe animation. With reduced motion the ring doesn't turn.",
    file: "src/ui/circular_text.rs",
    source: include_str!("../ui/circular_text.rs"),
    depends: &[],
    extra_files: &[],
    crates: &["cargo add leptos --features csr"],
    usage: "use crate::ui::circular_text::CircularText;

view! { <CircularText text=\"SCROLL DOWN • SCROLL DOWN • \" /> }",
    a11y: "Screen readers read the phrase once as plain text from a visually hidden copy; the ring of letters is hidden from them. Text on a circle is slow to read: keep it short, and never put the only copy of something important there. The ring stops while hovered.",
    keys: &[],
    demos: &[
        ("tune", "Size and Direction", "`radius` is the circle's radius, in ems of the text's size, 4.5 by default; pick it so the phrase goes all the way round. `reverse` turns it the other way and `duration` is one full turn."),
    ],
    demo_source: include_str!("circular_text.rs"),
    render,
    api: &[
        (
            "CircularText",
            &[
                ("text", "String", "required", "The phrase, set once round the circle."),
                ("radius", "f64", "4.5", "The circle's radius, in ems of the text's size."),
                ("duration", "Option<u32>", "16000", "One full turn, in milliseconds."),
                ("reverse", "bool", "false", "Turns counterclockwise."),
                ("class", "String", "\"\"", "Extra classes for the root element."),
            ],
        ),
    ],
};

demos!(hero, tune);

// <hero>
fn hero() -> impl IntoView {
    view! { <CircularText class="text-sm font-semibold uppercase tracking-widest" text="Made by hand • Fired in a kiln • " /> }
}
// </hero>

// <tune>
fn tune() -> impl IntoView {
    view! {
        <div class="flex flex-wrap items-center justify-center gap-10">
            <CircularText class="text-xs font-medium uppercase" duration=8000u32 radius=3.2 text="new • new • new • new • " />
            <CircularText class="text-base font-bold" radius=5.5 reverse=true text="Counterclockwise, for a change ✦ " />
        </div>
    }
}
// </tune>
