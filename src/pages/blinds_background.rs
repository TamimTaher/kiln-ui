use crate::site::Doc;
use crate::ui::blinds_background::BlindsBackground;
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "blinds-background",
    group: "Gradients",
    title: "Blinds Background",
    icon: crate::icons::IMAGE,
    summary: "Slats of color side by side, each turning slowly so the light across it widens and narrows, like blinds lit from behind.",
    intro: "The box is cut into slats along an angle. Each takes its color from your palette and turns on a slow cycle of its own, lit along one edge, so bands of light travel across the row; all of them lean a little with the pointer. Use it behind a pricing band or a header where a flat gradient would be too still. It is a GLSL scene on Background Canvas, drawn only while it's on screen; with reduced motion it holds one still frame.",
    file: "src/ui/blinds_background.rs",
    source: include_str!("../ui/blinds_background.rs"),
    depends: &["background-canvas"],
    extra_files: &[],
    crates: &["cargo add leptos --features csr"],
    usage: "use crate::ui::blinds_background::BlindsBackground;

view! {
    <BlindsBackground class=\"flex min-h-96 items-center justify-center\">
        <h1 class=\"text-5xl font-semibold\">\"Your headline\"</h1>
    </BlindsBackground>
}",
    a11y: "The scene is decoration: it's hidden from assistive tech and lets every click through to your content. With reduced motion it draws one still frame and ignores the pointer.",
    keys: &[],
    demos: &[
        ("tuned", "Wide and Level", "Fewer, wider slats lying flat, in two cool colors."),
    ],
    demo_source: include_str!("blinds_background.rs"),
    render,
    api: &[
        (
            "BlindsBackground",
            &[
                ("colors", "Vec<&'static str>", "#f97316, #ec4899, #8b5cf6, #3b82f6", "Two to eight CSS colors the scene runs through."),
                ("angle", "f64", "20.0", "The slats' tilt, in degrees."),
                ("count", "f64", "14.0", "How many slats cross the shorter side of the box."),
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
    view! { <BlindsBackground class="min-h-[26rem] w-full" /> }
}
// </hero>

// <tuned>
fn tuned() -> impl IntoView {
    view! {
        <BlindsBackground class="min-h-[26rem] w-full" angle=90.0 colors=vec!["#22d3ee", "#6366f1"] count=6.0 />
    }
}
// </tuned>
