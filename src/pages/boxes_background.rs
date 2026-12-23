use crate::site::Doc;
use crate::ui::boxes_background::BoxesBackground;
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "boxes-background",
    group: "Grids",
    title: "Boxes Background",
    icon: crate::icons::IMAGE,
    summary: "A leaning grid of tiles drawn in hairlines; tiles light up in your colors here and there and fade, and the one under the pointer lights as you pass.",
    intro: "The grid is sheared, so its tiles lean like a floor seen from one corner. Its lines are faint. Now and then a tile fills with a color from your palette and fades away again, each in its own time, and the tile under the pointer is lit while you're over it. Use it behind a hero or a feature section where a plain grid would be too still. It is a GLSL scene on Background Canvas, drawn only while it's on screen; with reduced motion it holds one still frame.",
    file: "src/ui/boxes_background.rs",
    source: include_str!("../ui/boxes_background.rs"),
    depends: &["background-canvas"],
    extra_files: &[],
    crates: &["cargo add leptos --features csr"],
    usage: "use crate::ui::boxes_background::BoxesBackground;

view! {
    <BoxesBackground class=\"flex min-h-96 items-center justify-center\">
        <h1 class=\"text-5xl font-semibold\">\"Your headline\"</h1>
    </BoxesBackground>
}",
    a11y: "The scene is decoration: it's hidden from assistive tech and lets every click through to your content. With reduced motion it draws one still frame and ignores the pointer.",
    keys: &[],
    demos: &[
        ("tuned", "Small Tiles", "Tiles half the size, lighting in greens."),
    ],
    demo_source: include_str!("boxes_background.rs"),
    render,
    api: &[
        (
            "BoxesBackground",
            &[
                ("colors", "Vec<&'static str>", "#6366f1, #ec4899, #22d3ee, #f59e0b", "Two to eight CSS colors the tiles light up in."),
                ("line", "Option<String>", "var(--foreground)", "The color of the grid's lines, any CSS color; they are drawn faintly."),
                ("size", "f64", "48.0", "The width of a tile, in pixels."),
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
    view! { <BoxesBackground class="min-h-[26rem] w-full" /> }
}
// </hero>

// <tuned>
fn tuned() -> impl IntoView {
    view! {
        <BoxesBackground class="min-h-[26rem] w-full" colors=vec!["#22c55e", "#a3e635", "#14b8a6"] size=24.0 />
    }
}
// </tuned>
