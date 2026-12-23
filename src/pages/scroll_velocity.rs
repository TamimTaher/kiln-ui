use crate::site::Doc;
use crate::ui::scroll_velocity::ScrollVelocity;
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "scroll-velocity",
    group: "Motion",
    title: "Scroll Velocity",
    icon: crate::icons::NAV_PROSE,
    summary: "A band of repeating text that glides sideways and speeds up, or turns around, with how fast and which way the page is scrolled.",
    intro: "Scroll Velocity is a marquee with a feel for the scrollbar. Left alone it drifts along at an easy pace; scroll the page and it surges in step with your speed, and scroll back up and it runs the other way. The effect ties a strip of type to the reader's own movement. Use it for a big band of words between sections, a list of clients, a tagline repeated across the page. The phrase is repeated enough to fill the band, a timer moves it by its drift plus a share of the scroll speed, and it wraps after exactly one repeat so the loop has no seam. With reduced motion the band holds still.",
    file: "src/ui/scroll_velocity.rs",
    source: include_str!("../ui/scroll_velocity.rs"),
    depends: &[],
    extra_files: &[("src/ui/text_fx.rs", include_str!("../ui/text_fx.rs"))],
    crates: &["cargo add leptos --features csr", crate::site::TEXT_WEB],
    usage: "use crate::ui::scroll_velocity::ScrollVelocity;

view! { <ScrollVelocity text=\"Design · Build · Ship · \" /> }",
    a11y: "Screen readers read the phrase once as plain text from a visually hidden copy; the repeating band is hidden from them. It never stops by itself, so keep it decorative.",
    keys: &[],
    demos: &[
        ("rows", "Two Rows", "`speed` is the drift in pixels a second; a negative speed runs the row the other way, so two rows can cross. `boost` is how strongly scrolling adds to it: 0 ignores the scrollbar."),
    ],
    demo_source: include_str!("scroll_velocity.rs"),
    render,
    api: &[
        (
            "ScrollVelocity",
            &[
                ("text", "String", "required", "The phrase, repeated along the band. End it with a separator."),
                ("speed", "f64", "50.0", "The drift, in pixels a second; negative runs the other way."),
                ("boost", "f64", "4.0", "How strongly the page's scroll speed adds to the drift; 0 ignores it."),
                ("class", "String", "\"\"", "Extra classes for the root element."),
            ],
        ),
    ],
};

demos!(hero, rows);

// <hero>
fn hero() -> impl IntoView {
    view! { <ScrollVelocity class="w-full max-w-2xl text-5xl font-black uppercase tracking-tight" text="Scroll the page · Watch me run · " /> }
}
// </hero>

// <rows>
fn rows() -> impl IntoView {
    view! {
        <div class="flex w-full max-w-xl flex-col gap-1 text-2xl font-bold">
            <ScrollVelocity speed=40.0 text="Leptos ✦ Tailwind ✦ Rust ✦ " />
            <ScrollVelocity class="text-muted-foreground" boost=8.0 speed={-40.0} text="Fast ✦ Typed ✦ Yours ✦ " />
        </div>
    }
}
// </rows>
