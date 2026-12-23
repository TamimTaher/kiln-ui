use crate::site::Doc;
use crate::ui::text_reveal::TextReveal;
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "text-reveal",
    group: "Interactive",
    title: "Text Reveal",
    icon: crate::icons::NAV_PROSE,
    summary: "A paragraph that reads itself in as you scroll: its words go from faint to full, in order, tied to the page's position.",
    intro: "Text Reveal hands the pace of a paragraph to the scrollbar. The words start faint; as the paragraph travels up the screen they come to full strength one after another, a few at a time, and scrolling back dims them again. The reader sets the speed without knowing it. Use it for a manifesto, a product's one big claim, or the paragraph between two sections of a long page. A scroll listener works out how far the paragraph has travelled and writes that to it as one CSS variable; each word's opacity is worked out from it. The text is real and readable from the start. With reduced motion it is simply at full strength.",
    file: "src/ui/text_reveal.rs",
    source: include_str!("../ui/text_reveal.rs"),
    depends: &[],
    extra_files: &[("src/ui/text_fx.rs", include_str!("../ui/text_fx.rs"))],
    crates: &["cargo add leptos --features csr", crate::site::TEXT_WEB],
    usage: "use crate::ui::text_reveal::TextReveal;

view! { <p><TextReveal text=\"Scroll, and this sentence reads itself to you.\" /></p> }",
    a11y: "The text is real text and is never hidden from screen readers: only its opacity changes. The faint state is below reading contrast on purpose, so set `dim` high enough that the paragraph is still legible before it's revealed if people may stop there.",
    keys: &[],
    demos: &[
        ("window", "Where It Happens", "`start` and `end` are the heights on the screen between which the reveal runs, as fractions from the top: it begins when the paragraph's top passes `start` (0.85, near the bottom) and is done by `end` (0.35). `dim` is the faint words' opacity."),
    ],
    demo_source: include_str!("text_reveal.rs"),
    render,
    api: &[
        (
            "TextReveal",
            &[
                ("text", "String", "required", "The text."),
                ("start", "f64", "0.85", "Where on the screen the reveal begins, as a fraction of its height from the top."),
                ("end", "f64", "0.35", "Where it is complete."),
                ("dim", "f64", "0.18", "The opacity of words not yet revealed."),
                ("class", "String", "\"\"", "Extra classes for the root element."),
            ],
        ),
        (
            "progress",
            &[
                ("top, viewport, start, end", "f64", "required", "Returns how far the reveal has run, from 0 to 1."),
            ],
        ),
    ],
};

demos!(hero, window);

// <hero>
fn hero() -> impl IntoView {
    view! {
        <p class="max-w-lg text-balance text-center text-3xl font-semibold leading-snug tracking-tight">
            <TextReveal text="Scroll this page and these words arrive at your own pace, one after another, like a thought being finished." />
        </p>
    }
}
// </hero>

// <window>
fn window() -> impl IntoView {
    view! {
        <p class="max-w-md text-center text-lg leading-relaxed">
            <TextReveal dim=0.35 end=0.5 start=0.95 text="This one starts as soon as it enters the screen and has finished by the middle, with its waiting words a little easier to see." />
        </p>
    }
}
// </window>
