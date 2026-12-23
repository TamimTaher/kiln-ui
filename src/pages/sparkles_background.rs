use crate::site::Doc;
use crate::ui::sparkles_background::SparklesBackground;
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "sparkles-background",
    group: "Particles",
    title: "Sparkles Background",
    icon: crate::icons::IMAGE,
    summary: "Four-pointed glints that flare up and die away all over the box, never twice in the same place.",
    intro: "Each cell of an unseen grid holds one sparkle at a time: a small star with four thin points that swells, turns a little and fades, and when it has gone the next one appears somewhere else in the cell, in another of your colors. The light is a little stronger around the pointer. Use it over a hero for something new or premium, behind a price, or around a single word. It is a GLSL scene on Background Canvas, drawn only while it's on screen; with reduced motion it holds one still frame.",
    file: "src/ui/sparkles_background.rs",
    source: include_str!("../ui/sparkles_background.rs"),
    depends: &["background-canvas"],
    extra_files: &[],
    crates: &["cargo add leptos --features csr"],
    usage: "use crate::ui::sparkles_background::SparklesBackground;

view! {
    <SparklesBackground class=\"flex min-h-96 items-center justify-center\">
        <h1 class=\"text-5xl font-semibold\">\"Your headline\"</h1>
    </SparklesBackground>
}",
    a11y: "The scene is decoration: it's hidden from assistive tech and lets every click through to your content. With reduced motion it draws one still frame and ignores the pointer.",
    keys: &[],
    demos: &[
        ("tuned", "Diamond Dust", "Many small white glints."),
    ],
    demo_source: include_str!("sparkles_background.rs"),
    render,
    api: &[
        (
            "SparklesBackground",
            &[
                ("colors", "Vec<&'static str>", "#ffffff, #fde68a, #a5b4fc", "Two to eight CSS colors the sparkles take."),
                ("count", "f64", "1.0", "How many sparkles there are: 2 packs twice as many in."),
                ("size", "f64", "1.0", "The sparkles' size."),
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
    view! { <SparklesBackground class="min-h-[26rem] w-full" /> }
}
// </hero>

// <tuned>
fn tuned() -> impl IntoView {
    view! {
        <SparklesBackground class="min-h-[26rem] w-full bg-slate-950" colors=vec!["#ffffff"] count=3.0 size=0.6 />
    }
}
// </tuned>
