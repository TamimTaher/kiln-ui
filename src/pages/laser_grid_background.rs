use crate::site::Doc;
use crate::ui::laser_grid_background::LaserGridBackground;
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "laser-grid-background",
    group: "Tech",
    title: "Laser Grid Background",
    icon: crate::icons::IMAGE,
    summary: "Straight beams of colored light crossing the box at different angles, each swinging slowly, brightest where they cross.",
    intro: "Each beam is a line from one side of the box to another, with a hard bright core and a soft halo, in a color from your palette. Every beam has its own angle and swings a little around it, so the crossings wander; where beams meet their light adds up. Use it behind a hero about security, events or music, on a dark surface. It is a GLSL scene on Background Canvas, drawn only while it's on screen; with reduced motion it holds one still frame.",
    file: "src/ui/laser_grid_background.rs",
    source: include_str!("../ui/laser_grid_background.rs"),
    depends: &["background-canvas"],
    extra_files: &[],
    crates: &["cargo add leptos --features csr"],
    usage: "use crate::ui::laser_grid_background::LaserGridBackground;

view! {
    <LaserGridBackground class=\"flex min-h-96 items-center justify-center\">
        <h1 class=\"text-5xl font-semibold\">\"Your headline\"</h1>
    </LaserGridBackground>
}",
    a11y: "The scene is decoration: it's hidden from assistive tech and lets every click through to your content. With reduced motion it draws one still frame and ignores the pointer.",
    keys: &[],
    demos: &[
        ("tuned", "Red Alert", "Twelve beams, all red."),
    ],
    demo_source: include_str!("laser_grid_background.rs"),
    render,
    api: &[
        (
            "LaserGridBackground",
            &[
                ("colors", "Vec<&'static str>", "#ef4444, #22c55e, #3b82f6", "Two to eight CSS colors, one for each beam in turn."),
                ("count", "f64", "7.0", "How many beams there are, from 1 to 12."),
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
    view! { <LaserGridBackground class="min-h-[26rem] w-full" /> }
}
// </hero>

// <tuned>
fn tuned() -> impl IntoView {
    view! {
        <LaserGridBackground class="min-h-[26rem] w-full bg-slate-950" colors=vec!["#ef4444"] count=12.0 />
    }
}
// </tuned>
