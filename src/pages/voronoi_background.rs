use crate::site::Doc;
use crate::ui::voronoi_background::VoronoiBackground;
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "voronoi-background",
    group: "Generative",
    title: "Voronoi Background",
    icon: crate::icons::IMAGE,
    summary: "The box divided into cells, each the ground nearest to one drifting point, like cracked mud, soap film or a giraffe's coat.",
    intro: "Scatter points over a plane and give every spot to the point it is nearest: the result is a Voronoi diagram, a pattern nature keeps arriving at. Here the points drift in small circles, so the cells flex and their walls slide. Each cell takes a color from your palette and its walls are drawn lighter. Cells brighten around the pointer. Use it behind a hero about biology, maps, materials or structure. It is a GLSL scene on Background Canvas, drawn only while it's on screen; with reduced motion it holds one still frame.",
    file: "src/ui/voronoi_background.rs",
    source: include_str!("../ui/voronoi_background.rs"),
    depends: &["background-canvas"],
    extra_files: &[],
    crates: &["cargo add leptos --features csr"],
    usage: "use crate::ui::voronoi_background::VoronoiBackground;

view! {
    <VoronoiBackground class=\"flex min-h-96 items-center justify-center\">
        <h1 class=\"text-5xl font-semibold\">\"Your headline\"</h1>
    </VoronoiBackground>
}",
    a11y: "The scene is decoration: it's hidden from assistive tech and lets every click through to your content. With reduced motion it draws one still frame and ignores the pointer.",
    keys: &[],
    demos: &[
        ("tuned", "Cracked Earth", "Smaller cells in browns."),
    ],
    demo_source: include_str!("voronoi_background.rs"),
    render,
    api: &[
        (
            "VoronoiBackground",
            &[
                ("colors", "Vec<&'static str>", "#0c4a6e, #0369a1, #0ea5e9, #7dd3fc", "Two to eight CSS colors the cells pick from."),
                ("size", "f64", "90.0", "The typical width of a cell, in pixels."),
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
    view! { <VoronoiBackground class="min-h-[26rem] w-full" /> }
}
// </hero>

// <tuned>
fn tuned() -> impl IntoView {
    view! {
        <VoronoiBackground class="min-h-[26rem] w-full" colors=vec!["#451a03", "#92400e", "#d97706", "#fcd34d"] size=50.0 />
    }
}
// </tuned>
