use crate::site::Doc;
use crate::ui::button::{Button, Variant};
use crate::ui::rotating_text::{RotateDirection, RotatingText, SlidingText};
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "rotating-text",
    group: "Cycling",
    title: "Rotating Text",
    icon: crate::icons::NAV_PROSE,
    summary: "Words roll through a window like a slot machine's reel, letter by letter, when one word in a sentence should keep changing.",
    intro: "Rotating Text rolls one word of a sentence through its options like the reel of a slot machine: each letter of the outgoing word rolls up out of sight while the same letter of the next one rolls in behind it, one letter after the other, so a ripple runs along the word. The window fades out at its top and bottom edges, so the letters turn over a drum rather than drop off a cliff. It holds the width of its widest word, and it pauses while the pointer is over it. Use it for the word of a headline that cycles: who a product is for, where it runs, what it does. For words that lift away and blur instead, use Flip Words; to grow a box around each word, Container Text Flip; to type them out, Typing Text. A small timer counts the turns and CSS keyframe animations the component carries roll the letters, with no animation library; with reduced motion the words swap in place.",
    file: "src/ui/rotating_text.rs",
    source: include_str!("../ui/rotating_text.rs"),
    depends: &[],
    extra_files: &[("src/ui/text_fx.rs", include_str!("../ui/text_fx.rs"))],
    crates: &["cargo add leptos --features csr", crate::site::TEXT_WEB],
    usage: r#"use crate::ui::rotating_text::RotatingText;

view! {
    <h2>"Made for " <RotatingText texts=vec!["designers", "developers", "everyone"] /></h2>
}"#,
    a11y: "Screen readers read every word once, as a list (designers, developers, everyone), from a visually hidden copy; the rolling letters are hidden from them, so they never hear a word change mid-sentence. The words stop while the pointer is over them, for anyone reading slowly, and with reduced motion they swap without moving.",
    keys: &[],
    demos: &[
        ("sliding_label", "Sliding label", "Hover, focus, or activate the label to slide it to an identical copy."),
        ("words", "Rotate whole words", "The word changes as a unit. Cycling waits while it is out of view."),
        ("direction", "Direction", "`direction` set to Down rolls the reel the other way: the next word drops in from above and the last one falls out below, like a departures board."),
        ("stagger", "Stagger", "`stagger` is the time between one letter rolling and the next, 30 ms by default. 0 rolls the whole word at once; a longer one sends a slow ripple along it, so give it a longer `duration` too (how long each word stays, 2500 ms by default)."),
    ],
    demo_source: include_str!("rotating_text.rs"),
    render,
    api: &[
        ("SlidingText", &[("text", "String", "required", "The label to show."), ("active", "MaybeProp<bool>", "false", "Slides while active."), ("direction", "RotateDirection", "Up", "The direction the original moves.")]),
        (
            "RotatingText",
            &[
                ("texts", "Vec<&'static str>", "required", "The texts, shown in turn from the first; a text may be a few words."),
                ("direction", "RotateDirection", "Up", "Which way the texts roll: Up, the next rising from below, or Down."),
                ("duration", "u32", "2500", "How long each text stays, in milliseconds."),
                ("stagger", "Option<u32>", "30", "The time between one letter rolling and the next, in milliseconds; 0 rolls the whole text at once."),
                ("pause_offscreen", "bool", "false", "Suspends cycling outside the viewport or in a hidden tab."),
                ("class", "String", "\"\"", "Extra classes for the root span."),
            ],
        ),
        ("CSS variables", &[("--rotating-text-stagger", "time", "30ms", "The time between one letter rolling and the next.")]),
    ],
};

demos!(hero, words, sliding_label, direction, stagger);

// <words>
fn words() -> impl IntoView {
    view! { <p class="text-center text-3xl font-semibold"><RotatingText pause_offscreen=true stagger=0u32 texts=vec!["Outline", "Draft", "Publish"] /></p> }
}
// </words>

// <sliding_label>
fn sliding_label() -> impl IntoView {
    let hovering = RwSignal::new(false);
    let focused = RwSignal::new(false);
    let clicked = RwSignal::new(false);
    view! {
        <Button variant=Variant::Outline on:pointerenter=move |_| hovering.set(true) on:pointerleave=move |_| hovering.set(false)
            on:focus=move |_| focused.set(true) on:blur=move |_| focused.set(false) on:click=move |_| clicked.update(|on| *on = !*on)>
            <SlidingText text="Explore the gallery" active=Signal::derive(move || (hovering.get() || focused.get()) ^ clicked.get()) />
        </Button>
    }
}
// </sliding_label>

// <hero>
fn hero() -> impl IntoView {
    view! {
        <h2 class="text-center text-4xl font-semibold tracking-tight">
            "Made for "
            <RotatingText class="text-primary" texts=vec!["designers", "developers", "founders", "everyone"] />
        </h2>
    }
}
// </hero>

// <direction>
fn direction() -> impl IntoView {
    view! {
        <p class="text-2xl">
            "Deploying to "
            <RotatingText class="font-medium" direction=RotateDirection::Down texts=vec!["Frankfurt", "Tokyo", "São Paulo", "Virginia"] />
        </p>
    }
}
// </direction>

// <stagger>
fn stagger() -> impl IntoView {
    view! {
        <dl class="grid grid-cols-[auto_auto] items-baseline gap-x-6 gap-y-3 text-2xl">
            <dt class="text-sm text-muted-foreground">"Whole"</dt>
            <dd><RotatingText stagger=0u32 texts=vec!["Monday", "Tuesday", "Wednesday"] /></dd>
            <dt class="text-sm text-muted-foreground">"Letter by letter"</dt>
            <dd><RotatingText duration=3500 stagger=70u32 texts=vec!["Monday", "Tuesday", "Wednesday"] /></dd>
        </dl>
    }
}
// </stagger>
