use crate::site::Doc;
use crate::ui::shapes_background::ShapesBackground;
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "shapes-background",
    group: "Generative",
    title: "Shapes Background",
    icon: crate::icons::IMAGE,
    summary: "Circles, squares, triangles and plus signs in outline, scattered over the box, each turning and bobbing in its own time.",
    intro: "The box is divided into invisible cells, and most hold one shape: a circle, a square, a triangle or a plus, drawn as an outline with the faintest fill, in a color from your palette. Each has its own size and place in its cell, turns at its own speed and bobs gently. Use it behind a hero for a playful product, a design tool or a children's page. It is a GLSL scene on Background Canvas, drawn only while it's on screen; with reduced motion it holds one still frame.",
    file: "src/ui/shapes_background.rs",
    source: include_str!("../ui/shapes_background.rs"),
    depends: &["background-canvas"],
    extra_files: &[],
    crates: &["cargo add leptos --features csr"],
    usage: "use crate::ui::shapes_background::ShapesBackground;

view! {
    <ShapesBackground class=\"flex min-h-96 items-center justify-center\">
        <h1 class=\"text-5xl font-semibold\">\"Your headline\"</h1>
    </ShapesBackground>
}",
    a11y: "The scene is decoration: it's hidden from assistive tech and lets every click through to your content. With reduced motion it draws one still frame and ignores the pointer.",
    keys: &[],
    demos: &[
        ("tuned", "Confetti Sheet", "Small shapes, close together."),
    ],
    demo_source: include_str!("shapes_background.rs"),
    render,
    api: &[
        (
            "ShapesBackground",
            &[
                ("colors", "Vec<&'static str>", "#6366f1, #ec4899, #f59e0b, #22d3ee", "Two to eight CSS colors the shapes pick from."),
                ("size", "f64", "110.0", "The width of the cell each shape lives in, in pixels."),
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
    view! { <ShapesBackground class="min-h-[26rem] w-full" /> }
}
// </hero>

// <tuned>
fn tuned() -> impl IntoView {
    view! {
        <ShapesBackground class="min-h-[26rem] w-full" size=56.0 />
    }
}
// </tuned>
