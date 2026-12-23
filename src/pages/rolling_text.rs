use crate::site::Doc;
use crate::ui::button::{Button, Variant};
use crate::ui::rolling_text::{FlipText, RollingText};
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "rolling-text",
    group: "Cycling",
    title: "Rolling Text",
    icon: crate::icons::NAV_PROSE,
    summary: "A row of reels, one per letter, that roll on together to spell each text in turn, like a split-flap board.",
    intro: "Rolling Text treats every character position as its own reel, with the letters of all your texts stacked on it. To change text the reels roll on by one, each a moment after the one before, so the new text spells itself left to right. A reel whose letter doesn't change rolls onto the same letter. Use it for a destination board, a status that cycles, or the changing word of a headline when you want a mechanical feel. For letters that roll in and fade at a window's edge, use Rotating Text. The reels move on a CSS transition. With reduced motion the letters change in place.",
    file: "src/ui/rolling_text.rs",
    source: include_str!("../ui/rolling_text.rs"),
    depends: &[],
    extra_files: &[("src/ui/text_fx.rs", include_str!("../ui/text_fx.rs"))],
    crates: &["cargo add leptos --features csr", crate::site::TEXT_WEB],
    usage: "use crate::ui::rolling_text::RollingText;

view! { <RollingText texts=vec![\"PARIS\", \"TOKYO\", \"CAIRO\"] /> }",
    a11y: "Screen readers read every text once, as a list, from a visually hidden copy; the reels are hidden from them.",
    keys: &[],
    demos: &[
        ("flip", "3D letter roll", "Replay the line to see the front and back of each letter roll over in sequence."),
        ("stagger", "Stagger", "`stagger` is the time between one reel starting and the next, 40 ms by default; 0 rolls them all together. `duration` is how long each text stays, and should leave time for the last reel to land."),
    ],
    demo_source: include_str!("rolling_text.rs"),
    render,
    api: &[
        ("FlipText", &[("text", "String", "required", "The line that rolls."), ("stagger", "u32", "65", "Milliseconds between letters.")]),
        (
            "RollingText",
            &[
                ("texts", "Vec<&'static str>", "required", "The texts, shown in turn from the first. Shorter ones are padded with spaces."),
                ("duration", "u32", "2400", "How long each text stays, in milliseconds."),
                ("stagger", "u32", "40", "The time between one reel starting and the next, in milliseconds."),
                ("class", "String", "\"\"", "Extra classes for the root element."),
            ],
        ),
    ],
};

demos!(hero, flip, stagger);

// <flip>
fn flip() -> impl IntoView {
    let run = RwSignal::new(0_u32);
    view! {
        <div class="grid justify-items-center gap-4">
            {move || { run.track(); view! { <FlipText class="text-center text-3xl font-semibold" text="Next departure" /> } }}
            <Button variant=Variant::Outline on:click=move |_| run.update(|n| *n = n.wrapping_add(1))>"Replay roll"</Button>
        </div>
    }
}
// </flip>

// <hero>
fn hero() -> impl IntoView {
    view! {
        <p class="font-mono text-4xl font-semibold tracking-widest">
            <RollingText texts=vec!["PARIS", "TOKYO", "CAIRO", "MIAMI"] />
        </p>
    }
}
// </hero>

// <stagger>
fn stagger() -> impl IntoView {
    view! {
        <p class="text-2xl font-medium">
            "Now boarding: "
            <RollingText duration=3000 stagger=110 texts=vec!["Gate 12", "Gate 27", "Gate 31"] />
        </p>
    }
}
// </stagger>
