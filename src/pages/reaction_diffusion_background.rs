use crate::site::Doc;
use crate::ui::reaction_diffusion_background::ReactionDiffusionBackground;
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "reaction-diffusion-background",
    group: "Generative",
    title: "Reaction Diffusion Background",
    icon: crate::icons::IMAGE,
    summary: "Spots and stripes that grow, split and fill the box like the markings on an animal's coat, from two chemicals feeding on each other.",
    intro: "This is the Gray-Scott model, the kind of process Alan Turing proposed for how animals get their markings. Two chemicals spread at different speeds; one is fed in everywhere, and the other eats it to make more of itself and slowly decays. From a few seeds that is enough to grow dividing spots, mazes or coral, depending on `feed` and `kill`. A small simulation carries it on from frame to frame, and the pointer adds a little of the second chemical where it passes. Use it behind a hero about biology, growth or generative design. It is a GLSL scene on Background Canvas, drawn only while it's on screen; with reduced motion it holds one still frame.",
    file: "src/ui/reaction_diffusion_background.rs",
    source: include_str!("../ui/reaction_diffusion_background.rs"),
    depends: &["background-canvas"],
    extra_files: &[],
    crates: &["cargo add leptos --features csr"],
    usage: "use crate::ui::reaction_diffusion_background::ReactionDiffusionBackground;

view! {
    <ReactionDiffusionBackground class=\"flex min-h-96 items-center justify-center\">
        <h1 class=\"text-5xl font-semibold\">\"Your headline\"</h1>
    </ReactionDiffusionBackground>
}",
    a11y: "The scene is decoration: it's hidden from assistive tech and lets every click through to your content. With reduced motion it draws one still frame and ignores the pointer. With reduced motion the still frame is an early moment of the growth, since the pattern is never finished.",
    keys: &[],
    demos: &[
        ("tuned", "Dividing Spots", "Feed and kill set for spots that split, in magenta."),
    ],
    demo_source: include_str!("reaction_diffusion_background.rs"),
    render,
    api: &[
        (
            "ReactionDiffusionBackground",
            &[
                ("colors", "Vec<&'static str>", "#0f766e, #2dd4bf, #ccfbf1", "Two to eight CSS colors, from the edge of a marking to its middle."),
                ("feed", "f64", "0.055", "How fast the first chemical is fed in. With `kill` it decides the pattern: try 0.035 and 0.065 for spots."),
                ("kill", "f64", "0.062", "How fast the second chemical decays."),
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
    view! { <ReactionDiffusionBackground class="min-h-[26rem] w-full" /> }
}
// </hero>

// <tuned>
fn tuned() -> impl IntoView {
    view! {
        <ReactionDiffusionBackground class="min-h-[26rem] w-full bg-slate-950" colors=vec!["#86198f", "#e879f9", "#fae8ff"] feed=0.035 kill=0.065 />
    }
}
// </tuned>
