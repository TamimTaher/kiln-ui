use crate::site::Doc;
use crate::ui::drops_background::DropsBackground;
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "drops-background",
    group: "Waves",
    title: "Drops Background",
    icon: crate::icons::IMAGE,
    summary: "Raindrops on still water: rings open where each one lands, widen, fade and cross one another, and a press drops one of your own.",
    intro: "Drops fall at random places and times. Each sends out a ring, with a fainter one inside it, that widens, softens and fades over a few seconds, so several are always crossing somewhere in the box. Press anywhere and a drop lands under the pointer. Use it behind a quiet hero, a meditation app or an empty state. It is a GLSL scene on Background Canvas, drawn only while it's on screen; with reduced motion it holds one still frame.",
    file: "src/ui/drops_background.rs",
    source: include_str!("../ui/drops_background.rs"),
    depends: &["background-canvas"],
    extra_files: &[],
    crates: &["cargo add leptos --features csr"],
    usage: "use crate::ui::drops_background::DropsBackground;

view! {
    <DropsBackground class=\"flex min-h-96 items-center justify-center\">
        <h1 class=\"text-5xl font-semibold\">\"Your headline\"</h1>
    </DropsBackground>
}",
    a11y: "The scene is decoration: it's hidden from assistive tech and lets every click through to your content. With reduced motion it draws one still frame and ignores the pointer.",
    keys: &[],
    demos: &[
        ("tuned", "Downpour", "Twice the drops, in cyan, with wider rings."),
    ],
    demo_source: include_str!("drops_background.rs"),
    render,
    api: &[
        (
            "DropsBackground",
            &[
                ("color", "Option<String>", "var(--foreground)", "The rings' color, any CSS color."),
                ("frequency", "f64", "1.0", "How many drops are falling: 2 is twice as many."),
                ("size", "f64", "1.0", "How far the rings spread."),
                ("intensity", "f64", "1.0", "How strongly it shows over the surface."),
                ("fade", "Fade", "None", "Which edge fades out to the surface: None, Radial, Top, Bottom, Left or Right."),
                ("grain", "f64", "0.0", "Film grain over the scene, from 0 to 1."),
                ("interactive", "bool", "true", "Whether the scene answers the pointer. Touch never moves it."),
                ("opacity", "f64", "1.0", "How strongly the scene shows over the surface, from 0 to 1."),
                ("paused", "Signal<bool>", "false", "Holds the current frame."),
                ("quality", "f64", "1.0", "Render scale, from 0.25 to 1, of the screen's pixels."),
                ("speed", "f64", "1.0", "Animation speed: 1 is normal, 0 holds the frame."),
                ("class", "String", "\"\"", "Extra classes for the root: give it a height, and a background of its own if you like."),
                ("children", "Option<Children>", "None", "What sits on top of the scene, in normal flow."),
            ],
        ),
    ],
};

demos!(hero, tuned);

// <hero>
fn hero() -> impl IntoView {
    view! { <DropsBackground class="min-h-[26rem] w-full" /> }
}
// </hero>

// <tuned>
fn tuned() -> impl IntoView {
    view! {
        <DropsBackground class="min-h-[26rem] w-full bg-slate-950" color="#22d3ee" frequency=2.0 size=1.4 />
    }
}
// </tuned>
