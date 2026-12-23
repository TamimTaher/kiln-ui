use crate::site::Doc;
use crate::ui::confetti_background::ConfettiBackground;
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "confetti-background",
    group: "Particles",
    title: "Confetti Background",
    icon: crate::icons::IMAGE,
    summary: "Paper confetti falling without end: small rectangles in your colors that spin, flip over and drift as they come down.",
    intro: "Three layers of paper pieces fall at different speeds, nearer ones larger and faster. Each piece spins in the plane and flips over as it falls, so its width comes and goes and its back, a shade darker, shows half the time. Use it for a success screen, a birthday, a launch day banner. It is paper, not light: it covers what is behind it, on light and dark surfaces alike. It is a GLSL scene on Background Canvas, drawn only while it's on screen; with reduced motion it holds one still frame.",
    file: "src/ui/confetti_background.rs",
    source: include_str!("../ui/confetti_background.rs"),
    depends: &["background-canvas"],
    extra_files: &[],
    crates: &["cargo add leptos --features csr"],
    usage: "use crate::ui::confetti_background::ConfettiBackground;

view! {
    <ConfettiBackground class=\"flex min-h-96 items-center justify-center\">
        <h1 class=\"text-5xl font-semibold\">\"Your headline\"</h1>
    </ConfettiBackground>
}",
    a11y: "The scene is decoration: it's hidden from assistive tech and lets every click through to your content. With reduced motion it draws one still frame and ignores the pointer.",
    keys: &[],
    demos: &[
        ("tuned", "Gold and White", "A denser fall of smaller pieces in two colors."),
    ],
    demo_source: include_str!("confetti_background.rs"),
    render,
    api: &[
        (
            "ConfettiBackground",
            &[
                ("colors", "Vec<&'static str>", "#f43f5e, #f59e0b, #10b981, #3b82f6, #a855f7", "Two to eight CSS colors the pieces take."),
                ("count", "f64", "1.0", "How many pieces there are: 2 packs twice as many in."),
                ("size", "f64", "1.0", "The pieces' size."),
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
    view! { <ConfettiBackground class="min-h-[26rem] w-full" /> }
}
// </hero>

// <tuned>
fn tuned() -> impl IntoView {
    view! {
        <ConfettiBackground class="min-h-[26rem] w-full bg-slate-950" colors=vec!["#fbbf24", "#fef3c7", "#ffffff"] count=2.0 size=0.8 />
    }
}
// </tuned>
