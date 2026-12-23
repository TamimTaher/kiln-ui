use crate::site::Doc;
use crate::ui::pixels_background::PixelsBackground;
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "pixels-background",
    group: "Grids",
    title: "Pixels Background",
    icon: crate::icons::IMAGE,
    summary: "A mosaic of chunky pixels whose colors step through your palette as slow clouds of noise pass under them.",
    intro: "The box is cut into square pixels with a hair of space between them. Under them moves a slow field of noise; each pixel reads it at its own spot, rounds it to one of a few levels and takes that level's color and strength, with a little chance of its own thrown in so edges break up. Pixels near the pointer step up a level. When it first shows, the pixels arrive in random order. Use it behind a hero about games, retro computing or data. It is a GLSL scene on Background Canvas, drawn only while it's on screen; with reduced motion it holds one still frame.",
    file: "src/ui/pixels_background.rs",
    source: include_str!("../ui/pixels_background.rs"),
    depends: &["background-canvas"],
    extra_files: &[],
    crates: &["cargo add leptos --features csr"],
    usage: "use crate::ui::pixels_background::PixelsBackground;

view! {
    <PixelsBackground class=\"flex min-h-96 items-center justify-center\">
        <h1 class=\"text-5xl font-semibold\">\"Your headline\"</h1>
    </PixelsBackground>
}",
    a11y: "The scene is decoration: it's hidden from assistive tech and lets every click through to your content. With reduced motion it draws one still frame and ignores the pointer.",
    keys: &[],
    demos: &[
        ("tuned", "Lava", "Large pixels in reds and yellow."),
    ],
    demo_source: include_str!("pixels_background.rs"),
    render,
    api: &[
        (
            "PixelsBackground",
            &[
                ("colors", "Vec<&'static str>", "#1e1b4b, #4f46e5, #22d3ee, #a5f3fc", "Two to eight CSS colors, from the dimmest pixels to the brightest."),
                ("size", "f64", "18.0", "The width of a pixel, in pixels."),
                ("scale", "f64", "1.0", "The size of the clouds under the pixels: higher is finer."),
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
    view! { <PixelsBackground class="min-h-[26rem] w-full" /> }
}
// </hero>

// <tuned>
fn tuned() -> impl IntoView {
    view! {
        <PixelsBackground class="min-h-[26rem] w-full" colors=vec!["#450a0a", "#dc2626", "#f97316", "#fde047"] size=32.0 />
    }
}
// </tuned>
