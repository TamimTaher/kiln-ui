use crate::site::Doc;
use crate::ui::dna_background::DnaBackground;
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "dna-background",
    group: "Generative",
    title: "Dna Background",
    icon: crate::icons::IMAGE,
    summary: "A double helix lying across the box: two strands winding round each other, joined by rungs, turning slowly on its axis.",
    intro: "Two strands follow the same wave, half a turn apart. Whichever is toward you at a given point is drawn thicker, brighter and over the other, which is what makes the flat drawing read as a twist. Rungs join the strands at even steps, each half in its own strand's color, like base pairs. The helix turns steadily, and a little further when you move the pointer across. Use it behind a hero about biology, health, genetics or anything inherited. It is a GLSL scene on Background Canvas, drawn only while it's on screen; with reduced motion it holds one still frame.",
    file: "src/ui/dna_background.rs",
    source: include_str!("../ui/dna_background.rs"),
    depends: &["background-canvas"],
    extra_files: &[],
    crates: &["cargo add leptos --features csr"],
    usage: "use crate::ui::dna_background::DnaBackground;

view! {
    <DnaBackground class=\"flex min-h-96 items-center justify-center\">
        <h1 class=\"text-5xl font-semibold\">\"Your headline\"</h1>
    </DnaBackground>
}",
    a11y: "The scene is decoration: it's hidden from assistive tech and lets every click through to your content. With reduced motion it draws one still frame and ignores the pointer.",
    keys: &[],
    demos: &[
        ("tuned", "Tilted", "A larger helix in green and amber, turned thirty degrees."),
    ],
    demo_source: include_str!("dna_background.rs"),
    render,
    api: &[
        (
            "DnaBackground",
            &[
                ("colors", "Vec<&'static str>", "#22d3ee, #e879f9", "Two to eight CSS colors: the first strand takes the first and the second strand the last."),
                ("angle", "f64", "0.0", "How far the helix is turned from lying flat, in degrees."),
                ("size", "f64", "1.0", "How large the helix is."),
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
    view! { <DnaBackground class="min-h-[26rem] w-full" /> }
}
// </hero>

// <tuned>
fn tuned() -> impl IntoView {
    view! {
        <DnaBackground class="min-h-[26rem] w-full" angle=30.0 colors=vec!["#22c55e", "#f59e0b"] size=1.4 />
    }
}
// </tuned>
