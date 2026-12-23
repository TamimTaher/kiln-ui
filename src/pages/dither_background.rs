use crate::site::Doc;
use crate::ui::dither_background::DitherBackground;
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "dither-background",
    group: "Tech",
    title: "Dither Background",
    icon: crate::icons::IMAGE,
    summary: "A slow gradient of noise drawn with one color and no shades: only a pattern of on and off pixels, as early screens and newsprint did it.",
    intro: "Ordered dithering fakes shades with one ink. Each chunky pixel compares the brightness of the scene under it with a threshold taken from a small repeating table, the Bayer matrix, and is either on or off; where the scene is half bright, half the pixels are on, in a checkered weave. The scene here is drifting noise, a little brighter around the pointer. Use it behind a hero for a 1-bit, early-Macintosh look. It is a GLSL scene on Background Canvas, drawn only while it's on screen; with reduced motion it holds one still frame.",
    file: "src/ui/dither_background.rs",
    source: include_str!("../ui/dither_background.rs"),
    depends: &["background-canvas"],
    extra_files: &[],
    crates: &["cargo add leptos --features csr"],
    usage: "use crate::ui::dither_background::DitherBackground;

view! {
    <DitherBackground class=\"flex min-h-96 items-center justify-center\">
        <h1 class=\"text-5xl font-semibold\">\"Your headline\"</h1>
    </DitherBackground>
}",
    a11y: "The scene is decoration: it's hidden from assistive tech and lets every click through to your content. With reduced motion it draws one still frame and ignores the pointer.",
    keys: &[],
    demos: &[
        ("tuned", "Big Dots", "Coarser pixels in indigo."),
    ],
    demo_source: include_str!("dither_background.rs"),
    render,
    api: &[
        (
            "DitherBackground",
            &[
                ("color", "Option<String>", "var(--foreground)", "The color of the pixels that are on, any CSS color."),
                ("size", "f64", "4.0", "The width of one dithered pixel, in pixels."),
                ("scale", "f64", "1.0", "The size of the shapes under the pattern: higher is finer."),
                ("intensity", "f64", "0.8", "How strongly it shows over the surface."),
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
    view! { <DitherBackground class="min-h-[26rem] w-full" /> }
}
// </hero>

// <tuned>
fn tuned() -> impl IntoView {
    view! {
        <DitherBackground class="min-h-[26rem] w-full" color="#6366f1" size=8.0 />
    }
}
// </tuned>
