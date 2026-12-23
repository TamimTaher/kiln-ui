use crate::site::Doc;
use crate::ui::supernova_background::SupernovaBackground;
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "supernova-background",
    group: "Space",
    title: "Supernova Background",
    icon: crate::icons::IMAGE,
    summary: "A star that keeps exploding: a shell of light races out from a white-hot core, ragged with turbulence, and fades as the next begins.",
    intro: "From a small bright core, a shock front expands, thickens and fades, with a second one half a cycle behind it. Turbulence roughens the fronts and leaves filaments in their wake, and color runs through your palette from the core outward. A press sets off a smaller blast where it lands. Use it as a dramatic focal background for a launch or an announcement. It is a GLSL scene on Background Canvas, drawn only while it's on screen; with reduced motion it holds one still frame.",
    file: "src/ui/supernova_background.rs",
    source: include_str!("../ui/supernova_background.rs"),
    depends: &["background-canvas"],
    extra_files: &[],
    crates: &["cargo add leptos --features csr"],
    usage: "use crate::ui::supernova_background::SupernovaBackground;

view! {
    <SupernovaBackground class=\"flex min-h-96 items-center justify-center\">
        <h1 class=\"text-5xl font-semibold\">\"Your headline\"</h1>
    </SupernovaBackground>
}",
    a11y: "The scene is decoration: it's hidden from assistive tech and lets every click through to your content. With reduced motion it draws one still frame and ignores the pointer.",
    keys: &[],
    demos: &[
        ("tuned", "Cold Blast", "Ice blues, grown larger, on a dark surface."),
    ],
    demo_source: include_str!("supernova_background.rs"),
    render,
    api: &[
        (
            "SupernovaBackground",
            &[
                ("colors", "Vec<&'static str>", "#ffffff, #fde047, #f97316, #be123c, #4c1d95", "Two to eight CSS colors, from the core outward."),
                ("size", "f64", "1.0", "How large the blast grows."),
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
    view! { <SupernovaBackground class="min-h-[26rem] w-full" /> }
}
// </hero>

// <tuned>
fn tuned() -> impl IntoView {
    view! {
        <SupernovaBackground class="min-h-[26rem] w-full bg-slate-950" colors=vec!["#ffffff", "#a5f3fc", "#38bdf8", "#1e3a8a"] size=1.4 />
    }
}
// </tuned>
