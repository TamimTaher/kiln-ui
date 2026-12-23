use crate::site::Doc;
use crate::ui::plasma_background::PlasmaBackground;
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "plasma-background",
    group: "Gradients",
    title: "Plasma Background",
    icon: crate::icons::IMAGE,
    summary: "The classic plasma: interfering waves of color that roll through your palette without ever repeating.",
    intro: "Four sine waves, along both axes, across the diagonal and out from a wandering center, are added together and read through your palette as a loop. The center follows the pointer. It is the oldest trick in the demo scene and still one of the liveliest. Use it for a retro hero, a music page or a loading screen. It is a GLSL scene on Background Canvas, drawn only while it's on screen; with reduced motion it holds one still frame.",
    file: "src/ui/plasma_background.rs",
    source: include_str!("../ui/plasma_background.rs"),
    depends: &["background-canvas"],
    extra_files: &[],
    crates: &["cargo add leptos --features csr"],
    usage: "use crate::ui::plasma_background::PlasmaBackground;

view! {
    <PlasmaBackground class=\"flex min-h-96 items-center justify-center\">
        <h1 class=\"text-5xl font-semibold\">\"Your headline\"</h1>
    </PlasmaBackground>
}",
    a11y: "The scene is decoration: it's hidden from assistive tech and lets every click through to your content. With reduced motion it draws one still frame and ignores the pointer.",
    keys: &[],
    demos: &[
        ("tuned", "Tight Bands", "The palette repeated three times across finer waves."),
    ],
    demo_source: include_str!("plasma_background.rs"),
    render,
    api: &[
        (
            "PlasmaBackground",
            &[
                ("colors", "Vec<&'static str>", "#ff3d81, #ffb347, #3ddcff, #7b5cff", "Two to eight CSS colors the scene runs through."),
                ("scale", "f64", "1.0", "The size of the waves: higher is finer."),
                ("bands", "f64", "1.0", "How many times the palette repeats across the waves."),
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
    view! { <PlasmaBackground class="min-h-[26rem] w-full" /> }
}
// </hero>

// <tuned>
fn tuned() -> impl IntoView {
    view! {
        <PlasmaBackground class="min-h-[26rem] w-full" bands=3.0 scale=1.4 />
    }
}
// </tuned>
