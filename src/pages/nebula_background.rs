use crate::site::Doc;
use crate::ui::nebula_background::NebulaBackground;
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "nebula-background",
    group: "Space",
    title: "Nebula Background",
    icon: crate::icons::IMAGE,
    summary: "Clouds of glowing gas in two or three colors, cut by dark lanes of dust, with a scatter of stars in front.",
    intro: "A field of gas is folded over itself by slow currents until it looks like a nebula: bright veils, darker lanes where dust blocks the light, and color that shifts from one cloud to the next through your palette. Stars sit in front and twinkle, and the layers slide a little with the pointer. Use it behind a hero that should feel vast and still. It is a GLSL scene on Background Canvas, drawn only while it's on screen; with reduced motion it holds one still frame.",
    file: "src/ui/nebula_background.rs",
    source: include_str!("../ui/nebula_background.rs"),
    depends: &["background-canvas"],
    extra_files: &[],
    crates: &["cargo add leptos --features csr"],
    usage: "use crate::ui::nebula_background::NebulaBackground;

view! {
    <NebulaBackground class=\"flex min-h-96 items-center justify-center\">
        <h1 class=\"text-5xl font-semibold\">\"Your headline\"</h1>
    </NebulaBackground>
}",
    a11y: "The scene is decoration: it's hidden from assistive tech and lets every click through to your content. With reduced motion it draws one still frame and ignores the pointer.",
    keys: &[],
    demos: &[
        ("tuned", "Ember Cloud", "Warm gas in finer clouds, with the stars turned down."),
    ],
    demo_source: include_str!("nebula_background.rs"),
    render,
    api: &[
        (
            "NebulaBackground",
            &[
                ("colors", "Vec<&'static str>", "#f472b6, #818cf8, #22d3ee", "Two to eight CSS colors the gas runs through, from one cloud to the next."),
                ("scale", "f64", "1.0", "The size of the clouds: higher is finer."),
                ("stars", "f64", "1.0", "How strongly the stars in front show."),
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
    view! { <NebulaBackground class="min-h-[26rem] w-full" /> }
}
// </hero>

// <tuned>
fn tuned() -> impl IntoView {
    view! {
        <NebulaBackground class="min-h-[26rem] w-full bg-neutral-950" colors=vec!["#fde68a", "#f97316", "#7f1d1d"] scale=1.5 stars=0.4 />
    }
}
// </tuned>
