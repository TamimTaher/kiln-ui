use crate::site::Doc;
use crate::ui::retro_grid_background::RetroGridBackground;
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "retro-grid-background",
    group: "Grids",
    title: "Retro Grid Background",
    icon: crate::icons::IMAGE,
    summary: "A floor of grid lines running away to a glowing horizon, sliding toward you without end.",
    intro: "Below the horizon is a flat grid seen in perspective: its lines crowd together with distance and fade into a band of light where floor meets sky, and the whole floor slides toward you. Above the horizon the light thins out to nothing. `horizon` sets how high it sits. Use it at the bottom of a hero for a 1980s arcade look, or anywhere a page should feel like it has depth. It is a GLSL scene on Background Canvas, drawn only while it's on screen; with reduced motion it holds one still frame.",
    file: "src/ui/retro_grid_background.rs",
    source: include_str!("../ui/retro_grid_background.rs"),
    depends: &["background-canvas"],
    extra_files: &[],
    crates: &["cargo add leptos --features csr"],
    usage: "use crate::ui::retro_grid_background::RetroGridBackground;

view! {
    <RetroGridBackground class=\"flex min-h-96 items-center justify-center\">
        <h1 class=\"text-5xl font-semibold\">\"Your headline\"</h1>
    </RetroGridBackground>
}",
    a11y: "The scene is decoration: it's hidden from assistive tech and lets every click through to your content. With reduced motion it draws one still frame and ignores the pointer.",
    keys: &[],
    demos: &[
        ("tuned", "Low Sun", "A low horizon and a tight grid, in orange."),
    ],
    demo_source: include_str!("retro_grid_background.rs"),
    render,
    api: &[
        (
            "RetroGridBackground",
            &[
                ("color", "Option<String>", "#e879f9", "The color of the lines and the horizon, any CSS color."),
                ("horizon", "f64", "0.6", "How far up the box the horizon sits, from 0 to 1."),
                ("density", "f64", "1.0", "How closely the lines are set."),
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
    view! { <RetroGridBackground class="min-h-[26rem] w-full" /> }
}
// </hero>

// <tuned>
fn tuned() -> impl IntoView {
    view! {
        <RetroGridBackground class="min-h-[26rem] w-full bg-slate-950" color="#fb923c" density=1.8 horizon=0.4 />
    }
}
// </tuned>
