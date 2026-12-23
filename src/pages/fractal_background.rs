use crate::site::Doc;
use crate::ui::fractal_background::FractalBackground;
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "fractal-background",
    group: "Generative",
    title: "Fractal Background",
    icon: crate::icons::IMAGE,
    summary: "A Julia set that never holds still: curling, branching filigree that folds into itself and opens again as its one number changes.",
    intro: "A Julia set is what's left when you square a point, add a constant, and repeat: points that stay close forever are inside the set, and the rest escape, some sooner than others. Coloring each point by how long it took to escape draws the bands you see, through your palette, and the set itself is left empty. Here the constant travels slowly around a circle, so the shape keeps changing from dust to spirals to solid lobes. The pointer nudges it. Use it behind a hero about mathematics, complexity or generative art. It is a GLSL scene on Background Canvas, drawn only while it's on screen; with reduced motion it holds one still frame.",
    file: "src/ui/fractal_background.rs",
    source: include_str!("../ui/fractal_background.rs"),
    depends: &["background-canvas"],
    extra_files: &[],
    crates: &["cargo add leptos --features csr"],
    usage: "use crate::ui::fractal_background::FractalBackground;

view! {
    <FractalBackground class=\"flex min-h-96 items-center justify-center\">
        <h1 class=\"text-5xl font-semibold\">\"Your headline\"</h1>
    </FractalBackground>
}",
    a11y: "The scene is decoration: it's hidden from assistive tech and lets every click through to your content. With reduced motion it draws one still frame and ignores the pointer.",
    keys: &[],
    demos: &[
        ("tuned", "Close In", "Three times closer, in greens."),
    ],
    demo_source: include_str!("fractal_background.rs"),
    render,
    api: &[
        (
            "FractalBackground",
            &[
                ("colors", "Vec<&'static str>", "#0ea5e9, #6366f1, #e879f9, #f59e0b", "Two to eight CSS colors the bands run through."),
                ("zoom", "f64", "1.0", "How close in the view is: higher is closer."),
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
    view! { <FractalBackground class="min-h-[26rem] w-full" /> }
}
// </hero>

// <tuned>
fn tuned() -> impl IntoView {
    view! {
        <FractalBackground class="min-h-[26rem] w-full bg-slate-950" colors=vec!["#064e3b", "#10b981", "#a7f3d0"] zoom=3.0 />
    }
}
// </tuned>
