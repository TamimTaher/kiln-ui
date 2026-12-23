use crate::site::Doc;
use crate::ui::beams_collision_background::BeamsCollisionBackground;
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "beams-collision-background",
    group: "Light",
    title: "Beams Collision Background",
    icon: crate::icons::IMAGE,
    summary: "Thin beams drop from the top of the box and burst into sparks where they land on its bottom edge.",
    intro: "Each beam is a short streak of light with a fading tail. It falls from above, speeding up as it goes, and when it reaches the bottom edge it ends in a flash and a spray of sparks that arc up and drop back. Every beam keeps its own place, pace and length, and takes a new color from your palette each time round. Use it above a section's bottom border, behind a hero, or anywhere a floor should feel solid. It is a GLSL scene on Background Canvas, drawn only while it's on screen; with reduced motion it holds one still frame.",
    file: "src/ui/beams_collision_background.rs",
    source: include_str!("../ui/beams_collision_background.rs"),
    depends: &["background-canvas"],
    extra_files: &[],
    crates: &["cargo add leptos --features csr"],
    usage: "use crate::ui::beams_collision_background::BeamsCollisionBackground;

view! {
    <BeamsCollisionBackground class=\"flex min-h-96 items-center justify-center\">
        <h1 class=\"text-5xl font-semibold\">\"Your headline\"</h1>
    </BeamsCollisionBackground>
}",
    a11y: "The scene is decoration: it's hidden from assistive tech and lets every click through to your content. With reduced motion it draws one still frame and ignores the pointer.",
    keys: &[],
    demos: &[
        ("tuned", "Ember Rain", "Sixteen beams in amber and red, on a dark surface."),
    ],
    demo_source: include_str!("beams_collision_background.rs"),
    render,
    api: &[
        (
            "BeamsCollisionBackground",
            &[
                ("colors", "Vec<&'static str>", "#6366f1, #a855f7, #22d3ee", "Two to eight CSS colors the beams pick from."),
                ("count", "f64", "8.0", "How many beams there are, from 1 to 16."),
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
    view! { <BeamsCollisionBackground class="min-h-[26rem] w-full" /> }
}
// </hero>

// <tuned>
fn tuned() -> impl IntoView {
    view! {
        <BeamsCollisionBackground class="min-h-[26rem] w-full bg-slate-950" colors=vec!["#f59e0b", "#ef4444", "#fde047"] count=16.0 />
    }
}
// </tuned>
