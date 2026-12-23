use crate::site::Doc;
use crate::ui::gradient_animation_background::{GradientAnimationBackground, TravelingGradientBackground};
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "gradient-animation-background",
    group: "Gradients",
    title: "Gradient Animation Background",
    icon: crate::icons::IMAGE,
    summary: "Soft blobs of color float around the box and melt into each other, and one more follows the pointer.",
    intro: "A handful of large, soft blobs drift on slow loops, each in one of your colors; where they overlap they blend in OKLab, so the mix never goes grey. One more blob in the first color follows the pointer. Use it behind a hero or a sign-in page when you want color with no shape to it. It is a GLSL scene on Background Canvas, drawn only while it's on screen; with reduced motion it holds one still frame.",
    file: "src/ui/gradient_animation_background.rs",
    source: include_str!("../ui/gradient_animation_background.rs"),
    depends: &["background-canvas"],
    extra_files: &[("src/ui/background_motion.css", include_str!("../ui/background_motion.css"))],
    crates: &["cargo add leptos --features csr", crate::site::FULL_WEB],
    usage: "use crate::ui::gradient_animation_background::GradientAnimationBackground;

view! {
    <GradientAnimationBackground class=\"flex min-h-96 items-center justify-center\">
        <h1 class=\"text-5xl font-semibold\">\"Your headline\"</h1>
    </GradientAnimationBackground>
}",
    a11y: "The scene is decoration: it's hidden from assistive tech and lets every click through to your content. With reduced motion it draws one still frame and ignores the pointer.",
    keys: &[],
    demos: &[
        ("traveling_gradient", "Traveling Gradient", "A broad color field travels out and back over 15 seconds."),
        ("tuned", "Two Big Blobs", "Two colors, three large blobs, on a dark surface."),
    ],
    demo_source: include_str!("gradient_animation_background.rs"),
    render,
    api: &[
        (
            "GradientAnimationBackground",
            &[
                ("colors", "Vec<&'static str>", "#6366f1, #ec4899, #f59e0b, #22d3ee", "Two to eight CSS colors, given to the blobs in turn."),
                ("blobs", "f64", "5.0", "How many blobs float, from 1 to 8."),
                ("size", "f64", "1.0", "The blobs' size."),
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
        (
            "TravelingGradientBackground",
            &[
                ("gradient", "String", "five colors", "A CSS gradient for the moving layer."),
                ("duration", "f64", "15.0", "Seconds for a complete trip out and back."),
                ("paused", "Signal<bool>", "false", "Holds the current frame."),
                ("class", "String", "empty", "Give the background size or change its surface."),
                ("children", "Option<Children>", "None", "Foreground content."),
            ],
        ),
    ],
};

demos!(hero, tuned, traveling_gradient);

// <hero>
fn hero() -> impl IntoView {
    view! { <GradientAnimationBackground class="min-h-[26rem] w-full" /> }
}
// </hero>

// <tuned>
fn tuned() -> impl IntoView {
    view! {
        <GradientAnimationBackground class="min-h-[26rem] w-full bg-slate-950" blobs=3.0 colors=vec!["#22c55e", "#0ea5e9"] size=1.6 />
    }
}
// </tuned>

// <traveling_gradient>
fn traveling_gradient() -> impl IntoView {
    view! { <TravelingGradientBackground class="min-h-72 w-full" /> }
}
// </traveling_gradient>
