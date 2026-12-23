use crate::site::Doc;
use crate::ui::underwater_background::UnderwaterBackground;
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "underwater-background",
    group: "Weather",
    title: "Underwater Background",
    icon: crate::icons::IMAGE,
    summary: "The view from below the surface: shafts of light fanning down through blue water, a shimmer overhead, and motes drifting up.",
    intro: "The box is filled with water that deepens from your first color at the surface to your last at the bottom. Shafts of light fan down from a point above the top edge and sway, a net of ripples shimmers just under the surface, and small motes rise slowly through the beams. The light's source follows the pointer a little. Use it behind a hero for anything calm, deep or aquatic. It is a GLSL scene on Background Canvas, drawn only while it's on screen; with reduced motion it holds one still frame.",
    file: "src/ui/underwater_background.rs",
    source: include_str!("../ui/underwater_background.rs"),
    depends: &["background-canvas"],
    extra_files: &[],
    crates: &["cargo add leptos --features csr"],
    usage: "use crate::ui::underwater_background::UnderwaterBackground;

view! {
    <UnderwaterBackground class=\"flex min-h-96 items-center justify-center\">
        <h1 class=\"text-5xl font-semibold\">\"Your headline\"</h1>
    </UnderwaterBackground>
}",
    a11y: "The scene is decoration: it's hidden from assistive tech and lets every click through to your content. With reduced motion it draws one still frame and ignores the pointer.",
    keys: &[],
    demos: &[
        ("tuned", "Lagoon", "Green shallows with stronger light."),
    ],
    demo_source: include_str!("underwater_background.rs"),
    render,
    api: &[
        (
            "UnderwaterBackground",
            &[
                ("colors", "Vec<&'static str>", "#7dd3fc, #0ea5e9, #0c4a6e, #082f49", "Two to eight CSS colors, from the surface down to the deep."),
                ("rays", "f64", "1.0", "How strong the shafts of light are."),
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
    view! { <UnderwaterBackground class="min-h-[26rem] w-full" /> }
}
// </hero>

// <tuned>
fn tuned() -> impl IntoView {
    view! {
        <UnderwaterBackground class="min-h-[26rem] w-full" colors=vec!["#a7f3d0", "#2dd4bf", "#0f766e", "#134e4a"] rays=1.8 />
    }
}
// </tuned>
