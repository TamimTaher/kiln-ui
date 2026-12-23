use crate::site::Doc;
use crate::ui::watercolor_background::WatercolorBackground;
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "watercolor-background",
    group: "Gradients",
    title: "Watercolor Background",
    icon: crate::icons::IMAGE,
    summary: "Washes of pigment laid over one another, darker where each pooled at its edge, on the tooth of the paper.",
    intro: "Up to five washes are laid one over the other, each a soft-edged area cut from noise in one of your colors. Pigment gathers toward a wash's rim, as it does when water dries, and a fine grain breaks the color up like cold-pressed paper. The washes spread when they first show and breathe very slowly after. Use it behind an editorial page, a children's product or a hand-made brand; it is at its best on a light surface. It is a GLSL scene on Background Canvas, drawn only while it's on screen; with reduced motion it holds one still frame.",
    file: "src/ui/watercolor_background.rs",
    source: include_str!("../ui/watercolor_background.rs"),
    depends: &["background-canvas"],
    extra_files: &[],
    crates: &["cargo add leptos --features csr"],
    usage: "use crate::ui::watercolor_background::WatercolorBackground;

view! {
    <WatercolorBackground class=\"flex min-h-96 items-center justify-center\">
        <h1 class=\"text-5xl font-semibold\">\"Your headline\"</h1>
    </WatercolorBackground>
}",
    a11y: "The scene is decoration: it's hidden from assistive tech and lets every click through to your content. With reduced motion it draws one still frame and ignores the pointer.",
    keys: &[],
    demos: &[
        ("tuned", "Indigo Study", "Three blues, larger washes, and a rougher paper."),
    ],
    demo_source: include_str!("watercolor_background.rs"),
    render,
    api: &[
        (
            "WatercolorBackground",
            &[
                ("colors", "Vec<&'static str>", "#93c5fd, #fca5a5, #fde68a, #a7f3d0", "Two to eight CSS colors, one for each wash in turn."),
                ("scale", "f64", "1.0", "The size of the washes: higher is finer."),
                ("tooth", "f64", "1.0", "How much the paper's grain shows in the pigment."),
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
    view! { <WatercolorBackground class="min-h-[26rem] w-full" /> }
}
// </hero>

// <tuned>
fn tuned() -> impl IntoView {
    view! {
        <WatercolorBackground class="min-h-[26rem] w-full" colors=vec!["#bfdbfe", "#60a5fa", "#1e3a8a"] scale=0.7 tooth=2.0 />
    }
}
// </tuned>
