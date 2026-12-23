use crate::site::Doc;
use crate::ui::stamp_text::StampText;
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "stamp-text",
    group: "Entrance",
    title: "Stamp Text",
    icon: crate::icons::NAV_PROSE,
    summary: "A word slammed onto the page like a rubber stamp: it lands big, a little crooked, and settles into its inked frame.",
    intro: "Stamp Text marks something the way an office stamp would: the word comes down from close to the reader, hits the page slightly rotated, and settles inside a double-ruled frame in ink color. Use it for a status that is a verdict: Approved, Paid, Sold out, Draft. The frame, the tilt and the ink are CSS on the text itself, and the landing is one keyframe animation. With reduced motion the stamp is already on the page.",
    file: "src/ui/stamp_text.rs",
    source: include_str!("../ui/stamp_text.rs"),
    depends: &[],
    extra_files: &[("src/ui/text_fx.rs", include_str!("../ui/text_fx.rs"))],
    crates: &["cargo add leptos --features csr", crate::site::TEXT_WEB],
    usage: "use crate::ui::stamp_text::StampText;

view! { <StampText text=\"Approved\" /> }",
    a11y: "The word is real text, read once by screen readers. A stamp is visual emphasis: where the status matters, say it in the surrounding text too. The default ink is the theme's destructive red; check your own color's contrast.",
    keys: &[],
    demos: &[
        ("ink", "Ink and Tilt", "`color` is the ink, any CSS color, and `rotate` the tilt in degrees, -8 by default. `delay` holds a stamp back so two land one after the other."),
    ],
    demo_source: include_str!("stamp_text.rs"),
    render,
    api: &[
        (
            "StampText",
            &[
                ("text", "String", "required", "The text."),
                ("color", "Option<String>", "var(--destructive)", "The ink, any CSS color."),
                ("rotate", "f64", "-8.0", "The tilt it lands at, in degrees."),
                ("delay", "Option<u32>", "0", "The wait before it lands, in milliseconds."),
                ("trigger", "Trigger", "View", "When it plays: on Mount, or once it scrolls into View."),
                ("class", "String", "\"\"", "Extra classes for the root element."),
            ],
        ),
    ],
};

demos!(hero, ink);

// <hero>
fn hero() -> impl IntoView {
    view! { <StampText class="text-4xl" text="Approved" /> }
}
// </hero>

// <ink>
fn ink() -> impl IntoView {
    view! {
        <div class="flex flex-wrap items-center justify-center gap-10 text-2xl">
            <StampText color="var(--success)" rotate=6.0 text="Paid" />
            <StampText color="var(--muted-foreground)" delay=450u32 rotate={-3.0} text="Draft" />
        </div>
    }
}
// </ink>
