use crate::site::Doc;
use crate::ui::ink_background::InkBackground;
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "ink-background",
    group: "Gradients",
    title: "Ink Background",
    icon: crate::icons::IMAGE,
    summary: "Ink let into water: dense pools that pull into threads and curls on slow currents, and swirl around the pointer.",
    intro: "A field of pigment is carried twice over by slow noise currents, so it stretches into the threads and mushroom curls ink makes in a glass of water. It blooms outward when it first shows, and the pointer stirs the water around it. Use it behind an editorial hero, a portfolio or a quote; it reads best on a light surface. It is a GLSL scene on Background Canvas, drawn only while it's on screen; with reduced motion it holds one still frame.",
    file: "src/ui/ink_background.rs",
    source: include_str!("../ui/ink_background.rs"),
    depends: &["background-canvas"],
    extra_files: &[],
    crates: &["cargo add leptos --features csr"],
    usage: "use crate::ui::ink_background::InkBackground;

view! {
    <InkBackground class=\"flex min-h-96 items-center justify-center\">
        <h1 class=\"text-5xl font-semibold\">\"Your headline\"</h1>
    </InkBackground>
}",
    a11y: "The scene is decoration: it's hidden from assistive tech and lets every click through to your content. With reduced motion it draws one still frame and ignores the pointer.",
    keys: &[],
    demos: &[
        ("tuned", "Colored Ink", "Magenta into violet, spread wide, in finer curls."),
    ],
    demo_source: include_str!("ink_background.rs"),
    render,
    api: &[
        (
            "InkBackground",
            &[
                ("colors", "Vec<&'static str>", "#94a3b8, #334155, #0f172a", "Two to eight CSS colors, from thin ink to dense."),
                ("scale", "f64", "1.0", "The size of the curls: higher is finer."),
                ("spread", "f64", "0.6", "How much of the box the ink takes, from 0 to 1."),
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
    view! { <InkBackground class="min-h-[26rem] w-full" /> }
}
// </hero>

// <tuned>
fn tuned() -> impl IntoView {
    view! {
        <InkBackground class="min-h-[26rem] w-full" colors=vec!["#f0abfc", "#c026d3", "#4c1d95"] scale=1.5 spread=0.85 />
    }
}
// </tuned>
