use crate::site::Doc;
use crate::ui::fluid_background::FluidBackground;
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "fluid-background",
    group: "Waves",
    title: "Fluid Background",
    icon: crate::icons::IMAGE,
    summary: "Dye in moving water: color wells up from slow springs, is carried and folded by the current, and follows the pointer when you stir.",
    intro: "This one is a small simulation. Each frame, the dye already in the box is moved a step along a slow swirling current and fades a little; new dye in your colors wells up at a few wandering springs, and moving the pointer drags the dye near it along and leaves a trace of its own. Because every frame builds on the last, it never repeats. Use it behind a creative hero or anything that should invite touch. It is a GLSL scene on Background Canvas, drawn only while it's on screen; with reduced motion it holds one still frame.",
    file: "src/ui/fluid_background.rs",
    source: include_str!("../ui/fluid_background.rs"),
    depends: &["background-canvas"],
    extra_files: &[],
    crates: &["cargo add leptos --features csr"],
    usage: "use crate::ui::fluid_background::FluidBackground;

view! {
    <FluidBackground class=\"flex min-h-96 items-center justify-center\">
        <h1 class=\"text-5xl font-semibold\">\"Your headline\"</h1>
    </FluidBackground>
}",
    a11y: "The scene is decoration: it's hidden from assistive tech and lets every click through to your content. With reduced motion it draws one still frame and ignores the pointer.",
    keys: &[],
    demos: &[
        ("tuned", "Two Inks", "Only two colors of dye, on a dark surface."),
    ],
    demo_source: include_str!("fluid_background.rs"),
    render,
    api: &[
        (
            "FluidBackground",
            &[
                ("colors", "Vec<&'static str>", "#f43f5e, #f59e0b, #22d3ee, #8b5cf6", "Two to eight CSS colors of dye, one for each spring in turn."),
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
    view! { <FluidBackground class="min-h-[26rem] w-full" /> }
}
// </hero>

// <tuned>
fn tuned() -> impl IntoView {
    view! {
        <FluidBackground class="min-h-[26rem] w-full bg-slate-950" colors=vec!["#22d3ee", "#e879f9"] />
    }
}
// </tuned>
