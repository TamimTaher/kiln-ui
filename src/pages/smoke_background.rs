use crate::site::Doc;
use crate::ui::smoke_background::SmokeBackground;
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "smoke-background",
    group: "Weather",
    title: "Smoke Background",
    icon: crate::icons::IMAGE,
    summary: "Smoke rising from the bottom of the box in slow curls that spread, thin and part around the pointer.",
    intro: "Smoke is thick where it starts and thins as it climbs. Here a field of noise rises steadily while a second, slower noise carries it sideways and a third folds it over, so it curls instead of merely scrolling. The pointer clears a patch as it passes. Use it at the foot of a dark hero, behind a product shot, or wherever something should look like it has just happened. It is a GLSL scene on Background Canvas, drawn only while it's on screen; with reduced motion it holds one still frame.",
    file: "src/ui/smoke_background.rs",
    source: include_str!("../ui/smoke_background.rs"),
    depends: &["background-canvas"],
    extra_files: &[],
    crates: &["cargo add leptos --features csr"],
    usage: "use crate::ui::smoke_background::SmokeBackground;

view! {
    <SmokeBackground class=\"flex min-h-96 items-center justify-center\">
        <h1 class=\"text-5xl font-semibold\">\"Your headline\"</h1>
    </SmokeBackground>
}",
    a11y: "The scene is decoration: it's hidden from assistive tech and lets every click through to your content. With reduced motion it draws one still frame and ignores the pointer.",
    keys: &[],
    demos: &[
        ("tuned", "Colored Smoke", "A thick violet plume in finer curls."),
    ],
    demo_source: include_str!("smoke_background.rs"),
    render,
    api: &[
        (
            "SmokeBackground",
            &[
                ("color", "Option<String>", "#94a3b8", "The smoke's color, any CSS color."),
                ("density", "f64", "1.0", "How thick the smoke is."),
                ("scale", "f64", "1.0", "The size of the curls: higher is finer."),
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
    view! { <SmokeBackground class="min-h-[26rem] w-full" /> }
}
// </hero>

// <tuned>
fn tuned() -> impl IntoView {
    view! {
        <SmokeBackground class="min-h-[26rem] w-full bg-slate-950" color="#a78bfa" density=1.6 scale=1.4 />
    }
}
// </tuned>
