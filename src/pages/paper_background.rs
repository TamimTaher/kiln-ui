use crate::site::Doc;
use crate::ui::paper_background::PaperBackground;
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "paper-background",
    group: "Texture",
    title: "Paper Background",
    icon: crate::icons::IMAGE,
    summary: "A sheet of paper seen close: long fibers lying every which way, a fine tooth and faint mottling. It doesn't move.",
    intro: "Paper is pressed fibers, and held to the light it shows them: long, thin streaks at all angles, over a surface that is slightly uneven in tone and rough at the scale of a pixel. Each of those is a layer of noise here, the fibers being noise stretched very long and very thin. Nothing in it is animated, so it costs one frame. Use it under long-form text, a note, a card or anything that should feel printed. It is a GLSL scene on Background Canvas, drawn only while it's on screen; with reduced motion it holds one still frame.",
    file: "src/ui/paper_background.rs",
    source: include_str!("../ui/paper_background.rs"),
    depends: &["background-canvas"],
    extra_files: &[],
    crates: &["cargo add leptos --features csr"],
    usage: "use crate::ui::paper_background::PaperBackground;

view! {
    <PaperBackground class=\"flex min-h-96 items-center justify-center\">
        <h1 class=\"text-5xl font-semibold\">\"Your headline\"</h1>
    </PaperBackground>
}",
    a11y: "The scene is decoration: it's hidden from assistive tech and lets every click through to your content. With reduced motion it draws one still frame and ignores the pointer. It is a still texture: nothing moves, with or without reduced motion.",
    keys: &[],
    demos: &[
        ("tuned", "Kraft", "Brown wrapping paper with strong fibers."),
    ],
    demo_source: include_str!("paper_background.rs"),
    render,
    api: &[
        (
            "PaperBackground",
            &[
                ("color", "Option<String>", "#f5efe0", "The paper's color, any CSS color."),
                ("fiber", "Option<String>", "#8a7f6a", "The color of the fibers and the tooth."),
                ("roughness", "f64", "1.0", "How strongly the fibers, tooth and mottling show."),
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
    view! { <PaperBackground class="min-h-[26rem] w-full" /> }
}
// </hero>

// <tuned>
fn tuned() -> impl IntoView {
    view! {
        <PaperBackground class="min-h-[26rem] w-full" color="#c9a36b" fiber="#6b4a22" roughness=1.6 />
    }
}
// </tuned>
