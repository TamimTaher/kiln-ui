use crate::site::Doc;
use crate::ui::vortex_background::VortexBackground;
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "vortex-background",
    group: "Particles",
    title: "Vortex Background",
    icon: crate::icons::IMAGE,
    summary: "Specks of light caught in a whirlpool: they streak around the center on spiral paths and fall in, smaller and faster as they go.",
    intro: "The box is read as a spiral: one direction runs around the center along the arms, the other runs inward. Specks stretched into short streaks ride those arms and drain toward a bright point in the middle, shrinking as they near it, with color running through your palette from the center out. The center leans toward the pointer. Use it as a focal background for a funnel, a search, a black hole of a call to action. It is a GLSL scene on Background Canvas, drawn only while it's on screen; with reduced motion it holds one still frame.",
    file: "src/ui/vortex_background.rs",
    source: include_str!("../ui/vortex_background.rs"),
    depends: &["background-canvas"],
    extra_files: &[],
    crates: &["cargo add leptos --features csr"],
    usage: "use crate::ui::vortex_background::VortexBackground;

view! {
    <VortexBackground class=\"flex min-h-96 items-center justify-center\">
        <h1 class=\"text-5xl font-semibold\">\"Your headline\"</h1>
    </VortexBackground>
}",
    a11y: "The scene is decoration: it's hidden from assistive tech and lets every click through to your content. With reduced motion it draws one still frame and ignores the pointer.",
    keys: &[],
    demos: &[
        ("tuned", "Tight Drain", "Twice the twist and more specks, in ember colors."),
    ],
    demo_source: include_str!("vortex_background.rs"),
    render,
    api: &[
        (
            "VortexBackground",
            &[
                ("colors", "Vec<&'static str>", "#ffffff, #67e8f9, #818cf8, #4c1d95", "Two to eight CSS colors, from the center outward."),
                ("twist", "f64", "1.0", "How tightly the arms wind."),
                ("density", "f64", "1.0", "How many specks there are."),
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
    view! { <VortexBackground class="min-h-[26rem] w-full" /> }
}
// </hero>

// <tuned>
fn tuned() -> impl IntoView {
    view! {
        <VortexBackground class="min-h-[26rem] w-full bg-neutral-950" colors=vec!["#ffffff", "#fde047", "#f97316", "#7f1d1d"] density=1.5 twist=2.0 />
    }
}
// </tuned>
