use crate::site::Doc;
use crate::ui::glow_background::{GlowBackground, GlowPlacement};
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "glow-background",
    group: "Light",
    title: "Glow Background",
    icon: crate::icons::IMAGE,
    summary: "A soft pool of colored light at one edge of the box or in its middle, made of a few lights that drift over one another.",
    intro: "A few wide, soft lights sit together where you place them and wander slowly around that spot, each in a color of your palette. Where they overlap, the colors are mixed in OKLab, so two distant hues meet in a clean one and never in gray. The pool leans toward the pointer. Use it at the top of a hero, behind a pricing card, or under a footer. It is a GLSL scene on Background Canvas, drawn only while it's on screen; with reduced motion it holds one still frame.",
    file: "src/ui/glow_background.rs",
    source: include_str!("../ui/glow_background.rs"),
    depends: &["background-canvas"],
    extra_files: &[],
    crates: &["cargo add leptos --features csr"],
    usage: "use crate::ui::glow_background::GlowBackground;

view! {
    <GlowBackground class=\"flex min-h-96 items-center justify-center\">
        <h1 class=\"text-5xl font-semibold\">\"Your headline\"</h1>
    </GlowBackground>
}",
    a11y: "The scene is decoration: it's hidden from assistive tech and lets every click through to your content. With reduced motion it draws one still frame and ignores the pointer.",
    keys: &[],
    demos: &[
        ("tuned", "From Below", "Warm light rising from the bottom edge."),
    ],
    demo_source: include_str!("glow_background.rs"),
    render,
    api: &[
        (
            "GlowBackground",
            &[
                ("placement", "GlowPlacement", "Top", "Where the light sits. Top, Bottom, Center, Left, Right."),
                ("colors", "Vec<&'static str>", "#6366f1, #ec4899, #22d3ee", "Two to eight CSS colors the scene runs through."),
                ("size", "f64", "1.0", "How wide the pool of light is."),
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
    view! { <GlowBackground class="min-h-[26rem] w-full" /> }
}
// </hero>

// <tuned>
fn tuned() -> impl IntoView {
    view! {
        <GlowBackground class="min-h-[26rem] w-full bg-slate-950" colors=vec!["#f97316", "#f43f5e", "#fde047"] placement=GlowPlacement::Bottom size=1.3 />
    }
}
// </tuned>
