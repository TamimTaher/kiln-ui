use crate::site::Doc;
use crate::ui::fireflies_background::FirefliesBackground;
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "fireflies-background",
    group: "Particles",
    title: "Fireflies Background",
    icon: crate::icons::IMAGE,
    summary: "A few warm lights wander through the dark on looping paths, each glowing in slow pulses and going out between them.",
    intro: "Every firefly follows a slow, curved path of its own with a quicker wobble on top, and none of them is lit all the time: each swells to a glow with a soft halo, then goes dark for a while. There are few of them and they take their time. Use it behind a quiet hero, an evening scene or a page that should feel like the end of a summer day. It is a GLSL scene on Background Canvas, drawn only while it's on screen; with reduced motion it holds one still frame.",
    file: "src/ui/fireflies_background.rs",
    source: include_str!("../ui/fireflies_background.rs"),
    depends: &["background-canvas"],
    extra_files: &[],
    crates: &["cargo add leptos --features csr"],
    usage: "use crate::ui::fireflies_background::FirefliesBackground;

view! {
    <FirefliesBackground class=\"flex min-h-96 items-center justify-center\">
        <h1 class=\"text-5xl font-semibold\">\"Your headline\"</h1>
    </FirefliesBackground>
}",
    a11y: "The scene is decoration: it's hidden from assistive tech and lets every click through to your content. With reduced motion it draws one still frame and ignores the pointer.",
    keys: &[],
    demos: &[
        ("tuned", "A Swarm", "Forty small amber lights."),
    ],
    demo_source: include_str!("fireflies_background.rs"),
    render,
    api: &[
        (
            "FirefliesBackground",
            &[
                ("color", "Option<String>", "#d9f99d", "The lights' color, any CSS color."),
                ("count", "f64", "18.0", "How many fireflies there are, up to 40."),
                ("size", "f64", "1.0", "The lights' size."),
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
    view! { <FirefliesBackground class="min-h-[26rem] w-full" /> }
}
// </hero>

// <tuned>
fn tuned() -> impl IntoView {
    view! {
        <FirefliesBackground class="min-h-[26rem] w-full bg-slate-950" color="#fbbf24" count=40.0 size=0.7 />
    }
}
// </tuned>
