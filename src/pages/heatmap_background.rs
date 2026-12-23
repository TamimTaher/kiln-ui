use crate::site::Doc;
use crate::ui::heatmap_background::HeatmapBackground;
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "heatmap-background",
    group: "Gradients",
    title: "Heatmap Background",
    icon: crate::icons::IMAGE,
    summary: "A slow field of warm and cool patches read through a thermal camera's colors, with the pointer as a warm hand.",
    intro: "Noise drifts across the box and is mapped through a heat palette, from cold black and blue through magenta and orange to white-hot. `bands` steps the field like a thermal camera's readout, and the pointer adds warmth where it rests. Use it for an analytics hero, an energy product or anything that should look measured. It is a GLSL scene on Background Canvas, drawn only while it's on screen; with reduced motion it holds one still frame.",
    file: "src/ui/heatmap_background.rs",
    source: include_str!("../ui/heatmap_background.rs"),
    depends: &["background-canvas"],
    extra_files: &[],
    crates: &["cargo add leptos --features csr"],
    usage: "use crate::ui::heatmap_background::HeatmapBackground;

view! {
    <HeatmapBackground class=\"flex min-h-96 items-center justify-center\">
        <h1 class=\"text-5xl font-semibold\">\"Your headline\"</h1>
    </HeatmapBackground>
}",
    a11y: "The scene is decoration: it's hidden from assistive tech and lets every click through to your content. With reduced motion it draws one still frame and ignores the pointer.",
    keys: &[],
    demos: &[
        ("tuned", "Stepped", "Eight bands and a finer field: the look of a thermal readout."),
    ],
    demo_source: include_str!("heatmap_background.rs"),
    render,
    api: &[
        (
            "HeatmapBackground",
            &[
                ("colors", "Vec<&'static str>", "#0b1026, #3b1d8f, #c026d3, #f97316, #fde047, #ffffff", "Two to eight CSS colors, from the coldest reading to the hottest."),
                ("scale", "f64", "1.0", "The size of the patches: higher is finer."),
                ("bands", "f64", "0.0", "How many steps the readout has; 0 or 1 leaves it smooth."),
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
    view! { <HeatmapBackground class="min-h-[26rem] w-full" /> }
}
// </hero>

// <tuned>
fn tuned() -> impl IntoView {
    view! {
        <HeatmapBackground class="min-h-[26rem] w-full" bands=8.0 scale=1.6 />
    }
}
// </tuned>
