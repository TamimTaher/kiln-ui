use crate::site::Doc;
use crate::ui::flickering_grid_background::FlickeringGridBackground;
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "flickering-grid-background",
    group: "Grids",
    title: "Flickering Grid Background",
    icon: crate::icons::IMAGE,
    summary: "A field of small squares, each holding its own brightness for a moment and then drifting to another.",
    intro: "Every square in the grid has a brightness of its own. It holds it for a while, then slides to a new one, at moments that differ from square to square, so the whole field shimmers without any pattern you can follow. Squares near the pointer are brighter. Use it behind a hero, a stats band or a footer; it stays quiet enough to put text on. It is a GLSL scene on Background Canvas, drawn only while it's on screen; with reduced motion it holds one still frame.",
    file: "src/ui/flickering_grid_background.rs",
    source: include_str!("../ui/flickering_grid_background.rs"),
    depends: &["background-canvas"],
    extra_files: &[],
    crates: &["cargo add leptos --features csr"],
    usage: "use crate::ui::flickering_grid_background::FlickeringGridBackground;

view! {
    <FlickeringGridBackground class=\"flex min-h-96 items-center justify-center\">
        <h1 class=\"text-5xl font-semibold\">\"Your headline\"</h1>
    </FlickeringGridBackground>
}",
    a11y: "The scene is decoration: it's hidden from assistive tech and lets every click through to your content. With reduced motion it draws one still frame and ignores the pointer.",
    keys: &[],
    demos: &[
        ("tuned", "Coarse", "Bigger squares in cyan, changing faster."),
    ],
    demo_source: include_str!("flickering_grid_background.rs"),
    render,
    api: &[
        (
            "FlickeringGridBackground",
            &[
                ("color", "Option<String>", "var(--foreground)", "The squares' color, any CSS color."),
                ("size", "f64", "4.0", "The width of a square, in pixels."),
                ("gap", "f64", "6.0", "The space between squares, in pixels."),
                ("flicker", "f64", "1.0", "How often a square changes: higher is busier."),
                ("intensity", "f64", "0.35", "The brightest a square gets, from 0 to 1."),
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
    view! { <FlickeringGridBackground class="min-h-[26rem] w-full" /> }
}
// </hero>

// <tuned>
fn tuned() -> impl IntoView {
    view! {
        <FlickeringGridBackground class="min-h-[26rem] w-full" color="#22d3ee" flicker=3.0 gap=4.0 intensity=0.6 size=10.0 />
    }
}
// </tuned>
