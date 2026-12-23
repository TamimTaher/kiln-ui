use crate::site::Doc;
use crate::ui::grain_background::GrainBackground;
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "grain-background",
    group: "Texture",
    title: "Grain Background",
    icon: crate::icons::IMAGE,
    summary: "Film grain: fine specks that change many times a second, a few strong and most faint, laid over whatever is behind.",
    intro: "Photographic film is made of grains, and no two frames have them in the same places, so a projected image crawls very slightly. This is that crawl by itself: a new set of specks twelve times a second, most of them faint, in clouds that are a little denser here and thinner there. It adds tooth to a flat color or a gradient behind it. Every other background here also takes a `grain` prop; use this one when grain is all you want. It is a GLSL scene on Background Canvas, drawn only while it's on screen; with reduced motion it holds one still frame.",
    file: "src/ui/grain_background.rs",
    source: include_str!("../ui/grain_background.rs"),
    depends: &["background-canvas"],
    extra_files: &[],
    crates: &["cargo add leptos --features csr"],
    usage: "use crate::ui::grain_background::GrainBackground;

view! {
    <GrainBackground class=\"flex min-h-96 items-center justify-center\">
        <h1 class=\"text-5xl font-semibold\">\"Your headline\"</h1>
    </GrainBackground>
}",
    a11y: "The scene is decoration: it's hidden from assistive tech and lets every click through to your content. With reduced motion it draws one still frame and ignores the pointer. The grain is low in contrast; nothing flashes.",
    keys: &[],
    demos: &[
        ("tuned", "Coarse Stock", "Bigger, stronger specks, as fast film has."),
    ],
    demo_source: include_str!("grain_background.rs"),
    render,
    api: &[
        (
            "GrainBackground",
            &[
                ("color", "Option<String>", "var(--foreground)", "The specks' color, any CSS color."),
                ("size", "f64", "1.0", "The width of a speck, in pixels."),
                ("intensity", "f64", "0.25", "How strongly the grain shows, from 0 to 1."),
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
    view! { <GrainBackground class="min-h-[26rem] w-full" /> }
}
// </hero>

// <tuned>
fn tuned() -> impl IntoView {
    view! {
        <GrainBackground class="min-h-[26rem] w-full" intensity=0.5 size=3.0 />
    }
}
// </tuned>
